//! Composite the private Vello surface into the current Bevy camera.
use bevy::{
    asset::uuid_handle,
    camera::{CompositingSpace, visibility::RenderLayers},
    core_pipeline::blit::{BlitPipeline, BlitPipelineKey},
    platform::collections::HashMap,
    prelude::*,
    render::{
        camera::ExtractedCamera,
        render_resource::*,
        renderer::{CurrentView, RenderContext, RenderDevice},
        view::{ResolvedCompositingSpace, ViewTarget},
    },
};

use super::{VelloCanvasSettings, VelloView, VelloViewQueues};

pub(super) const OKLAB_SHADER: Handle<Shader> =
    uuid_handle!("61b92c48-dbfc-44c5-a781-844fa3c2925d");

#[derive(Component)]
pub(super) struct ViewCanvas {
    pub size: UVec2,
    pub surfaces: Vec<CanvasTexture>,
    pub ui: super::ui::UiLayers,
    pub(super) pipeline: CachedRenderPipelineId,
}

pub(super) struct CanvasTexture {
    pub texture_view: TextureView,
    pub binding: BindGroup,
}

impl CanvasTexture {
    pub fn new(
        size: UVec2,
        device: &RenderDevice,
        blit: &BlitPipeline,
        cache: &PipelineCache,
    ) -> Self {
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
        let binding = blit.create_bind_group(device, &texture_view, cache);
        Self {
            texture_view,
            binding,
        }
    }
}

pub(super) fn prepare_canvases(
    mut commands: Commands,
    views: Query<
        (
            Entity,
            &ExtractedCamera,
            &ViewTarget,
            Option<&ResolvedCompositingSpace>,
            Option<&RenderLayers>,
            Option<&ViewCanvas>,
        ),
        With<VelloView>,
    >,
    mut pipelines: Local<
        HashMap<(TextureFormat, Option<CompositingSpace>), CachedRenderPipelineId>,
    >,
    settings: Res<VelloCanvasSettings>,
    device: Res<RenderDevice>,
    cache: Res<PipelineCache>,
    blit: Res<BlitPipeline>,
) {
    for (view, camera, target, space, layers, canvas) in &views {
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
        let format = target.main_texture_format();
        let space = ResolvedCompositingSpace::space(space);
        let pipeline = *pipelines.entry((format, space)).or_insert_with(|| {
            let mut descriptor = blit.specialize(BlitPipelineKey {
                target_format: format,
                blend_state: Some(BlendState::ALPHA_BLENDING),
                samples: 1,
                source_space: (space != Some(CompositingSpace::Srgb))
                    .then_some(CompositingSpace::Srgb),
            });
            if space == Some(CompositingSpace::Oklab) {
                let fragment = descriptor.fragment.as_mut().unwrap();
                fragment.shader = OKLAB_SHADER;
                fragment.entry_point = Some("fragment".into());
            }
            cache.queue_render_pipeline(descriptor)
        });
        if canvas.is_some_and(|canvas| canvas.size == size && canvas.pipeline == pipeline) {
            continue;
        }
        let surface = CanvasTexture::new(size, &device, &blit, &cache);
        commands.entity(view).insert(ViewCanvas {
            size,
            surfaces: vec![surface],
            ui: default(),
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
    let Some(queue) = queues.get(&current.0) else {
        return;
    };
    let Ok((canvas, target, camera)) = views.get(current.0) else {
        return;
    };
    if queue.world.is_empty() && !canvas.ui.ends.is_empty() {
        return;
    }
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
    pass.set_bind_group(0, &canvas.surfaces[0].binding, &[]);
    pass.draw(0..3, 0..1);
    if canvas.ui.ends.is_empty() {
        commands.trigger(super::VelloViewRendered(current.0));
    }
}
