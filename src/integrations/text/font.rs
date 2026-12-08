use bevy::{prelude::*, reflect::TypePath, render::render_asset::RenderAsset};
use parley::{
    FontFamily, FontStyle, FontVariation, FontVariations, Layout, PositionedLayoutItem,
    RangedBuilder, StyleProperty, setting::Tag,
};
use vello::{
    Scene,
    kurbo::Affine,
    peniko::{Brush, Fill},
};

use super::{VelloFontAxes, VelloTextAnchor, context::LOCAL_FONT_CONTEXT};
use crate::{
    integrations::text::context::{LOCAL_LAYOUT_CONTEXT, get_global_font_context},
    prelude::{VelloTextAlign, VelloTextStyle},
};

/// A font asset that selects a family for shaping text with Parley.
#[derive(Asset, TypePath, Debug, Clone)]
pub struct VelloFont {
    /// Defaults to Bevy's bevy_text default font family name.
    ///
    /// https://github.com/bevyengine/bevy/tree/v0.15.3/crates/bevy_text/src/FiraMono-subset.ttf
    pub(crate) family_name: String,
    /// The original font data stored with the asset.
    pub bytes: Vec<u8>,
}

impl RenderAsset for VelloFont {
    type SourceAsset = VelloFont;

    type Param = ();

    fn prepare_asset(
        source_asset: Self::SourceAsset,
        _asset_id: AssetId<Self::SourceAsset>,
        _param: &mut bevy::ecs::system::SystemParamItem<Self::Param>,
        _previous_asset: Option<&Self>,
    ) -> Result<Self, bevy::render::render_asset::PrepareAssetError<Self::SourceAsset>> {
        Ok(source_asset)
    }
}

impl VelloFont {
    /// Store `font_data` with the default family name, Fira Mono. This constructor
    /// does not register the bytes for shaping.
    pub fn new(font_data: Vec<u8>) -> Self {
        Self {
            bytes: font_data,
            family_name: "Fira Mono".to_string(),
        }
    }

    /// Shape `value` using this font family and the typographic settings in `style`.
    ///
    /// `max_advance` sets the line width for wrapping, or `None` leaves it unconstrained.
    /// `text_align` controls the alignment of the resulting lines.
    pub fn layout(
        &self,
        value: &str,
        style: &VelloTextStyle,
        text_align: VelloTextAlign,
        max_advance: Option<f32>,
    ) -> Layout<Brush> {
        LOCAL_FONT_CONTEXT.with_borrow_mut(|font_context| {
            if font_context.is_none() {
                *font_context = Some(get_global_font_context().clone());
            }

            let font_context = font_context.as_mut().unwrap();

            LOCAL_LAYOUT_CONTEXT.with_borrow_mut(|layout_context| {
                let mut builder = layout_context.ranged_builder(font_context, value, 1.0, true);

                apply_font_styles(&mut builder, style);
                apply_variable_axes(&mut builder, &style.font_axes);

                builder.push_default(FontFamily::named(&self.family_name));

                let mut layout = builder.build(value);
                layout.break_all_lines(max_advance);
                layout.align(text_align.into(), parley::AlignmentOptions::default());

                layout
            })
        })
    }

    #[expect(clippy::too_many_arguments, reason = "Common lint in bevy")]
    pub(crate) fn render(
        &self,
        scene: &mut Scene,
        mut transform: Affine,
        value: &str,
        style: &VelloTextStyle,
        text_align: VelloTextAlign,
        max_advance: Option<f32>,
        text_anchor: VelloTextAnchor,
        ui_content: Option<Vec2>,
        clip: Option<vello::kurbo::Rect>,
    ) {
        let layout = self.layout(value, style, text_align, max_advance);

        let text_w = layout.width() as f64;
        let text_h = layout.height() as f64;

        let (dx, dy) = if let Some(content_size) = ui_content {
            compute_ui_anchor_offset(text_anchor, text_w, text_h, content_size.x, content_size.y)
        } else {
            compute_world_anchor_offset(text_anchor, text_w, text_h)
        };

        // The anchor is measured in layout coordinates, before scale and rotation.
        transform = transform.pre_translate((dx, dy).into());

        // Precompute Y-axis clip range for vertical line culling (CPU-side).
        // Inverse-transform the clip rect corners to layout space and compute
        // their vertical AABB. Horizontal clipping is handled by Vello's
        // GPU-side clip path.
        let cull_y: Option<(f64, f64)> = clip.and_then(|r| {
            let inv = transform.inverse();
            // A zero-determinant affine has no inverse — skip culling.
            // Affine::inverse() returns an identity-ish result for singular
            // matrices, so check the determinant explicitly.
            let c = transform.as_coeffs();
            let det = c[0] * c[3] - c[1] * c[2];
            if det.abs() < f64::EPSILON {
                return None;
            }
            // Map clip-rect corners to layout space, extract Y-axis AABB.
            let corners = [
                inv * vello::kurbo::Point::new(r.x0, r.y0),
                inv * vello::kurbo::Point::new(r.x1, r.y0),
                inv * vello::kurbo::Point::new(r.x0, r.y1),
                inv * vello::kurbo::Point::new(r.x1, r.y1),
            ];
            let y_min = corners.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
            let y_max = corners
                .iter()
                .map(|p| p.y)
                .fold(f64::NEG_INFINITY, f64::max);
            Some((y_min, y_max))
        });

        'lines: for line in layout.lines() {
            // Vertical line culling using Parley's LineMetrics. block_min_coord is the
            // line top (including ascenders), block_max_coord is the bottom (including
            // descenders). Lines emit top-to-bottom, so exceeding y_max means
            // all remaining lines are outside (early exit).
            if let Some((y_min, y_max)) = cull_y {
                let lm = line.metrics();
                if (lm.block_max_coord as f64) < y_min {
                    continue;
                }
                if (lm.block_min_coord as f64) > y_max {
                    break 'lines;
                }
            }

            for item in line.items() {
                let PositionedLayoutItem::GlyphRun(glyph_run) = item else {
                    continue;
                };

                let run = glyph_run.run();
                let font = run.font();
                let font_size = run.font_size();
                let synthesis = run.synthesis();
                let glyph_xform = synthesis
                    .skew()
                    .map(|angle| Affine::skew(angle.to_radians().tan() as f64, 0.0));

                scene
                    .draw_glyphs(font)
                    .brush(&style.brush)
                    .hint(true)
                    .transform(transform)
                    .glyph_transform(glyph_xform)
                    .font_size(font_size)
                    .normalized_coords(run.normalized_coords())
                    .draw(
                        Fill::NonZero,
                        glyph_run.positioned_glyphs().map(|glyph| vello::Glyph {
                            id: glyph.id,
                            x: glyph.x,
                            y: glyph.y,
                        }),
                    );
            }
        }
    }
}

/// Applies the font styles to the text
///
/// font_size - font size
/// line_height - line height
/// word_spacing - extra spacing between words
/// letter_spacing - extra spacing between letters
fn apply_font_styles(builder: &mut RangedBuilder<'_, Brush>, style: &VelloTextStyle) {
    builder.push_default(StyleProperty::FontSize(style.font_size));
    builder.push_default(StyleProperty::LineHeight(
        parley::LineHeight::MetricsRelative(style.line_height),
    ));
    builder.push_default(StyleProperty::WordSpacing(style.word_spacing));
    builder.push_default(StyleProperty::LetterSpacing(style.letter_spacing));
}

/// Applies the variable axes to the text
///
/// wght - font weight
/// wdth - font width
/// opsz - optical size
/// ital - italic
/// slnt - slant
/// GRAD - grade
/// XOPQ - thick stroke
/// YOPQ - thin stroke
/// YTUC - uppercase height
/// YTLC - lowercase height
/// YTAS - ascender height
/// YTDE - descender depth
/// YTFI - figure height
fn apply_variable_axes(builder: &mut RangedBuilder<'_, Brush>, axes: &VelloFontAxes) {
    let variable_axes: Vec<_> = [
        (b"wght", axes.weight),
        (b"wdth", axes.width),
        (b"opsz", axes.optical_size),
        (b"GRAD", axes.grade),
        (b"XOPQ", axes.thick_stroke),
        (b"YOPQ", axes.thin_stroke),
        (b"XTRA", axes.counter_width),
        (b"YTUC", axes.uppercase_height),
        (b"YTLC", axes.lowercase_height),
        (b"YTAS", axes.ascender_height),
        (b"YTDE", axes.descender_depth),
        (b"YTFI", axes.figure_height),
    ]
    .into_iter()
    .filter_map(|(tag, value)| value.map(|value| FontVariation::new(Tag::new(tag), value)))
    .collect();

    if axes.italic {
        builder.push_default(StyleProperty::FontStyle(FontStyle::Italic));
    } else if axes.slant.is_some() {
        builder.push_default(StyleProperty::FontStyle(FontStyle::Oblique(axes.slant)));
    }

    builder.push_default(StyleProperty::FontVariations(FontVariations::List(
        variable_axes.into(),
    )));
}

/// Computes the (dx, dy) translation offset for world-space text anchoring.
///
/// Positions the text bounding box relative to the transform origin.
/// `TopLeft=(0,0)` means text grows down-right from origin.
pub(crate) fn compute_world_anchor_offset(
    text_anchor: VelloTextAnchor,
    text_w: f64,
    text_h: f64,
) -> (f64, f64) {
    match text_anchor {
        VelloTextAnchor::TopLeft => (0.0, 0.0),
        VelloTextAnchor::Left => (0.0, -text_h / 2.0),
        VelloTextAnchor::BottomLeft => (0.0, -text_h),
        VelloTextAnchor::Top => (-text_w / 2.0, 0.0),
        VelloTextAnchor::Center => (-text_w / 2.0, -text_h / 2.0),
        VelloTextAnchor::Bottom => (-text_w / 2.0, -text_h),
        VelloTextAnchor::TopRight => (-text_w, 0.0),
        VelloTextAnchor::Right => (-text_w, -text_h / 2.0),
        VelloTextAnchor::BottomRight => (-text_w, -text_h),
    }
}

/// Computes the (dx, dy) translation offset for UI text anchoring.
///
/// Aligns text within the node's content box. The UiGlobalTransform places the
/// origin at the node's center, so we compute offsets relative to that center
/// to position text according to the anchor.
pub(crate) fn compute_ui_anchor_offset(
    text_anchor: VelloTextAnchor,
    text_w: f64,
    text_h: f64,
    node_w: f32,
    node_h: f32,
) -> (f64, f64) {
    let node_w = node_w as f64;
    let node_h = node_h as f64;
    let top_left_x = -node_w / 2.0;
    let top_left_y = -node_h / 2.0;

    let (anchor_x, anchor_y) = match text_anchor {
        VelloTextAnchor::TopLeft => (0.0, 0.0),
        VelloTextAnchor::Top => ((node_w - text_w) / 2.0, 0.0),
        VelloTextAnchor::TopRight => (node_w - text_w, 0.0),
        VelloTextAnchor::Left => (0.0, (node_h - text_h) / 2.0),
        VelloTextAnchor::Center => ((node_w - text_w) / 2.0, (node_h - text_h) / 2.0),
        VelloTextAnchor::Right => (node_w - text_w, (node_h - text_h) / 2.0),
        VelloTextAnchor::BottomLeft => (0.0, node_h - text_h),
        VelloTextAnchor::Bottom => ((node_w - text_w) / 2.0, node_h - text_h),
        VelloTextAnchor::BottomRight => (node_w - text_w, node_h - text_h),
    };

    (top_left_x + anchor_x, top_left_y + anchor_y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arabic_kasra_renders_below_the_baseline() {
        let font = super::super::font_loader::load_into_font_context(
            include_bytes!("../../../examples/assets/DejaVuSans.ttf").to_vec(),
        );
        let style = VelloTextStyle {
            font_size: 40.0,
            ..default()
        };
        let text = "بِ";
        let align = VelloTextAlign::Start;
        let layout = font.layout(text, &style, align, None);
        let baseline = layout.lines().next().unwrap().metrics().baseline;
        let mut scene = Scene::new();
        font.render(
            &mut scene,
            Affine::IDENTITY,
            text,
            &style,
            align,
            None,
            VelloTextAnchor::TopLeft,
            None,
            None,
        );
        let glyphs = &scene.encoding().resources.glyphs;
        assert_eq!(glyphs.len(), 2);
        assert!(glyphs.iter().any(|glyph| glyph.y > baseline));
    }

    // --- World-space text ---

    #[test]
    fn world_center_offsets_by_half_text_dims() {
        let (dx, dy) = compute_world_anchor_offset(VelloTextAnchor::Center, 200.0, 40.0);
        assert_eq!((dx, dy), (-100.0, -20.0));
    }

    #[test]
    fn world_top_left_is_zero() {
        let (dx, dy) = compute_world_anchor_offset(VelloTextAnchor::TopLeft, 200.0, 40.0);
        assert_eq!((dx, dy), (0.0, 0.0));
    }

    #[test]
    fn world_bottom_right_offsets_by_full_text_dims() {
        let (dx, dy) = compute_world_anchor_offset(VelloTextAnchor::BottomRight, 200.0, 40.0);
        assert_eq!((dx, dy), (-200.0, -40.0));
    }

    // --- UI text ---
    // Anchor positions text within the node's content box.
    // Transform origin is at the node's CENTER (UiGlobalTransform origin).
    //
    // Given: node 400x200, text 200x40
    // Top-left corner is at (-200, -100) from center
    //
    // TopLeft:     (-200, -100)
    // Center:      (-100, -20)
    // BottomRight: (0, 60)

    const NODE_W: f32 = 400.0;
    const NODE_H: f32 = 200.0;
    const TEXT_W: f64 = 200.0;
    const TEXT_H: f64 = 40.0;

    #[test]
    fn ui_top_left_positions_at_node_top_left() {
        let (dx, dy) =
            compute_ui_anchor_offset(VelloTextAnchor::TopLeft, TEXT_W, TEXT_H, NODE_W, NODE_H);
        assert_eq!((dx, dy), (-200.0, -100.0));
    }

    #[test]
    fn ui_center_centers_text_in_node() {
        let (dx, dy) =
            compute_ui_anchor_offset(VelloTextAnchor::Center, TEXT_W, TEXT_H, NODE_W, NODE_H);
        assert_eq!((dx, dy), (-100.0, -20.0));
    }

    #[test]
    fn ui_bottom_right_positions_at_node_bottom_right() {
        let (dx, dy) =
            compute_ui_anchor_offset(VelloTextAnchor::BottomRight, TEXT_W, TEXT_H, NODE_W, NODE_H);
        assert_eq!((dx, dy), (0.0, 60.0));
    }

    #[test]
    fn ui_left_vertically_centers_at_left_edge() {
        let (dx, dy) =
            compute_ui_anchor_offset(VelloTextAnchor::Left, TEXT_W, TEXT_H, NODE_W, NODE_H);
        assert_eq!((dx, dy), (-200.0, -20.0));
    }

    #[test]
    fn ui_top_right_positions_at_node_top_right() {
        let (dx, dy) =
            compute_ui_anchor_offset(VelloTextAnchor::TopRight, TEXT_W, TEXT_H, NODE_W, NODE_H);
        assert_eq!((dx, dy), (0.0, -100.0));
    }

    #[test]
    fn ui_bottom_centers_at_bottom_edge() {
        let (dx, dy) =
            compute_ui_anchor_offset(VelloTextAnchor::Bottom, TEXT_W, TEXT_H, NODE_W, NODE_H);
        assert_eq!((dx, dy), (-100.0, 60.0));
    }

    #[test]
    fn ui_top_centers_at_top_edge() {
        let (dx, dy) =
            compute_ui_anchor_offset(VelloTextAnchor::Top, TEXT_W, TEXT_H, NODE_W, NODE_H);
        assert_eq!((dx, dy), (-100.0, -100.0));
    }

    #[test]
    fn ui_right_vertically_centers_at_right_edge() {
        let (dx, dy) =
            compute_ui_anchor_offset(VelloTextAnchor::Right, TEXT_W, TEXT_H, NODE_W, NODE_H);
        assert_eq!((dx, dy), (0.0, -20.0));
    }

    #[test]
    fn ui_bottom_left_positions_at_node_bottom_left() {
        let (dx, dy) =
            compute_ui_anchor_offset(VelloTextAnchor::BottomLeft, TEXT_W, TEXT_H, NODE_W, NODE_H);
        assert_eq!((dx, dy), (-200.0, 60.0));
    }

    #[test]
    fn centered_text_stays_at_the_anchor_under_scale_and_rotation() {
        let font = super::super::font_loader::load_into_font_context(
            include_bytes!("../../../examples/assets/DejaVuSans.ttf").to_vec(),
        );
        let style = VelloTextStyle::default();
        let align = VelloTextAlign::Start;
        let layout = font.layout("Hello", &style, align, None);
        let center = vello::kurbo::Point::new(
            f64::from(layout.width()) / 2.0,
            f64::from(layout.height()) / 2.0,
        );
        // A quarter turn at 2x scale, with the entity origin at (500, 300).
        let transform = Affine::new([0.0, 2.0, -2.0, 0.0, 500.0, 300.0]);
        for node in [None, Some(Vec2::new(200.0, 100.0))] {
            let mut scene = Scene::new();
            font.render(
                &mut scene,
                transform,
                "Hello",
                &style,
                align,
                None,
                VelloTextAnchor::Center,
                node,
                None,
            );
            let run = &scene.encoding().resources.glyph_runs[0];
            let rendered_center = run.transform.to_kurbo() * center;
            assert!(rendered_center.distance((500.0, 300.0).into()) < 0.001);
        }
    }

    #[test]
    fn ui_center_is_origin_when_text_fills_node() {
        let (ui_dx, ui_dy) =
            compute_ui_anchor_offset(VelloTextAnchor::Center, 400.0, 200.0, 400.0, 200.0);
        assert_eq!((ui_dx, ui_dy), (-200.0, -100.0));

        let (ui_tl_dx, ui_tl_dy) =
            compute_ui_anchor_offset(VelloTextAnchor::TopLeft, 400.0, 200.0, 400.0, 200.0);
        assert_eq!((ui_tl_dx, ui_tl_dy), (-200.0, -100.0));

        let (w_dx, w_dy) = compute_world_anchor_offset(VelloTextAnchor::TopLeft, 400.0, 200.0);
        assert_eq!((w_dx, w_dy), (0.0, 0.0));
    }
}
