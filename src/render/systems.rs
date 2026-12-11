use crate::Scene;
use bevy::{
    prelude::*,
    render::renderer::{CurrentView, RenderDevice, RenderQueue},
};

use super::{
    VelloFrameProfileData, VelloRenderer, VelloViewQueues, VelloWorldRenderItem, extract::DrawView,
    prepare::PreparedAffine,
};
#[cfg(feature = "lottie")]
use crate::integrations::lottie::render::{ExtractedUiVelloLottie, ExtractedVelloLottie2d};
#[cfg(feature = "svg")]
use crate::integrations::svg::render::{ExtractedUiVelloSvg, ExtractedVelloSvg2d};
#[cfg(feature = "text")]
use crate::integrations::text::{
    VelloFont,
    render::{ExtractedUiVelloText, ExtractedVelloText2d},
};
use crate::{
    integrations::scene::render::{ExtractedUiVelloScene, ExtractedVelloScene2d},
    render::{VelloUiRenderItem, VelloView},
};

/// Convert a clipping region from its node-local coordinates to a Vello layer.
pub(super) fn to_vello_clip(
    region: &bevy::ui::CalculatedClipRect,
) -> Option<(vello_gpu::kurbo::Affine, vello_gpu::kurbo::Rect)> {
    let rect = to_kurbo_clip(region.rect)?;
    let transform = region.world_to_clip_local.inverse().to_cols_array();
    Some((
        vello_gpu::kurbo::Affine::new(transform.map(f64::from)),
        rect,
    ))
}

/// Clamp unbounded overflow axes to finite coordinates Vello can rasterize.
pub(super) fn to_kurbo_clip(r: Rect) -> Option<vello_gpu::kurbo::Rect> {
    /// Generous bound that exceeds any real viewport while staying far from
    /// floating-point precision limits. 1e7 ≈ 10 million pixels.
    const CLIP_BOUND: f64 = 1e7;

    let x0 = r.min.x as f64;
    let y0 = r.min.y as f64;
    let x1 = r.max.x as f64;
    let y1 = r.max.y as f64;

    // NaN makes the rect meaningless — skip clipping entirely.
    if x0.is_nan() || y0.is_nan() || x1.is_nan() || y1.is_nan() {
        return None;
    }

    Some(vello_gpu::kurbo::Rect::new(
        x0.clamp(-CLIP_BOUND, CLIP_BOUND),
        y0.clamp(-CLIP_BOUND, CLIP_BOUND),
        x1.clamp(-CLIP_BOUND, CLIP_BOUND),
        y1.clamp(-CLIP_BOUND, CLIP_BOUND),
    ))
}

#[allow(clippy::too_many_arguments, reason = "Many features gates")]
pub fn sort_render_items(
    view_world_scenes: Query<(Entity, &DrawView, &PreparedAffine, &ExtractedVelloScene2d)>,
    view_ui_scenes: Query<(Entity, &DrawView, &PreparedAffine, &ExtractedUiVelloScene)>,
    #[cfg(feature = "text")] view_world_text: Query<(
        &DrawView,
        &PreparedAffine,
        &ExtractedVelloText2d,
    )>,
    #[cfg(feature = "text")] view_ui_text: Query<(
        &DrawView,
        &PreparedAffine,
        &ExtractedUiVelloText,
    )>,
    #[cfg(feature = "svg")] view_world_svgs: Query<(
        &DrawView,
        &PreparedAffine,
        &ExtractedVelloSvg2d,
    )>,
    #[cfg(feature = "svg")] view_ui_svgs: Query<(&DrawView, &PreparedAffine, &ExtractedUiVelloSvg)>,
    #[cfg(feature = "lottie")] view_world_lotties: Query<(
        &DrawView,
        &PreparedAffine,
        &ExtractedVelloLottie2d,
    )>,
    #[cfg(feature = "lottie")] view_ui_lotties: Query<(
        &DrawView,
        &PreparedAffine,
        &ExtractedUiVelloLottie,
    )>,
    mut queues: ResMut<VelloViewQueues>,
    mut frame_profile: ResMut<VelloFrameProfileData>,
) {
    *frame_profile = default();
    queues.clear();
    // Scenes
    for (entity, view, &affine, scene) in view_world_scenes.iter() {
        queues.entry(view.0).or_default().world.push((
            scene.transform.translation().z,
            VelloWorldRenderItem::Scene {
                affine: *affine,
                entity,
            },
        ));
    }
    for (entity, view, &affine, scene) in view_ui_scenes.iter() {
        queues.entry(view.0).or_default().ui.push((
            scene.ui_stack_index,
            VelloUiRenderItem::Scene {
                affine: *affine,
                entity,
            },
        ));
    }

    #[cfg(feature = "svg")]
    {
        for (view, &affine, svg) in view_world_svgs.iter() {
            queues.entry(view.0).or_default().world.push((
                svg.transform.translation().z,
                VelloWorldRenderItem::Svg {
                    affine: *affine,
                    item: svg.clone(),
                },
            ));
        }
        for (view, &affine, svg) in view_ui_svgs.iter() {
            queues.entry(view.0).or_default().ui.push((
                svg.ui_stack_index,
                VelloUiRenderItem::Svg {
                    affine: *affine,

                    item: svg.clone(),
                },
            ));
        }
    }

    #[cfg(feature = "lottie")]
    {
        for (view, &affine, lottie) in view_world_lotties.iter() {
            queues.entry(view.0).or_default().world.push((
                lottie.transform.translation().z,
                VelloWorldRenderItem::Lottie {
                    affine: *affine,
                    item: lottie.clone(),
                },
            ));
        }
        for (view, &affine, lottie) in view_ui_lotties.iter() {
            queues.entry(view.0).or_default().ui.push((
                lottie.ui_stack_index,
                VelloUiRenderItem::Lottie {
                    affine: *affine,

                    item: lottie.clone(),
                },
            ));
        }
    }

    #[cfg(feature = "text")]
    {
        for (view, &affine, text) in view_world_text.iter() {
            queues.entry(view.0).or_default().world.push((
                text.transform.translation().z,
                VelloWorldRenderItem::Text {
                    affine: *affine,
                    item: text.clone(),
                },
            ));
        }
        for (view, &affine, text) in view_ui_text.iter() {
            queues.entry(view.0).or_default().ui.push((
                text.ui_stack_index,
                VelloUiRenderItem::Text {
                    affine: *affine,

                    item: text.clone(),
                },
            ));
        }
    }

    for queue in queues.values_mut() {
        queue.world.sort_by(|a, b| a.0.total_cmp(&b.0));
        queue.ui.sort_by_key(|(index, _)| *index);
    }
}

/// Transforms all the vectors extracted from the game world and places them in
/// a scene, and renders the scene to a texture with WGPU
#[allow(clippy::complexity)]
pub fn render_frame(
    current: Res<CurrentView>,
    world_scenes: Query<&ExtractedVelloScene2d>,
    ui_scenes: Query<&ExtractedUiVelloScene>,
    mut bindings: ResMut<super::images::ImageBindings>,
    mut native: Local<Option<vello_gpu::Scene>>,
    canvases: Query<&super::composite::ViewCanvas, With<VelloView>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    mut renderer: ResMut<VelloRenderer>,
    #[cfg(feature = "lottie")] mut velato_renderer: ResMut<super::VelatoRenderer>,
    mut ctx: bevy::render::renderer::RenderContext,
    queues: Res<VelloViewQueues>,
    mut frame_profile: ResMut<VelloFrameProfileData>,
) {
    let Ok(canvas) = canvases.get(current.0) else {
        return;
    };
    let Some(render_queue) = queues.get(&current.0) else {
        return;
    };
    let mut scene_buffer = Scene::new();

    // World Renderables
    for (_, render_item) in render_queue.world.iter() {
        match render_item {
            VelloWorldRenderItem::Scene { affine, entity } => {
                if let Ok(item) = world_scenes.get(*entity) {
                    scene_buffer.append(&item.scene, Some(*affine));
                }
            }
            #[cfg(feature = "lottie")]
            VelloWorldRenderItem::Lottie {
                affine,
                item:
                    ExtractedVelloLottie2d {
                        asset,
                        alpha,
                        theme,
                        playhead,
                        ..
                    },
            } => {
                if *alpha <= 0.0 {
                    continue;
                }
                if *alpha < 1.0 {
                    scene_buffer.push_layer(
                        vello_gpu::peniko::Fill::NonZero,
                        vello_gpu::peniko::Mix::Normal,
                        *alpha,
                        *affine,
                        &vello_gpu::kurbo::Rect::new(
                            0.0,
                            0.0,
                            asset.composition.width as f64,
                            asset.composition.height as f64,
                        ),
                    );
                }
                let recolored = theme.as_ref().map(|cs| cs.recolor(&asset.composition));
                let animation = recolored.as_ref().unwrap_or(&asset.composition);
                velato_renderer.append(
                    animation,
                    *playhead as f64,
                    *affine,
                    1.0,
                    &mut scene_buffer,
                );
                if *alpha < 1.0 {
                    scene_buffer.pop_layer();
                }
            }
            #[cfg(feature = "svg")]
            VelloWorldRenderItem::Svg {
                affine,
                item: ExtractedVelloSvg2d { asset, alpha, .. },
            } => {
                if *alpha <= 0.0 {
                    continue;
                }
                if *alpha < 1.0 {
                    scene_buffer.push_layer(
                        vello_gpu::peniko::Fill::NonZero,
                        vello_gpu::peniko::Mix::Normal,
                        *alpha,
                        *affine,
                        &vello_gpu::kurbo::Rect::new(
                            0.0,
                            0.0,
                            asset.width as f64,
                            asset.height as f64,
                        ),
                    );
                }
                scene_buffer.append(&asset.scene, Some(*affine));
                if *alpha < 1.0 {
                    scene_buffer.pop_layer();
                }
            }
            #[cfg(feature = "text")]
            VelloWorldRenderItem::Text {
                affine,
                item:
                    ExtractedVelloText2d {
                        layout,
                        brush,
                        text_anchor,
                        ..
                    },
            } => {
                VelloFont::render_layout(
                    &mut scene_buffer,
                    *affine,
                    layout,
                    brush,
                    *text_anchor,
                    None,
                    None,
                );
            }
        }
    }

    // Ui Renderables
    for (_, render_item) in render_queue.ui.iter() {
        // Skip fully transparent items before pushing any layers, so that
        // clip push/pop balance is never a concern for early returns.
        let skip = match render_item {
            #[cfg(feature = "lottie")]
            VelloUiRenderItem::Lottie { item, .. } => item.alpha <= 0.0,
            #[cfg(feature = "svg")]
            VelloUiRenderItem::Svg { item, .. } => item.alpha <= 0.0,
            _ => false,
        };
        if skip {
            continue;
        }

        let (clip, scene) = match render_item {
            VelloUiRenderItem::Scene { entity, .. } => {
                let Ok(item) = ui_scenes.get(*entity) else {
                    continue;
                };
                (&item.clip, Some(&item.scene))
            }
            #[cfg(feature = "lottie")]
            VelloUiRenderItem::Lottie { item, .. } => (&item.clip, None),
            #[cfg(feature = "svg")]
            VelloUiRenderItem::Svg { item, .. } => (&item.clip, None),
            #[cfg(feature = "text")]
            VelloUiRenderItem::Text { item, .. } => (&item.clip, None),
        };

        let Some(rects) = clip.rects() else { continue };
        let mut layers = 0;
        #[cfg(feature = "text")]
        let mut clip_bounds: Option<vello_gpu::kurbo::Rect> = None;
        for (affine, rect) in rects.iter().filter_map(to_vello_clip) {
            scene_buffer.push_clip_layer(vello_gpu::peniko::Fill::NonZero, affine, &rect);
            layers += 1;
            #[cfg(feature = "text")]
            {
                let bounds = affine.transform_rect_bbox(rect);
                clip_bounds = Some(clip_bounds.map_or(bounds, |r| r.intersect(bounds)));
            }
        }

        match render_item {
            VelloUiRenderItem::Scene { affine, .. } => {
                if let Some(scene) = scene {
                    scene_buffer.append(scene, Some(*affine));
                }
            }
            #[cfg(feature = "lottie")]
            VelloUiRenderItem::Lottie {
                affine,
                item:
                    ExtractedUiVelloLottie {
                        asset,
                        alpha,
                        theme,
                        playhead,
                        ..
                    },
                ..
            } => {
                if *alpha < 1.0 {
                    scene_buffer.push_layer(
                        vello_gpu::peniko::Fill::NonZero,
                        vello_gpu::peniko::Mix::Normal,
                        *alpha,
                        *affine,
                        &vello_gpu::kurbo::Rect::new(
                            0.0,
                            0.0,
                            asset.composition.width as f64,
                            asset.composition.height as f64,
                        ),
                    );
                }
                let recolored = theme.as_ref().map(|cs| cs.recolor(&asset.composition));
                let animation = recolored.as_ref().unwrap_or(&asset.composition);
                velato_renderer.append(
                    animation,
                    *playhead as f64,
                    *affine,
                    1.0,
                    &mut scene_buffer,
                );
                if *alpha < 1.0 {
                    scene_buffer.pop_layer();
                }
            }
            #[cfg(feature = "svg")]
            VelloUiRenderItem::Svg {
                affine,
                item: ExtractedUiVelloSvg { asset, alpha, .. },
                ..
            } => {
                if *alpha < 1.0 {
                    scene_buffer.push_layer(
                        vello_gpu::peniko::Fill::NonZero,
                        vello_gpu::peniko::Mix::Normal,
                        *alpha,
                        *affine,
                        &vello_gpu::kurbo::Rect::new(
                            0.0,
                            0.0,
                            asset.width as f64,
                            asset.height as f64,
                        ),
                    );
                }
                scene_buffer.append(&asset.scene, Some(*affine));
                if *alpha < 1.0 {
                    scene_buffer.pop_layer();
                }
            }
            #[cfg(feature = "text")]
            VelloUiRenderItem::Text {
                affine,
                item:
                    ExtractedUiVelloText {
                        layout,
                        brush,
                        text_anchor,
                        ui_node,
                        ui_render_target,
                        ..
                    },
            } => {
                let logical_size = ui_node.size() / ui_render_target.scale_factor();
                VelloFont::render_layout(
                    &mut scene_buffer,
                    *affine,
                    layout,
                    brush,
                    *text_anchor,
                    Some(logical_size),
                    clip_bounds,
                );
            }
        }

        for _ in 0..layers {
            scene_buffer.pop_layer();
        }
    }

    let renderer = &mut *renderer;
    let size = (
        canvas.size.x.try_into().unwrap(),
        canvas.size.y.try_into().unwrap(),
    );
    let native = native.get_or_insert_with(|| vello_gpu::Scene::new(size.0, size.1));
    native.reset_with(vello_gpu::ResetOptions {
        size: Some(size),
        ..default()
    });
    scene_buffer.replay(
        native,
        renderer.resources.get(),
        &mut bindings,
        device.wgpu_device(),
        &queue,
        &mut frame_profile,
    );
    renderer
        .renderer
        .render(
            native,
            renderer.resources.get(),
            ctx.command_encoder(),
            vello_gpu::RenderTarget {
                view: &canvas.texture_view,
                depth_view: None,
            },
            &bindings.textures,
            Default::default(),
        )
        .expect("render Vello GPU scene");
}
