//! Retained, view-independent geometry. Vello GPU rasterizes paths in device
//! coordinates, so apply each camera transform when replaying these commands.
use std::sync::Arc;

use crate::render::VelloFrameProfileData;
use vello_gpu::{
    kurbo::{Affine, BezPath, Rect, Shape, Stroke},
    peniko::{BlendMode, Brush, BrushRef, Fill, ImageBrushRef},
};

/// Vector drawing commands in entity-local coordinates, shared across extracted views.
#[derive(Clone, Default, Debug)]
pub struct Scene(Arc<Vec<Command>>);

#[derive(Clone, Debug)]
enum Command {
    Draw {
        style: Style,
        transform: Affine,
        brush: Box<Brush>,
        paint_transform: Affine,
        geometry: Geometry,
    },
    Layer {
        fill: Fill,
        blend: BlendMode,
        alpha: f32,
        transform: Affine,
        path: BezPath,
    },
    Clip {
        fill: Fill,
        transform: Affine,
        path: BezPath,
    },
    BlurredRect {
        path: BezPath,
        transform: Affine,
        rect: Rect,
        color: vello_gpu::peniko::Color,
        radius: f32,
        deviation: f32,
        invert: bool,
    },
    Pop,
    Append(Affine, Scene),
    #[cfg(feature = "text")]
    Glyphs(Box<Glyphs>),
}

#[derive(Clone, Debug)]
enum Geometry {
    Rect(Rect),
    Path(BezPath),
}

#[derive(Clone, Debug)]
enum Style {
    Fill(Fill),
    Stroke(Stroke),
}

#[cfg(feature = "text")]
#[derive(Clone, Debug)]
pub(crate) struct Glyphs {
    pub font: vello_gpu::peniko::FontData,
    pub size: f32,
    pub brush: Brush,
    pub transform: Affine,
    pub glyph_transform: Affine,
    pub coords: Vec<i16>,
    pub glyphs: Vec<glifo::Glyph>,
}

impl Scene {
    /// Create an empty recording.
    pub fn new() -> Self {
        Self::default()
    }
    /// Remove all drawing commands.
    pub fn reset(&mut self) {
        if let Some(commands) = Arc::get_mut(&mut self.0) {
            commands.clear();
        } else {
            self.0 = Arc::default();
        }
    }
    /// Append another recording, optionally transforming it into these local coordinates.
    pub fn append(&mut self, scene: &Scene, transform: Option<Affine>) {
        Arc::make_mut(&mut self.0).push(Command::Append(
            transform.unwrap_or(Affine::IDENTITY),
            scene.clone(),
        ));
    }
    /// Fill a shape with a brush.
    pub fn fill<'a>(
        &mut self,
        fill: Fill,
        transform: Affine,
        brush: impl Into<BrushRef<'a>>,
        brush_transform: Option<Affine>,
        shape: &impl Shape,
    ) {
        self.draw(
            Style::Fill(fill),
            transform,
            brush.into(),
            brush_transform,
            shape,
        );
    }
    /// Stroke the outline of a shape.
    pub fn stroke<'a>(
        &mut self,
        stroke: &Stroke,
        transform: Affine,
        brush: impl Into<BrushRef<'a>>,
        brush_transform: Option<Affine>,
        shape: &impl Shape,
    ) {
        self.draw(
            Style::Stroke(stroke.clone()),
            transform,
            brush.into(),
            brush_transform,
            shape,
        );
    }
    fn draw(
        &mut self,
        style: Style,
        transform: Affine,
        brush: BrushRef<'_>,
        paint_transform: Option<Affine>,
        shape: &impl Shape,
    ) {
        let geometry = shape
            .as_rect()
            .map(Geometry::Rect)
            .unwrap_or_else(|| Geometry::Path(shape.to_path(0.1)));
        Arc::make_mut(&mut self.0).push(Command::Draw {
            style,
            transform,
            brush: Box::new(brush.to_owned()),
            paint_transform: paint_transform.unwrap_or(Affine::IDENTITY),
            geometry,
        });
    }
    /// Draw an image at its intrinsic pixel size.
    pub fn draw_image<'a>(&mut self, image: impl Into<ImageBrushRef<'a>>, transform: Affine) {
        let image = image.into();
        let rect = Rect::new(0., 0., image.image.width.into(), image.image.height.into());
        self.fill(
            Fill::NonZero,
            transform,
            BrushRef::Image(image),
            None,
            &rect,
        );
    }
    /// Draw a rounded rectangle with a Gaussian blur.
    pub fn draw_blurred_rounded_rect(
        &mut self,
        transform: Affine,
        rect: Rect,
        color: vello_gpu::peniko::Color,
        radius: f64,
        std_dev: f64,
    ) {
        let extent = 2.5 * std_dev.max(0.);
        self.draw_blurred_rounded_rect_in(
            &rect.inflate(extent, extent),
            transform,
            rect,
            color,
            radius,
            std_dev,
            false,
        );
    }
    /// Draw a blurred rounded rectangle within a shape, optionally inverting its coverage.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_blurred_rounded_rect_in(
        &mut self,
        shape: &impl Shape,
        transform: Affine,
        rect: Rect,
        color: vello_gpu::peniko::Color,
        radius: f64,
        std_dev: f64,
        invert: bool,
    ) {
        Arc::make_mut(&mut self.0).push(Command::BlurredRect {
            path: shape.to_path(0.1),
            transform,
            rect,
            color,
            radius: radius as f32,
            deviation: std_dev.max(0.) as f32,
            invert,
        });
    }
    /// Open a compositing layer clipped to the given shape.
    pub fn push_layer(
        &mut self,
        fill: Fill,
        blend: impl Into<BlendMode>,
        alpha: f32,
        transform: Affine,
        shape: &impl Shape,
    ) {
        Arc::make_mut(&mut self.0).push(Command::Layer {
            fill,
            blend: blend.into(),
            alpha,
            transform,
            path: shape.to_path(0.1),
        });
    }
    /// Open a clipping layer.
    pub fn push_clip_layer(&mut self, fill: Fill, transform: Affine, shape: &impl Shape) {
        Arc::make_mut(&mut self.0).push(Command::Clip {
            fill,
            transform,
            path: shape.to_path(0.1),
        });
    }
    /// Close the current layer.
    pub fn pop_layer(&mut self) {
        Arc::make_mut(&mut self.0).push(Command::Pop);
    }

    #[cfg(feature = "text")]
    pub(crate) fn glyphs(&mut self, run: Glyphs) {
        Arc::make_mut(&mut self.0).push(Command::Glyphs(Box::new(run)));
    }

    #[cfg(all(test, feature = "text"))]
    pub(crate) fn first_glyph_run(&self) -> &Glyphs {
        self.0
            .iter()
            .find_map(|c| {
                if let Command::Glyphs(run) = c {
                    Some(run)
                } else {
                    None
                }
            })
            .unwrap()
    }

    pub(crate) fn replay(
        &self,
        target: &mut vello_gpu::Scene,
        resources: &mut vello_gpu::Resources,
        textures: &mut crate::render::images::ImageBindings,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        stats: &mut VelloFrameProfileData,
    ) {
        let mut replay = Replay {
            target,
            resources,
            textures,
            device,
            queue,
            stats,
            layers: Vec::new(),
        };
        replay.scene(self, Affine::IDENTITY);
    }
}

#[derive(Clone, Copy)]
enum LayerKind {
    Clip,
    Composite,
}

struct Replay<'a> {
    layers: Vec<LayerKind>,
    target: &'a mut vello_gpu::Scene,
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    resources: &'a mut vello_gpu::Resources,
    textures: &'a mut crate::render::images::ImageBindings,
    device: &'a wgpu::Device,
    queue: &'a wgpu::Queue,
    stats: &'a mut VelloFrameProfileData,
}

impl Replay<'_> {
    fn scene(&mut self, scene: &Scene, parent: Affine) {
        for cmd in scene.0.iter() {
            match cmd {
                Command::Append(t, child) => self.scene(child, parent * *t),
                Command::Draw {
                    style,
                    transform,
                    brush,
                    paint_transform,
                    geometry,
                } => {
                    self.target.set_transform(parent * *transform);
                    self.target.set_paint_transform(*paint_transform);
                    self.paint(brush);
                    self.stats.n_paths += 1;
                    self.stats.n_path_segs += match geometry {
                        Geometry::Rect(_) => 4,
                        Geometry::Path(p) => p.segments().count() as u32,
                    };
                    match style {
                        Style::Fill(fill) => {
                            self.target.set_fill_rule(*fill);
                            match geometry {
                                Geometry::Rect(r) => self.target.fill_rect(r),
                                Geometry::Path(p) => self.target.fill_path(p),
                            }
                        }
                        Style::Stroke(stroke) => {
                            self.target.set_stroke(stroke.clone());
                            match geometry {
                                Geometry::Rect(r) => self.target.stroke_rect(r),
                                Geometry::Path(p) => self.target.stroke_path(p),
                            }
                        }
                    }
                }
                Command::Layer {
                    fill,
                    blend,
                    alpha,
                    transform,
                    path,
                } => {
                    self.target.set_transform(parent * *transform);
                    self.target.set_fill_rule(*fill);
                    self.target
                        .push_layer(Some(path), Some(*blend), Some(*alpha), None, None);
                    self.layers.push(LayerKind::Composite);
                    self.stats.n_clips += 1;
                    self.stats.n_open_clips += 1;
                }
                Command::BlurredRect {
                    path,
                    transform,
                    rect,
                    color,
                    radius,
                    deviation,
                    invert,
                } => {
                    self.target.set_transform(parent * *transform);
                    self.target.reset_paint_transform();
                    self.target.set_paint(*color);
                    self.target.set_fill_rule(Fill::NonZero);
                    self.target
                        .fill_blurred_rounded_rect_in(path, rect, *radius, *deviation, *invert);
                    self.stats.n_paths += 1;
                    self.stats.n_path_segs += path.segments().count() as u32;
                }
                Command::Clip {
                    fill,
                    transform,
                    path,
                } => {
                    self.target.set_transform(parent * *transform);
                    self.target.set_fill_rule(*fill);
                    self.target.push_clip_path(path);
                    self.layers.push(LayerKind::Clip);
                    self.stats.n_clips += 1;
                    self.stats.n_open_clips += 1;
                }
                Command::Pop => {
                    match self.layers.pop() {
                        Some(LayerKind::Clip) => self.target.pop_clip(),
                        Some(LayerKind::Composite) => self.target.pop_layer(),
                        None => continue,
                    }
                    self.stats.n_clips += 1;
                    self.stats.n_open_clips -= 1;
                }
                #[cfg(feature = "text")]
                Command::Glyphs(run) => {
                    self.target.set_transform(parent * run.transform);
                    self.target.reset_paint_transform();
                    self.paint(&run.brush);
                    self.target.set_fill_rule(Fill::NonZero);
                    let result = self
                        .target
                        .glyph_run(self.resources, &run.font)
                        .hint(true)
                        .font_size(run.size)
                        .normalized_coords(&run.coords)
                        .glyph_transform(run.glyph_transform)
                        .fill_glyphs(run.glyphs.iter().copied());
                    if let Err(error) = result {
                        bevy::log::warn_once!("Vello GPU skipped glyphs: {error}");
                    }
                    self.stats.n_glyph_runs += 1;
                    self.stats.n_glyphs += run.glyphs.len() as u32;
                }
            }
        }
    }

    fn paint(&mut self, brush: &Brush) {
        match brush {
            Brush::Solid(c) => self.target.set_paint(*c),
            Brush::Gradient(g) => self.target.set_paint(g.clone()),
            Brush::Image(b) => {
                let data = &b.image;
                let id = vello_gpu::TextureId(data.data.id());
                if !self.textures.textures.contains(id)
                    && !self.textures.bind_pixels(self.device, self.queue, data)
                {
                    self.target.set_paint(vello_gpu::peniko::Color::TRANSPARENT);
                    return;
                }
                self.target.set_paint(vello_gpu::Image {
                    image: vello_gpu::ImageSource::external_texture(
                        id,
                        vello_gpu::TextureRegion::Full,
                        true,
                    ),
                    sampler: b.sampler,
                });
            }
        }
    }
}

#[cfg(feature = "svg")]
impl vello_svg::RenderSink for Scene {
    fn push_layer(
        &mut self,
        blend: impl Into<BlendMode>,
        alpha: f32,
        transform: Affine,
        shape: &impl Shape,
    ) {
        self.push_layer(Fill::NonZero, blend, alpha, transform, shape);
    }
    fn pop_layer(&mut self) {
        self.pop_layer();
    }
    fn fill(
        &mut self,
        fill: Fill,
        transform: Affine,
        brush: &Brush,
        brush_transform: Affine,
        shape: &impl Shape,
    ) {
        self.fill(fill, transform, brush, Some(brush_transform), shape);
    }
    fn stroke(
        &mut self,
        stroke: &Stroke,
        transform: Affine,
        brush: &Brush,
        brush_transform: Affine,
        shape: &impl Shape,
    ) {
        self.stroke(stroke, transform, brush, Some(brush_transform), shape);
    }
}

#[cfg(feature = "lottie")]
impl velato::RenderSink for Scene {
    fn push_layer(
        &mut self,
        blend: impl Into<BlendMode>,
        alpha: f32,
        transform: Affine,
        shape: &impl Shape,
    ) {
        self.push_layer(Fill::NonZero, blend, alpha, transform, shape);
    }
    fn pop_layer(&mut self) {
        self.pop_layer();
    }
    fn push_clip_layer(&mut self, transform: Affine, shape: &impl Shape) {
        self.push_clip_layer(Fill::NonZero, transform, shape);
    }
    fn draw(
        &mut self,
        stroke: Option<&Stroke>,
        transform: Affine,
        brush: &Brush,
        shape: &impl Shape,
    ) {
        if let Some(stroke) = stroke {
            self.stroke(stroke, transform, brush, None, shape);
        } else {
            self.fill(Fill::NonZero, transform, brush, None, shape);
        }
    }
    fn draw_image(&mut self, _image: &velato::model::ImageAsset, _transform: Affine, _alpha: f64) {
        bevy::log::warn_once!("Lottie image asset requires a decoded image");
    }
}
