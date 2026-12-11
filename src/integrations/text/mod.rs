//! Components and text logic.

mod context;
mod font;
mod font_loader;
mod systems;

pub(crate) mod render;

pub use font::VelloFont;

type ShapedText = std::sync::Arc<parley::Layout<vello_gpu::peniko::Brush>>;

#[derive(Component, Default)]
struct WorldTextLayout(Option<ShapedText>);

impl WorldTextLayout {
    fn clear(
        mut world: bevy::ecs::world::DeferredWorld,
        context: bevy::ecs::lifecycle::HookContext,
    ) {
        if let Some(mut layout) = world.get_mut::<Self>(context.entity) {
            layout.0 = None;
        }
    }
}

#[derive(Component, Default)]
struct UiTextLayout(Option<ShapedText>);

impl UiTextLayout {
    fn clear(
        mut world: bevy::ecs::world::DeferredWorld,
        context: bevy::ecs::lifecycle::HookContext,
    ) {
        if let Some(mut layout) = world.get_mut::<Self>(context.entity) {
            layout.0 = None;
        }
    }
}

mod plugin;
pub(crate) use plugin::VelloTextIntegrationPlugin;

use bevy::{camera::visibility::VisibilityClass, prelude::*, ui::ContentSize};

/// Text rendered in world space relative to the entity transform and [`VelloTextAnchor`].
#[derive(Component, Default, Clone)]
#[require(
    WorldTextLayout,
    VelloTextAnchor,
    Transform,
    Visibility,
    VisibilityClass
)]
#[cfg_attr(feature = "picking", require(Pickable))]
#[component(on_add = bevy::camera::visibility::add_visibility_class::<VelloText2d>)]
#[component(on_remove = WorldTextLayout::clear)]
pub struct VelloText2d {
    /// The string to shape and draw.
    pub value: String,
    /// The font, sizing, spacing, and brush used to lay out and draw the text.
    pub style: VelloTextStyle,
    /// The horizontal alignment of lines within the text layout.
    pub text_align: VelloTextAlign,
    /// The maximum line width for wrapping in local units. `None` leaves the width unconstrained.
    pub max_advance: Option<f32>,
}

/// Text measured for Bevy UI layout and positioned inside the node by [`VelloTextAnchor`].
#[derive(Component, Default, Clone)]
#[require(
    UiTextLayout,
    ContentSize,
    VelloTextAnchor,
    UiTransform,
    Visibility,
    VisibilityClass
)]
#[component(on_add = bevy::camera::visibility::add_visibility_class::<UiVelloText>)]
#[component(on_remove = UiTextLayout::clear)]
pub struct UiVelloText {
    /// The string to measure, shape, and draw.
    pub value: String,
    /// The font, sizing, spacing, and brush used to measure and draw the text.
    pub style: VelloTextStyle,
    /// The horizontal alignment of lines within the text layout.
    pub text_align: VelloTextAlign,
    /// The maximum line width for wrapping in logical pixels. `None` leaves the width unconstrained.
    pub max_advance: Option<f32>,
}

/// Typography and glyph drawing settings shared by world and UI text.
#[derive(Clone)]
pub struct VelloTextStyle {
    /// The font asset that supplies the family used to shape the text.
    pub font: Handle<VelloFont>,
    /// The brush used to fill the glyphs.
    pub brush: vello_gpu::peniko::Brush,
    /// The font size in text layout units.
    pub font_size: f32,
    /// Line height multiplier.
    pub line_height: f32,
    /// Extra spacing between words.
    pub word_spacing: f32,
    /// Extra spacing between letters.
    pub letter_spacing: f32,
    /// Optional variable font axis settings used when shaping the text.
    pub font_axes: VelloFontAxes,
}

// A style owns its font handle and can move freely. Use Bevy's ordinary
// clone-based scene template so omitted fields keep the text style defaults.
impl Unpin for VelloTextStyle {}

impl Default for VelloTextStyle {
    fn default() -> Self {
        Self {
            font: Default::default(),
            brush: vello_gpu::peniko::Brush::Solid(vello_gpu::peniko::Color::WHITE),
            font_size: 24.0,
            line_height: 1.0,
            word_spacing: 0.0,
            letter_spacing: 0.0,
            font_axes: Default::default(),
        }
    }
}

/// Describes the variable axes of a font.
///
/// https://fonts.google.com/knowledge/introducing_type/introducing_variable_fonts
///
/// Each axis is optional and only present if the font supports it.
#[derive(Default, Clone)]
pub struct VelloFontAxes {
    /// wght variable axis only if the font supports it
    ///
    /// https://fonts.google.com/knowledge/glossary/weight_axis
    pub weight: Option<f32>,
    /// wdth variable axis only if the font supports it
    ///
    /// https://fonts.google.com/knowledge/glossary/width_axis
    pub width: Option<f32>,
    /// opsz variable axis only if the font supports it
    ///
    /// https://fonts.google.com/knowledge/glossary/optical_size_axis
    pub optical_size: Option<f32>,
    /// ital variable axis only if the font supports it
    ///
    /// Mutually exclusive with `slant`.
    ///
    /// https://fonts.google.com/knowledge/glossary/italic_axis
    pub italic: bool,
    /// slnt variable axis only if the font supports it
    ///
    /// Mutually exclusive with `italic`.
    ///
    /// If italic is true, slant will be ignored.
    ///
    /// https://fonts.google.com/knowledge/glossary/slant_axis
    pub slant: Option<f32>,

    /// GRAD variable axis only if the font supports it
    ///
    /// https://fonts.google.com/knowledge/glossary/grade_axis
    pub grade: Option<f32>,

    /// XOPQ variable axis only if the font supports it
    ///
    /// https://fonts.google.com/knowledge/glossary/xopq_axis
    pub thick_stroke: Option<f32>,
    /// yopq variable axis only if the font supports it
    ///
    /// https://fonts.google.com/knowledge/glossary/yopq_axis
    pub thin_stroke: Option<f32>,

    /// XTRA variable axis only if the font supports it
    ///
    /// https://fonts.google.com/knowledge/glossary/xtra_axis
    pub counter_width: Option<f32>,

    /// YTUC variable axis only if the font supports it
    ///
    /// https://fonts.google.com/knowledge/glossary/ytuc_axis
    pub uppercase_height: Option<f32>,
    /// YTLC variable axis only if the font supports it
    ///
    /// https://fonts.google.com/knowledge/glossary/ytlc_axis
    pub lowercase_height: Option<f32>,

    /// YTAS variable axis only if the font supports it
    ///
    /// https://fonts.google.com/knowledge/glossary/ytas_axis
    pub ascender_height: Option<f32>,
    /// YTDE variable axis only if the font supports it
    ///
    /// https://fonts.google.com/knowledge/glossary/ytde_axis
    pub descender_depth: Option<f32>,

    /// YTFI variable axis only if the font supports it
    ///
    /// https://fonts.google.com/knowledge/glossary/ytfi_axis
    pub figure_height: Option<f32>,
}

/// Describes how the text is positioned relative to its [`Transform`]. It defaults to
/// [`VelloTextAnchor::BottomLeft`].
#[derive(Component, Default, Clone, Copy, PartialEq, Eq)]
pub enum VelloTextAnchor {
    /// Bounds start from the render position and advance up and to the right.
    BottomLeft,
    /// Bounds start from the render position and advance up.
    Bottom,
    /// Bounds start from the render position and advance up and to the left.
    BottomRight,

    /// Bounds start from the render position and advance right.
    Left,
    /// Bounds start from the render position and advance equally on both axes.
    #[default]
    Center,
    /// Bounds start from the render position and advance left.
    Right,

    /// Bounds start from the render position and advance down and to the right.
    TopLeft,
    /// Bounds start from the render position and advance down.
    Top,
    /// Bounds start from the render position and advance down and to the left.
    TopRight,
}

/// Alignment of a parley layout.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum VelloTextAlign {
    /// This is [`parley::Alignment::Left`] for LTR text and [`parley::Alignment::Right`] for RTL
    /// text.
    #[default]
    Start,
    /// This is [`parley::Alignment::Right`] for LTR text and [`parley::Alignment::Left`] for RTL
    /// text.
    End,
    /// Align content to the left edge.
    ///
    /// For alignment that should be aware of text direction, use [`parley::Alignment::Start`] or
    /// [`parley::Alignment::End`] instead.
    Left,
    /// Align each line centered within the container.
    Middle,
    /// Align content to the right edge.
    ///
    /// For alignment that should be aware of text direction, use [`parley::Alignment::Start`] or
    /// [`parley::Alignment::End`] instead.
    Right,
    /// Justify each line by spacing out content, except for the last line.
    Justified,
}

impl From<VelloTextAlign> for parley::Alignment {
    fn from(value: VelloTextAlign) -> Self {
        match value {
            VelloTextAlign::Start => parley::Alignment::Start,
            VelloTextAlign::End => parley::Alignment::End,
            VelloTextAlign::Left => parley::Alignment::Left,
            VelloTextAlign::Middle => parley::Alignment::Center,
            VelloTextAlign::Right => parley::Alignment::Right,
            VelloTextAlign::Justified => parley::Alignment::Justify,
        }
    }
}
