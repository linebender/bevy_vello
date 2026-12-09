//! Insert contiguous runs of Vello nodes into Bevy's sorted UI draw list.
use super::{
    VelloViewQueues, VelloViewRendered,
    composite::{CanvasTexture, ViewCanvas},
};
use bevy::{
    camera::CompositingSpace,
    core_pipeline::{
        blit::{BlitPipeline, BlitPipelineKey},
        schedule::Core2d,
        upscaling::upscaling,
    },
    ecs::{system::SystemParamItem, system::lifetimeless::Read},
    prelude::*,
    render::{
        Render, RenderSystems,
        render_phase::*,
        render_resource::*,
        renderer::{CurrentView, RenderDevice},
        sync_world::TemporaryRenderEntity,
        view::ExtractedView,
    },
};
use bevy_ui_render::{TransparentUi, UiCameraView, ui_pass};

#[derive(Default)]
pub(super) struct UiLayers {
    /// Exclusive UI queue end for each surface. An initial zero reserves the world surface.
    pub ends: Vec<usize>,
    pipeline: Option<CachedRenderPipelineId>,
}

pub(super) fn register(app: &mut SubApp) {
    if app
        .world()
        .contains_resource::<DrawFunctions<TransparentUi>>()
    {
        app.add_render_command::<TransparentUi, (SetItemPipeline, DrawLayer)>()
            .add_systems(
                Render,
                queue_layers
                    .in_set(RenderSystems::PhaseSort)
                    .before(sort_phase_system::<TransparentUi>),
            )
            .add_systems(Core2d, signal_ui_rendered.after(ui_pass).before(upscaling));
    }
}

#[derive(Component)]
struct LayerBinding(BindGroup);

#[allow(clippy::too_many_arguments, reason = "Bevy render system parameters")]
fn queue_layers(
    mut commands: Commands,
    mut cameras: Query<(Entity, &mut ViewCanvas, Option<&UiCameraView>)>,
    views: Query<&ExtractedView>,
    queues: Res<VelloViewQueues>,
    mut phases: ResMut<ViewSortedRenderPhases<TransparentUi>>,
    functions: Res<DrawFunctions<TransparentUi>>,
    blit: Res<BlitPipeline>,
    cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
    mut pipelines: ResMut<SpecializedRenderPipelines<BlitPipeline>>,
) {
    let draw_function = functions.read().id::<(SetItemPipeline, DrawLayer)>();
    for (camera, mut canvas, ui_view) in &mut cameras {
        canvas.ui.ends.clear();
        let Some((queue, view)) = queues
            .get(&camera)
            .filter(|q| !q.ui.is_empty())
            .zip(ui_view.and_then(|v| views.get(v.0).ok()))
        else {
            canvas.surfaces.truncate(1);
            continue;
        };
        let Some(phase) = phases.get_mut(&view.retained_view_entity) else {
            continue;
        };
        // Every native phase item can separate two Vello draws, including custom UI materials.
        let mut native: Vec<_> = phase.items.values().map(|item| item.sort_key).collect();
        native.sort_unstable();
        let pipeline = pipelines.specialize(
            &cache,
            &blit,
            BlitPipelineKey {
                target_format: view.target_format,
                blend_state: Some(BlendState::ALPHA_BLENDING),
                samples: 1,
                source_space: Some(CompositingSpace::Srgb),
            },
        );
        canvas.ui.pipeline = Some(pipeline);
        let size = canvas.size;
        let mut start = 0;
        // The first surface also carries world content when the camera has any.
        if !queue.world.is_empty() {
            canvas.ui.ends.push(0);
        }
        while start < queue.ui.len() {
            let key = queue.ui[start].0;
            let next_native = native.get(native.partition_point(|k| *k <= key));
            let end = start
                + queue.ui[start..]
                    .partition_point(|(index, _)| next_native.is_none_or(|next| index < next));
            let index = canvas.ui.ends.len();
            if index == canvas.surfaces.len() {
                canvas
                    .surfaces
                    .push(CanvasTexture::new(size, &device, &blit, &cache));
            }
            let binding = &canvas.surfaces[index].binding;
            let entity = commands
                .spawn((
                    TemporaryRenderEntity::default(),
                    LayerBinding(binding.clone()),
                ))
                .id();
            phase.add_transient(TransparentUi {
                sort_key: key,
                entity: (entity, view.retained_view_entity.main_entity),
                pipeline,
                draw_function,
                batch_range: 0..1,
                extra_index: PhaseItemExtraIndex::None,
                indexed: false,
            });
            canvas.ui.ends.push(end);
            start = end;
        }
        let count = canvas.ui.ends.len();
        canvas.surfaces.truncate(count);
    }
}

struct DrawLayer;
impl RenderCommand<TransparentUi> for DrawLayer {
    type Param = ();
    type ViewQuery = ();
    type ItemQuery = Read<LayerBinding>;
    fn render<'w>(
        _: &TransparentUi,
        _: (),
        layer: Option<&'w LayerBinding>,
        _: SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let Some(layer) = layer else {
            return RenderCommandResult::Skip;
        };
        pass.set_bind_group(0, &layer.0, &[]);
        pass.draw(0..3, 0..1);
        RenderCommandResult::Success
    }
}

fn signal_ui_rendered(
    mut commands: Commands,
    current: Res<CurrentView>,
    views: Query<&ViewCanvas>,
    cache: Res<PipelineCache>,
) {
    if let Ok(canvas) = views.get(current.0)
        && let Some(first_ui_end) = canvas.ui.ends.first()
        && (*first_ui_end != 0 || cache.get_render_pipeline(canvas.pipeline).is_some())
        && canvas
            .ui
            .pipeline
            .and_then(|p| cache.get_render_pipeline(p))
            .is_some()
    {
        commands.trigger(VelloViewRendered(current.0));
    }
}
