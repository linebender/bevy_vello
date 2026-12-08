//! Use Bevy image assets as brushes in Vello scenes.
use bevy::{
    asset::{RenderAssetUsages, load_internal_asset, uuid_handle},
    camera::{CameraOutputMode, CompositingSpace, NormalizedRenderTarget},
    core_pipeline::{
        blit::{BlitPipeline, BlitPipelineKey},
        schedule::{Core2d, Core3d},
        upscaling::upscaling,
    },
    platform::collections::HashMap,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        camera::ExtractedCamera,
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_asset::{ExtractedAssets, RenderAssets},
        render_resource::*,
        renderer::{CurrentView, FlushCommands, RenderContext, RenderDevice, RenderQueue},
        texture::GpuImage,
        view::{ResolvedCompositingSpace, ViewTarget},
    },
};
use vello::peniko::{ImageAlphaType, ImageData, ImageFormat};

use super::VelloRenderer;

/// Registry of Bevy image assets used by Vello scenes.
#[derive(Default, Clone, Resource, ExtractResource)]
#[extract_app(bevy::render::RenderApp)]
pub struct VelloImages(HashMap<AssetId<Image>, ImageData>);

/// Reasons why a Bevy image cannot be registered as a Vello brush.
#[derive(Debug, thiserror::Error)]
pub enum VelloImageError {
    /// The handle does not resolve to a loaded image in the supplied asset collection.
    #[error("the Bevy image has not loaded")]
    NotLoaded,
    /// The image must be available in the render world as a sampleable, single-layer,
    /// single-sample 2D RGBA8 or BGRA8 texture.
    #[error(
        "expected a sampleable, single-layer, single-sample 2D RGBA8 or BGRA8 image in the render world"
    )]
    UnsupportedImage,
    /// At least one image dimension exceeds the Vello atlas limit of 8192 pixels.
    #[error("image dimensions {width}×{height} exceed Vello’s 8192-pixel atlas limit")]
    TooLarge {
        /// The source image width in pixels.
        width: u32,
        /// The source image height in pixels.
        height: u32,
    },
}

impl VelloImages {
    /// Return a brush for `Scene::draw_image`. Keep the source handle alive while drawing.
    /// Static images may be linear or sRGB and must use straight alpha. The brush follows pixel
    /// updates. Register again and rebuild the scene if the image dimensions change.
    /// For animated inputs, use the image as a Bevy camera target and give that
    /// camera a lower order than every Vello camera drawing the brush. Camera output
    /// uses the associated alpha produced by Bevy’s normal compositing.
    pub fn register(
        &mut self,
        handle: &Handle<Image>,
        images: &Assets<Image>,
    ) -> Result<ImageData, VelloImageError> {
        let image = images.get(handle).ok_or(VelloImageError::NotLoaded)?;
        let desc = &image.texture_descriptor;
        if !supported(desc) || !image.asset_usage.contains(RenderAssetUsages::RENDER_WORLD) {
            return Err(VelloImageError::UnsupportedImage);
        }
        let (width, height) = (image.width(), image.height());
        // Vello 0.10's image atlas cannot grow beyond 8192 pixels per axis.
        if width.max(height) > 8192 {
            return Err(VelloImageError::TooLarge { width, height });
        }
        if let Some(brush) = self.0.get(&handle.id())
            && (brush.width, brush.height) == (width, height)
        {
            return Ok(brush.clone());
        }
        // A scene can be drawn before the GPU image is prepared, or after its
        // asset is removed. Vello then samples these transparent fallback pixels.
        let format = ImageFormat::Rgba8;
        let len = format
            .size_in_bytes(width, height)
            .ok_or(VelloImageError::UnsupportedImage)?;
        let brush = ImageData {
            data: vec![0; len].into(),
            format,
            alpha_type: ImageAlphaType::Alpha,
            width,
            height,
        };
        self.0.insert(handle.id(), brush.clone());
        Ok(brush)
    }
}

fn supported(desc: &TextureDescriptor<'_>) -> bool {
    matches!(
        desc.format,
        TextureFormat::Rgba8Unorm
            | TextureFormat::Bgra8Unorm
            | TextureFormat::Rgba8UnormSrgb
            | TextureFormat::Bgra8UnormSrgb
    ) && desc.dimension == TextureDimension::D2
        && desc.size.depth_or_array_layers == 1
        && desc.sample_count == 1
        && desc.size.width > 0
        && desc.size.height > 0
        && desc.usage.contains(TextureUsages::TEXTURE_BINDING)
}

const CAMERA_SHADER: Handle<Shader> = uuid_handle!("de402f05-ed1e-4a87-a428-5bcc6fd68cf3");

pub(super) struct VelloImagesPlugin;
impl Plugin for VelloImagesPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(
            app,
            CAMERA_SHADER,
            "../../shaders/vello_camera_image.wesl",
            Shader::from_wesl
        );
        app.init_resource::<VelloImages>()
            .add_plugins(ExtractResourcePlugin::<VelloImages>::default())
            .add_systems(PostUpdate, forget_removed);
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .init_resource::<ImageCache>()
                .init_resource::<PendingImageWrite>()
                .add_systems(Core2d, update_camera_image.after(upscaling))
                .add_systems(Core3d, update_camera_image.after(upscaling))
                .add_systems(
                    Core2d,
                    submit_image_writes.before(super::systems::render_frame),
                )
                .add_systems(
                    Render,
                    prepare_images.in_set(RenderSystems::PrepareBindGroups),
                );
        }
    }
}

fn forget_removed(mut events: MessageReader<AssetEvent<Image>>, mut images: ResMut<VelloImages>) {
    for event in events.read() {
        if let AssetEvent::Removed { id } = event
            && images.0.contains_key(id)
        {
            images.0.remove(id);
        }
    }
}

#[derive(Default, Resource)]
struct ImageCache(HashMap<AssetId<Image>, CachedImage>);

struct CachedImage {
    brush: ImageData,
    source: TextureId,
    source_view: TextureViewId,
    binding: BindGroup,
    output: TextureView,
}

impl CachedImage {
    fn convert(
        &self,
        encoder: &mut CommandEncoder,
        pipeline: &RenderPipeline,
        binding: &BindGroup,
    ) {
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("convert Bevy image for Vello"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &self.output,
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(vello::wgpu::Color::TRANSPARENT),
                    store: StoreOp::Store,
                },
            })],
            ..default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, binding, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn conversion_key() -> BlitPipelineKey {
    BlitPipelineKey {
        target_format: TextureFormat::Rgba8UnormSrgb,
        blend_state: None,
        samples: 1,
        source_space: None,
    }
}

#[allow(clippy::too_many_arguments)]
fn prepare_images(
    sources: Res<VelloImages>,
    images: Res<RenderAssets<GpuImage>>,
    changes: Res<ExtractedAssets<GpuImage>>,
    renderer: Res<VelloRenderer>,
    mut cache: ResMut<ImageCache>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    blit: Res<BlitPipeline>,
    pipelines: Res<PipelineCache>,
    mut specialized: ResMut<SpecializedRenderPipelines<BlitPipeline>>,
) {
    if sources.0.is_empty() && cache.0.is_empty() {
        return;
    }
    let mut vello = renderer.lock().unwrap();
    cache.0.retain(|id, entry| {
        let keep = !renderer.is_changed()
            && sources
                .0
                .get(id)
                .is_some_and(|brush| brush.data.id() == entry.brush.data.id())
            && images.get(*id).is_some_and(|img| {
                img.texture.id() == entry.source && img.texture_view.id() == entry.source_view
            });
        if !keep {
            vello.override_image(&entry.brush, None);
        }
        keep
    });
    let pipeline_id = specialized.specialize(&pipelines, &blit, conversion_key());
    let Some(pipeline) = pipelines.get_render_pipeline(pipeline_id) else {
        return;
    };
    let mut encoder = None;
    for (id, brush) in &sources.0 {
        let Some(image) = images.get(*id) else {
            continue;
        };
        if !supported(&image.texture_descriptor)
            || image.size_2d() != UVec2::new(brush.width, brush.height)
        {
            continue;
        }
        if cache.0.contains_key(id) && !changes.modified.contains(id) {
            continue;
        }
        let entry = cache.0.entry(*id).or_insert_with(|| {
            let texture = device.create_texture(&TextureDescriptor {
                label: Some("Vello raster image"),
                size: image.texture_descriptor.size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba8Unorm,
                usage: TextureUsages::COPY_SRC | TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[TextureFormat::Rgba8UnormSrgb],
            });
            let output = texture.create_view(&TextureViewDescriptor {
                format: Some(TextureFormat::Rgba8UnormSrgb),
                ..default()
            });
            let input = image.texture.create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2),
                format: Some(image.view_format()),
                mip_level_count: Some(1),
                ..default()
            });
            let binding = blit.create_bind_group(&device, &input, &pipelines);
            vello.override_image(
                brush,
                Some(vello::wgpu::TexelCopyTextureInfoBase {
                    texture: (*texture).clone(),
                    mip_level: 0,
                    origin: Origin3d::ZERO,
                    aspect: TextureAspect::All,
                }),
            );
            CachedImage {
                brush: brush.clone(),
                source: image.texture.id(),
                source_view: image.texture_view.id(),
                binding,
                output,
            }
        });
        entry.convert(
            encoder.get_or_insert_with(|| device.create_command_encoder(&default())),
            pipeline,
            &entry.binding,
        );
        vello.mark_override_image_dirty(brush);
    }
    if let Some(encoder) = encoder {
        queue.submit([encoder.finish()]);
    }
}

// Bevy batches camera command buffers, while Vello submits its own GPU work
// immediately. Submit the producer's recorded work before a later Vello view
// samples its image. No CPU readback or GPU wait is necessary.
#[derive(Default, Resource)]
struct PendingImageWrite(bool);

#[allow(clippy::too_many_arguments)]
fn update_camera_image(
    current: Res<CurrentView>,
    cameras: Query<(
        &ExtractedCamera,
        &ViewTarget,
        Option<&ResolvedCompositingSpace>,
    )>,
    blit: Res<BlitPipeline>,
    mut conversions: Local<HashMap<CompositingSpace, CachedRenderPipelineId>>,
    cache: Res<ImageCache>,
    pipelines: Res<PipelineCache>,
    renderer: Res<VelloRenderer>,
    mut pending: ResMut<PendingImageWrite>,
    mut ctx: RenderContext,
) {
    let Ok((camera, view_target, space)) = cameras.get(current.0) else {
        return;
    };
    let Some(NormalizedRenderTarget::Image(target)) = &camera.target else {
        return;
    };
    if matches!(camera.output_mode, CameraOutputMode::Skip) {
        return;
    }
    let Some(image) = cache.0.get(&target.handle.id()) else {
        return;
    };
    // Screenshot capture temporarily replaces the output attachment.
    let Some(output) = view_target.out_texture() else {
        return;
    };
    let space = ResolvedCompositingSpace::space(space).unwrap_or(CompositingSpace::Linear);
    let pipeline = *conversions.entry(space).or_insert_with(|| {
        let mut descriptor = blit.specialize(conversion_key());
        let fragment = descriptor.fragment.as_mut().unwrap();
        fragment.shader = CAMERA_SHADER;
        fragment.entry_point = Some("fragment".into());
        match space {
            CompositingSpace::Srgb => fragment.shader_defs.push("CAMERA_SRGB".into()),
            CompositingSpace::Oklab => fragment.shader_defs.push("CAMERA_OKLAB".into()),
            CompositingSpace::Linear => {}
        }
        pipelines.queue_render_pipeline(descriptor)
    });
    let Some(pipeline) = pipelines.get_render_pipeline(pipeline) else {
        return;
    };
    let redirected;
    let binding = if image.source_view == output.id() {
        &image.binding
    } else {
        redirected = blit.create_bind_group(ctx.render_device(), output, &pipelines);
        &redirected
    };
    image.convert(ctx.command_encoder(), pipeline, binding);
    renderer
        .lock()
        .unwrap()
        .mark_override_image_dirty(&image.brush);
    pending.0 = true;
}

fn submit_image_writes(
    current: Res<CurrentView>,
    views: Query<(), With<super::VelloView>>,
    mut pending: ResMut<PendingImageWrite>,
    mut commands: FlushCommands,
) {
    if pending.0 && views.contains(current.0) {
        commands.flush();
        pending.0 = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_reuses_a_brush_until_its_dimensions_change() {
        let mut assets = Assets::default();
        let handle = assets.add(Image::new_target_texture(
            4,
            2,
            TextureFormat::Bgra8UnormSrgb,
            None,
        ));
        let mut images = VelloImages::default();
        let first = images.register(&handle, &assets).unwrap();
        assert_eq!(
            first.data.id(),
            images.register(&handle, &assets).unwrap().data.id()
        );
        assets.get_mut(&handle).unwrap().resize(Extent3d {
            width: 2,
            height: 2,
            depth_or_array_layers: 1,
        });
        let resized = images.register(&handle, &assets).unwrap();
        assert_eq!((resized.width, resized.height), (2, 2));
        assert_ne!(first.data.id(), resized.data.id());
    }

    #[test]
    fn reject_images_wider_or_taller_than_the_atlas() {
        let mut assets = Assets::default();
        for (width, height) in [(8193, 1), (1, 8193)] {
            let handle = assets.add(Image::new_target_texture(
                width,
                height,
                TextureFormat::Rgba8Unorm,
                None,
            ));
            assert!(matches!(
                VelloImages::default().register(&handle, &assets),
                Err(VelloImageError::TooLarge { .. })
            ));
        }
    }

    #[test]
    fn hdr_images_require_explicit_tone_mapping() {
        let mut assets = Assets::default();
        let handle = assets.add(Image::new_target_texture(
            1,
            1,
            TextureFormat::Rgba16Float,
            None,
        ));
        assert!(matches!(
            VelloImages::default().register(&handle, &assets),
            Err(VelloImageError::UnsupportedImage)
        ));
    }
}
