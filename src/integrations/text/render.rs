use crate::render::extract::{DrawView, ui_draw_view};
use bevy::{
    camera::visibility::RenderLayers,
    prelude::*,
    render::{
        Extract, camera::ExtractedCamera, sync_world::TemporaryRenderEntity, view::ExtractedView,
    },
    ui::{CalculatedClip, ComputedStackIndex},
};
use bevy::{camera::visibility::VisibleEntities, render::sync_world::RenderEntity};
use vello_gpu::kurbo::Affine;

use super::{
    ShapedText, UiTextLayout, UiVelloText, VelloFont, VelloText2d, VelloTextAnchor, WorldTextLayout,
};
use crate::render::{VelloEntityCountData, VelloView, prepare::PreparedAffine};

#[derive(Component, Clone)]
pub struct ExtractedVelloText2d {
    pub layout: ShapedText,
    pub brush: vello_gpu::peniko::Brush,
    pub text_anchor: VelloTextAnchor,
    pub transform: GlobalTransform,
}

#[derive(Component, Clone)]
pub struct ExtractedUiVelloText {
    pub layout: ShapedText,
    pub brush: vello_gpu::peniko::Brush,
    pub text_anchor: VelloTextAnchor,
    pub ui_transform: UiGlobalTransform,
    pub ui_node: ComputedNode,
    pub ui_stack_index: u32,
    pub ui_render_target: ComputedUiRenderTargetInfo,
    pub clip: CalculatedClip,
}

pub(super) fn extract_world_text(
    mut commands: Commands,
    views: Extract<Query<(&Camera, &RenderEntity, &VisibleEntities), With<VelloView>>>,
    query_scenes: Extract<
        Query<
            (
                &VelloText2d,
                &WorldTextLayout,
                &VelloTextAnchor,
                &GlobalTransform,
            ),
            Without<Node>,
        >,
    >,
    fonts: Extract<Res<Assets<VelloFont>>>,
    mut frame_data: ResMut<VelloEntityCountData>,
) {
    let mut n_texts = 0;

    for (camera, view, visible) in &views {
        if !camera.is_active {
            continue;
        }
        for &entity in visible.get(std::any::TypeId::of::<VelloText2d>()) {
            let Ok((text, layout, text_anchor, transform)) = query_scenes.get(entity) else {
                continue;
            };

            // Skip if font isn't loaded.
            let Some(layout) = layout
                .0
                .as_ref()
                .filter(|_| fonts.contains(&text.style.font))
            else {
                continue;
            };
            commands
                .spawn(ExtractedVelloText2d {
                    layout: layout.clone(),
                    brush: text.style.brush.clone(),
                    text_anchor: *text_anchor,
                    transform: *transform,
                })
                .insert((TemporaryRenderEntity::default(), DrawView(view.id())));
            n_texts += 1;
        }
    }

    frame_data.n_world_texts = n_texts;
}

pub(super) fn extract_ui_text(
    mut commands: Commands,
    views: Extract<Query<(&RenderEntity, Option<&RenderLayers>), With<VelloView>>>,
    query_scenes: Extract<
        Query<(
            &UiVelloText,
            &UiTextLayout,
            &VelloTextAnchor,
            &UiGlobalTransform,
            &InheritedVisibility,
            &ComputedUiTargetCamera,
            Option<&RenderLayers>,
            &ComputedNode,
            &ComputedStackIndex,
            &ComputedUiRenderTargetInfo,
            Option<&CalculatedClip>,
        )>,
    >,
    fonts: Extract<Res<Assets<VelloFont>>>,
    mut frame_data: ResMut<VelloEntityCountData>,
) {
    let mut n_texts = 0;

    for (
        text,
        layout,
        text_anchor,
        ui_transform,
        inherited_visibility,
        target_camera,
        render_layers,
        ui_node,
        ui_stack_index,
        ui_render_target,
        calc_clip,
    ) in query_scenes.iter()
    {
        // Skip if visibility conditions are not met.
        // UI does not check view visibility, only inherited visibility.
        if !inherited_visibility.get() {
            continue;
        }

        // Skip if font isn't loaded.
        let Some(layout) = layout
            .0
            .as_ref()
            .filter(|_| fonts.contains(&text.style.font))
        else {
            continue;
        };

        let Some(view) = ui_draw_view(target_camera, render_layers, &views) else {
            continue;
        };
        commands
            .spawn(ExtractedUiVelloText {
                layout: layout.clone(),
                brush: text.style.brush.clone(),
                text_anchor: *text_anchor,
                ui_transform: *ui_transform,
                ui_node: *ui_node,
                ui_stack_index: ui_stack_index.0,
                ui_render_target: *ui_render_target,
                clip: calc_clip.cloned().unwrap_or_default(),
            })
            .insert((TemporaryRenderEntity::default(), view));
        n_texts += 1;
    }

    frame_data.n_ui_texts = n_texts;
}

pub fn prepare_text_affines(
    mut commands: Commands,
    views: Query<(&ExtractedCamera, &ExtractedView), (With<Camera2d>, With<VelloView>)>,
    render_entities: Query<(Entity, &DrawView, &ExtractedVelloText2d)>,
    render_ui_entities: Query<(Entity, &ExtractedUiVelloText)>,
) {
    // Render UI
    for (entity, render_entity) in render_ui_entities.iter() {
        let pixel_scale = render_entity.ui_render_target.scale_factor();
        let pixel_scale_matrix = Mat4::from_scale(Vec3::new(pixel_scale, pixel_scale, 1.0));
        let ui_transform = render_entity.ui_transform;

        // A transposed (flipped over its diagonal) PostScript matrix
        // | a c e |
        // | b d f |
        // | 0 0 1 |
        //
        // Components
        // | scale_x skew_x translate_x |
        // | skew_y scale_y translate_y |
        // | skew_z skew_z scale_z |
        //
        // rotate (z)
        // | cos(θ) -sin(θ) translate_x |
        // | sin(θ) cos(θ) translate_y |
        // | skew_z skew_z scale_z |
        //
        // The order of operations is important, as it affects the final transformation matrix.
        //
        // Order of operations:
        // 1. Scale
        // 2. Rotate
        // 3. Translate
        let transform: [f64; 6] = {
            // Convert UiGlobalTransform to Mat4
            let mat2 = ui_transform.matrix2;
            let translation = ui_transform.translation;
            let model_matrix = Mat4::from_cols_array_2d(&[
                [mat2.x_axis.x, mat2.x_axis.y, 0.0, 0.0],
                [mat2.y_axis.x, mat2.y_axis.y, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [translation.x, translation.y, 0.0, 1.0],
            ]);

            // Transform chain: ui_transform (already in px) → pixel_scale
            let raw_transform = model_matrix * pixel_scale_matrix;
            let transform = raw_transform.to_cols_array();
            [
                transform[0] as f64,  // a // scale_x
                transform[1] as f64,  // b // skew_y
                transform[4] as f64,  // c // skew_x
                transform[5] as f64,  // d // scale_y
                transform[12] as f64, // e // translate_x
                transform[13] as f64, // f // translate_y
            ]
        };

        commands
            .entity(entity)
            .insert(PreparedAffine(Affine::new(transform)));
    }

    // Render World
    for (entity, owner, render_entity) in render_entities.iter() {
        let Ok((camera, view)) = views.get(owner.0) else {
            continue;
        };
        let Some(size_pixels) = camera.physical_viewport_size else {
            continue;
        };
        let world_transform = render_entity.transform;

        // A transposed (flipped over its diagonal) PostScript matrix
        // | a c e |
        // | b d f |
        // | 0 0 1 |
        //
        // Components
        // | scale_x skew_x translate_x |
        // | skew_y scale_y translate_y |
        // | skew_z skew_z scale_z |
        //
        // rotate (z)
        // | cos(θ) -sin(θ) translate_x |
        // | sin(θ) cos(θ) translate_y |
        // | skew_z skew_z scale_z |
        //
        // The order of operations is important, as it affects the final transformation matrix.
        //
        // Order of operations:
        // 1. Scale
        // 2. Rotate
        // 3. Translate
        let transform: [f64; 6] = {
            let ndc_to_pixels_matrix = {
                let (pixels_x, pixels_y) = (size_pixels.x as f32, size_pixels.y as f32);
                Mat4::from_cols_array_2d(&[
                    [pixels_x / 2.0, 0.0, 0.0, pixels_x / 2.0],
                    [0.0, pixels_y / 2.0, 0.0, pixels_y / 2.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                ])
                .transpose()
            };
            let view_proj_matrix = {
                let mut view_mat = view.world_from_view.to_matrix();
                // Flip Y-axis to match Vello's y-down coordinate space
                view_mat.w_axis.y *= -1.0;
                let proj_mat = view.clip_from_view;
                proj_mat * view_mat.inverse()
            };
            let model_matrix = {
                let mut model_matrix = world_transform.to_matrix();
                // Flip Y-axis to match Vello's y-down coordinate space
                model_matrix.w_axis.y *= -1.0;
                model_matrix
            };

            // Transform chain: world → view → projection → NDC → pixels
            let raw_transform = ndc_to_pixels_matrix * view_proj_matrix * model_matrix;
            let transform = raw_transform.to_cols_array();

            // Negate skew_x and skew_y to match rotation of the Bevy's y-up world
            [
                transform[0] as f64,  // a // scale_x
                -transform[1] as f64, // b // skew_y
                -transform[4] as f64, // c // skew_x
                transform[5] as f64,  // d // scale_y
                transform[12] as f64, // e // translate_x
                transform[13] as f64, // f // translate_y
            ]
        };

        commands
            .entity(entity)
            .insert(PreparedAffine(Affine::new(transform)));
    }
}
