//! Composite the private Vello surface into the current Bevy camera.
use bevy::{
    camera::{CompositingSpace, visibility::RenderLayers},
    core_pipeline::blit::{BlitPipeline, BlitPipelineKey},
    prelude::*,
    render::{
        camera::ExtractedCamera,
        render_resource::*,
        renderer::{CurrentView, RenderContext, RenderDevice},
        view::ViewTarget,
    },
};

use super::{VelloCanvasSettings, VelloView, VelloViewQueues};

#[derive(Component)]
pub(super) struct ViewCanvas {
    pub size: UVec2,
    pub texture_view: TextureView,
    binding: BindGroup,
    pipeline: CachedRenderPipelineId,
}

pub(super) fn prepare_canvases(
    mut commands: Commands,
    views: Query<
        (
            Entity,
            &ExtractedCamera,
            &ViewTarget,
            Option<&RenderLayers>,
            Option<&ViewCanvas>,
        ),
        With<VelloView>,
    >,
    settings: Res<VelloCanvasSettings>,
    device: Res<RenderDevice>,
    cache: Res<PipelineCache>,
    mut pipelines: ResMut<SpecializedRenderPipelines<BlitPipeline>>,
    blit: Res<BlitPipeline>,
) {
    for (view, camera, target, layers, canvas) in &views {
        let Some(size) = camera
            .physical_viewport_size
            .filter(|size| size.min_element() > 0)
        else {
            continue;
        };
        if !settings
            .render_layers
            .intersects(layers.unwrap_or_default())
        {
            if canvas.is_some() {
                commands.entity(view).remove::<ViewCanvas>();
            }
            continue;
        }
        let pipeline = pipelines.specialize(
            &cache,
            &blit,
            BlitPipelineKey {
                target_format: target.main_texture_format(),
                blend_state: Some(BlendState::ALPHA_BLENDING),
                samples: 1,
                source_space: (target.compositing_space != Some(CompositingSpace::Srgb))
                    .then_some(CompositingSpace::Srgb),
            },
        );
        if canvas.is_some_and(|canvas| canvas.size == size && canvas.pipeline == pipeline) {
            continue;
        }
        let texture = device.create_texture(&TextureDescriptor {
            label: Some("Vello view canvas"),
            size: Extent3d {
                width: size.x,
                height: size.y,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING,
            view_formats: &[],
        });
        let texture_view = texture.create_view(&TextureViewDescriptor::default());
        let binding = blit.create_bind_group(&device, &texture_view, &cache);
        commands.entity(view).insert(ViewCanvas {
            size,
            texture_view,
            binding,
            pipeline,
        });
    }
}

pub(super) fn composite_canvas(
    mut commands: Commands,
    current: Res<CurrentView>,
    views: Query<(&ViewCanvas, &ViewTarget, &ExtractedCamera), With<VelloView>>,
    queues: Res<VelloViewQueues>,
    cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    if !queues.contains_key(&current.0) {
        return;
    }
    let Ok((canvas, target, camera)) = views.get(current.0) else {
        return;
    };
    let Some(pipeline) = cache.get_render_pipeline(canvas.pipeline) else {
        return;
    };
    let mut pass = ctx
        .command_encoder()
        .begin_render_pass(&RenderPassDescriptor {
            label: Some("composite Vello canvas"),
            color_attachments: &[Some(target.get_unsampled_color_attachment())],
            ..default()
        });
    if let Some(viewport) = &camera.viewport {
        let pos = viewport.physical_position;
        pass.set_viewport(
            pos.x as f32,
            pos.y as f32,
            canvas.size.x as f32,
            canvas.size.y as f32,
            0.,
            1.,
        );
    }
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &canvas.binding, &[]);
    pass.draw(0..3, 0..1);
    commands.trigger(super::VelloViewRendered(current.0));
}
