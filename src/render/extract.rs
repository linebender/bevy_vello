use bevy::camera::visibility::{NoCpuCulling, RenderLayers, VisibleEntities};
use bevy::{prelude::*, render::extract_component::ExtractComponent};

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub enum VelloExtractStep {
    // Extract renderable types, e.g. SVG, Lottie, Text, Scenes
    ExtractAssets,
    // Measure frame
    RunDiagnostics,
}

/// A screenspace render target. We use a resizable fullscreen quad.
#[derive(Component, Default, Clone, ExtractComponent)]
pub struct VelloRenderTarget(pub Handle<Image>);

/// Render-world view for which this item was extracted.
#[derive(Component)]
pub(crate) struct DrawView(pub Entity);

/// Bevy omits entities marked NoCpuCulling from its per-camera CPU lists.
pub(crate) fn include_unculled<T: Component>(
    items: Query<
        (Entity, &InheritedVisibility, Option<&RenderLayers>),
        (With<T>, With<NoCpuCulling>),
    >,
    mut views: Query<
        (&Camera, Option<&RenderLayers>, &mut VisibleEntities),
        With<super::VelloView>,
    >,
) {
    if items.is_empty() {
        return;
    }
    for (camera, view_layers, mut entities) in &mut views {
        if !camera.is_active {
            continue;
        }
        let list = entities.get_mut(std::any::TypeId::of::<T>());
        let len = list.len();
        list.extend(items.iter().filter_map(|(entity, visible, layers)| {
            (visible.get()
                && layers
                    .unwrap_or_default()
                    .intersects(view_layers.unwrap_or_default()))
            .then_some(entity)
        }));
        // Bevy uses sorted visibility lists for change detection.
        if list.len() != len {
            list.sort_unstable();
        }
    }
}
