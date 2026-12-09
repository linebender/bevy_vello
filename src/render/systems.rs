use bevy::math::FloatOrd;
#[cfg(feature = "text")]
use bevy::render::render_asset::RenderAssets;
use bevy::{
    prelude::*,
    render::renderer::{CurrentView, RenderDevice, RenderQueue},
};
use bevy_ui_render::stack_z_offsets;
use vello::{RenderParams, Scene};

use super::{
    VelloFrameProfileData, VelloRenderSettings, VelloRenderer, VelloViewQueues,
    VelloWorldRenderItem, extract::DrawView, prepare::PreparedAffine,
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
) -> Option<(vello::kurbo::Affine, vello::kurbo::Rect)> {
    let rect = to_kurbo_clip(region.rect)?;
    let transform = region.world_to_clip_local.inverse().to_cols_array();
    Some((vello::kurbo::Affine::new(transform.map(f64::from)), rect))
}

/// Clamp unbounded overflow axes to finite coordinates Vello can rasterize.
pub(super) fn to_kurbo_clip(r: Rect) -> Option<vello::kurbo::Rect> {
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

    Some(vello::kurbo::Rect::new(
        x0.clamp(-CLIP_BOUND, CLIP_BOUND),
        y0.clamp(-CLIP_BOUND, CLIP_BOUND),
        x1.clamp(-CLIP_BOUND, CLIP_BOUND),
        y1.clamp(-CLIP_BOUND, CLIP_BOUND),
    ))
}

#[allow(clippy::too_many_arguments, reason = "Many features gates")]
pub fn sort_render_items(
    view_world_scenes: Query<(&DrawView, &PreparedAffine, &ExtractedVelloScene2d)>,
    view_ui_scenes: Query<(&DrawView, &PreparedAffine, &ExtractedUiVelloScene)>,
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
    for (view, &affine, scene) in view_world_scenes.iter() {
        queues.entry(view.0).or_default().world.push((
            scene.transform.translation().z,
            VelloWorldRenderItem::Scene {
                affine: *affine,
                item: scene.clone(),
            },
        ));
    }
    for (view, &affine, scene) in view_ui_scenes.iter() {
        queues.entry(view.0).or_default().ui.push((
            FloatOrd(scene.ui_stack_index as f32 + stack_z_offsets::IMAGE),
            VelloUiRenderItem::Scene {
                affine: *affine,

                item: scene.clone(),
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
                FloatOrd(svg.ui_stack_index as f32 + stack_z_offsets::IMAGE),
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
                FloatOrd(lottie.ui_stack_index as f32 + stack_z_offsets::IMAGE),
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
                FloatOrd(text.ui_stack_index as f32 + stack_z_offsets::TEXT),
                VelloUiRenderItem::Text {
                    affine: *affine,

                    item: text.clone(),
                },
            ));
        }
    }

    for queue in queues.values_mut() {
        queue.world.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Skip fully transparent items before pushing any layers, so that
        // clip push/pop balance is never a concern for early returns.
        queue.ui.retain(|(_, item)| {
            let hidden = match item {
                VelloUiRenderItem::Scene { item, .. } => item.clip.is_fully_clipped(),
                #[cfg(feature = "svg")]
                VelloUiRenderItem::Svg { item, .. } => {
                    item.alpha <= 0.0 || item.clip.is_fully_clipped()
                }
                #[cfg(feature = "lottie")]
                VelloUiRenderItem::Lottie { item, .. } => {
                    item.alpha <= 0.0 || item.clip.is_fully_clipped()
                }
                #[cfg(feature = "text")]
                VelloUiRenderItem::Text { item, .. } => item.clip.is_fully_clipped(),
            };
            !hidden
        });
        queue.ui.sort_by_key(|(index, _)| *index);
    }
}

/// Transforms all the vectors extracted from the game world and places them in
/// a scene, and renders the scene to a texture with WGPU
#[allow(clippy::complexity)]
pub fn render_frame(
    current: Res<CurrentView>,
    mut last_images: Local<bevy::platform::collections::HashSet<u64>>,
    canvases: Query<&super::composite::ViewCanvas, With<VelloView>>,
    #[cfg(feature = "text")] font_render_assets: Res<RenderAssets<VelloFont>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    renderer: Res<VelloRenderer>,
    #[cfg(feature = "lottie")] mut velato_renderer: ResMut<super::VelatoRenderer>,
    render_settings: Res<VelloRenderSettings>,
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
            VelloWorldRenderItem::Scene {
                affine,
                item: ExtractedVelloScene2d { scene, .. },
            } => {
                scene_buffer.append(scene, Some(*affine));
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
                        vello::peniko::Fill::NonZero,
                        vello::peniko::Mix::Normal,
                        *alpha,
                        *affine,
                        &vello::kurbo::Rect::new(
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
                        vello::peniko::Fill::NonZero,
                        vello::peniko::Mix::Normal,
                        *alpha,
                        *affine,
                        &vello::kurbo::Rect::new(0.0, 0.0, asset.width as f64, asset.height as f64),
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
                        text, text_anchor, ..
                    },
            } => {
                if let Some(font) = font_render_assets.get(text.style.font.id()) {
                    font.render(
                        &mut scene_buffer,
                        *affine,
                        &text.value,
                        &text.style,
                        text.text_align,
                        text.max_advance,
                        *text_anchor,
                        None,
                        None,
                    );
                }
            }
        }
    }

    // Ui Renderables
    let fallback = [render_queue.ui.len()];
    let ends = if canvas.ui.ends.is_empty() {
        &fallback[..]
    } else {
        &canvas.ui.ends
    };
    let mut start = 0;
    for (&end, surface) in ends.iter().zip(&canvas.surfaces) {
        let items = &render_queue.ui[start..end];
        start = end;
        append_ui(
            &mut scene_buffer,
            items,
            #[cfg(feature = "text")]
            &font_render_assets,
            #[cfg(feature = "lottie")]
            &mut velato_renderer,
        );
        frame_profile.n_paths += scene_buffer.encoding().n_paths;
        frame_profile.n_path_segs += scene_buffer.encoding().n_path_segments;
        frame_profile.n_clips += scene_buffer.encoding().n_clips;
        frame_profile.n_open_clips += scene_buffer.encoding().n_open_clips;
        #[cfg(feature = "text")]
        {
            frame_profile.n_glyphs += scene_buffer.encoding().resources.glyphs.len() as u32;
            frame_profile.n_glyph_runs += scene_buffer.encoding().resources.glyph_runs.len() as u32;
        }

        let mut renderer = renderer.lock().unwrap();
        // Vello 0.10 can discard its GPU atlas on a solid-only pass while retaining
        // CPU residency. Refresh brushes when they reappear, including native images.
        let images = scene_buffer
            .encoding()
            .resources
            .patches
            .iter()
            .filter_map(|patch| {
                if let vello_encoding::Patch::Image { image, .. } = patch {
                    Some(image)
                } else {
                    None
                }
            });
        for image in images.clone() {
            if !last_images.contains(&image.data.id()) {
                renderer.mark_override_image_dirty(image);
            }
        }
        last_images.clear();
        last_images.extend(images.map(|image| image.data.id()));
        renderer
            .render_to_texture(
                device.wgpu_device(),
                &queue,
                &scene_buffer,
                &surface.texture_view,
                &RenderParams {
                    base_color: vello::peniko::Color::TRANSPARENT,
                    width: canvas.size.x,
                    height: canvas.size.y,
                    antialiasing_method: render_settings.antialiasing,
                },
            )
            .unwrap();
        scene_buffer.reset();
    }
}

fn append_ui(
    scene_buffer: &mut Scene,
    items: &[(FloatOrd, VelloUiRenderItem)],
    #[cfg(feature = "text")] font_render_assets: &RenderAssets<VelloFont>,
    #[cfg(feature = "lottie")] velato_renderer: &mut super::VelatoRenderer,
) {
    for (_, render_item) in items {
        let clip = match render_item {
            VelloUiRenderItem::Scene { item, .. } => &item.clip,
            #[cfg(feature = "lottie")]
            VelloUiRenderItem::Lottie { item, .. } => &item.clip,
            #[cfg(feature = "svg")]
            VelloUiRenderItem::Svg { item, .. } => &item.clip,
            #[cfg(feature = "text")]
            VelloUiRenderItem::Text { item, .. } => &item.clip,
        };

        let Some(rects) = clip.rects() else { continue };
        let mut layers = 0;
        #[cfg(feature = "text")]
        let mut clip_bounds: Option<vello::kurbo::Rect> = None;
        for (affine, rect) in rects.iter().filter_map(to_vello_clip) {
            scene_buffer.push_clip_layer(vello::peniko::Fill::NonZero, affine, &rect);
            layers += 1;
            #[cfg(feature = "text")]
            {
                let bounds = affine.transform_rect_bbox(rect);
                clip_bounds = Some(clip_bounds.map_or(bounds, |r| r.intersect(bounds)));
            }
        }

        match render_item {
            VelloUiRenderItem::Scene {
                affine,
                item: ExtractedUiVelloScene { scene, .. },
                ..
            } => {
                scene_buffer.append(scene, Some(*affine));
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
                        vello::peniko::Fill::NonZero,
                        vello::peniko::Mix::Normal,
                        *alpha,
                        *affine,
                        &vello::kurbo::Rect::new(
                            0.0,
                            0.0,
                            asset.composition.width as f64,
                            asset.composition.height as f64,
                        ),
                    );
                }
                let recolored = theme.as_ref().map(|cs| cs.recolor(&asset.composition));
                let animation = recolored.as_ref().unwrap_or(&asset.composition);
                velato_renderer.append(animation, *playhead, *affine, 1.0, scene_buffer);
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
                        vello::peniko::Fill::NonZero,
                        vello::peniko::Mix::Normal,
                        *alpha,
                        *affine,
                        &vello::kurbo::Rect::new(0.0, 0.0, asset.width as f64, asset.height as f64),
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
                        text,
                        text_anchor,
                        ui_node,
                        ui_render_target,
                        ..
                    },
            } => {
                if let Some(font) = font_render_assets.get(text.style.font.id()) {
                    let logical_size = ui_node.size() / ui_render_target.scale_factor();
                    font.render(
                        scene_buffer,
                        *affine,
                        &text.value,
                        &text.style,
                        text.text_align,
                        text.max_advance,
                        *text_anchor,
                        Some(logical_size),
                        clip_bounds,
                    );
                }
            }
        }

        for _ in 0..layers {
            scene_buffer.pop_layer();
        }
    }
}

/// Reinitialize for renderer settings changes.
pub fn render_settings_change_detection(
    mut commands: Commands,
    render_settings: Res<VelloRenderSettings>,
) {
    if render_settings.is_changed() && !render_settings.is_added() {
        // Replace renderer
        tracing::info!("Render settings changed, re-initializing vello...");
        commands.remove_resource::<VelloRenderer>();
        commands.init_resource::<VelloRenderer>();
    }
}
