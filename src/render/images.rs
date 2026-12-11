//! Use Bevy image assets as brushes in Vello scenes.
use bevy::{
    asset::{RenderAssetUsages, load_internal_asset, uuid_handle},
    camera::{CameraOutputMode, CompositingSpace, NormalizedRenderTarget, RenderTarget},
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
        renderer::{CurrentView, RenderContext, RenderDevice, RenderQueue},
        texture::{GpuImage, OutputColorAttachment},
        view::{
            ResolvedCompositingSpace, ViewTarget, ViewTargetAttachments, prepare_view_attachments,
            prepare_view_targets,
        },
    },
};
use vello_gpu::peniko::{ImageAlphaType, ImageData, ImageFormat};

#[derive(Resource, Default)]
pub(crate) struct ImageBindings {
    pub(crate) textures: vello_gpu::TextureBindings,
    uploaded: HashMap<vello_gpu::TextureId, vello_gpu::peniko::WeakBlob<u8>>,
}

/// Registry of Bevy image assets used by Vello scenes.
#[derive(Default, Clone, Resource, ExtractResource)]
#[extract_app(bevy::render::RenderApp)]
pub struct VelloImages {
    entries: HashMap<AssetId<Image>, RegisteredImage>,
}

#[derive(Clone)]
struct RegisteredImage {
    brush: ImageData,
    direct_camera_output: bool,
}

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
    /// At least one image dimension exceeds the registration limit of 8192 pixels.
    #[error("image dimensions {width}×{height} exceed the 8192-pixel registration limit")]
    TooLarge {
        /// The source image width in pixels.
        width: u32,
        /// The source image height in pixels.
        height: u32,
    },
}

impl VelloImages {
    /// Allocate an image and return its Bevy render target and Vello image brush.
    /// Use one producer camera and order it before the Vello view that draws the brush. Set its
    /// `Camera::output_mode` to [`CameraOutputMode::Skip`] to replace Bevy's final
    /// blit with a single pass that writes premultiplied sRGB directly to the target.
    /// Vello GPU samples that texture through an unorm view. Standard camera writes keep using
    /// the normal conversion path, including their output blending and viewport.
    pub fn create_render_target(
        &mut self,
        images: &mut Assets<Image>,
        width: u32,
        height: u32,
    ) -> Result<(RenderTarget, ImageData), VelloImageError> {
        if width == 0 || height == 0 {
            return Err(VelloImageError::UnsupportedImage);
        }
        if width.max(height) > 8192 {
            return Err(VelloImageError::TooLarge { width, height });
        }
        let mut image =
            Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
        image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        image.texture_descriptor.view_formats =
            &[TextureFormat::Rgba8Unorm, TextureFormat::Rgba8UnormSrgb];
        let handle = images.add(image);
        let brush = self.register_image(&handle, images, true)?;
        Ok((RenderTarget::Image(handle.into()), brush))
    }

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
        self.register_image(handle, images, false)
    }

    fn register_image(
        &mut self,
        handle: &Handle<Image>,
        images: &Assets<Image>,
        direct_camera_output: bool,
    ) -> Result<ImageData, VelloImageError> {
        let image = images.get(handle).ok_or(VelloImageError::NotLoaded)?;
        let desc = &image.texture_descriptor;
        if !supported(desc) || !image.asset_usage.contains(RenderAssetUsages::RENDER_WORLD) {
            return Err(VelloImageError::UnsupportedImage);
        }
        let (width, height) = (image.width(), image.height());
        // Keep the documented portable size limit for registered Bevy textures.
        if width.max(height) > 8192 {
            return Err(VelloImageError::TooLarge { width, height });
        }
        let existing = self.entries.get(&handle.id());
        if let Some(entry) = existing
            && (entry.brush.width, entry.brush.height) == (width, height)
        {
            return Ok(entry.brush.clone());
        }
        // The blob supplies a stable brush ID. A missing binding draws transparent
        // until Bevy prepares the texture, without allocating a CPU copy.
        let brush = ImageData {
            data: Vec::new().into(),
            format: ImageFormat::Rgba8,
            alpha_type: ImageAlphaType::Alpha,
            width,
            height,
        };
        self.entries.insert(
            handle.id(),
            RegisteredImage {
                brush: brush.clone(),
                direct_camera_output: direct_camera_output
                    || existing.is_some_and(|entry| entry.direct_camera_output),
            },
        );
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
                .add_systems(
                    Render,
                    prepare_render_targets
                        .in_set(RenderSystems::PrepareViews)
                        .after(prepare_view_attachments)
                        .after(bevy::render::render_asset::prepare_assets::<GpuImage>)
                        .before(prepare_view_targets),
                )
                .init_resource::<ImageBindings>()
                .add_systems(Core2d, update_camera_image.after(upscaling))
                .add_systems(Core3d, update_camera_image.after(upscaling))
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
            && images.entries.contains_key(id)
        {
            images.entries.remove(id);
        }
    }
}

fn prepare_render_targets(
    sources: Res<VelloImages>,
    cameras: Query<&ExtractedCamera>,
    images: Res<RenderAssets<GpuImage>>,
    mut cache: ResMut<ImageCache>,
    mut attachments: ResMut<ViewTargetAttachments>,
    mut has_direct_outputs: Local<bool>,
) {
    cache.skips_bevy_blit.clear();
    if sources.is_changed() {
        *has_direct_outputs = sources
            .entries
            .values()
            .any(|entry| entry.direct_camera_output);
    }
    if !*has_direct_outputs {
        return;
    }
    for camera in &cameras {
        let Some(target @ NormalizedRenderTarget::Image(image)) = &camera.target else {
            continue;
        };
        let id = image.handle.id();
        if !sources
            .entries
            .get(&id)
            .is_some_and(|entry| entry.direct_camera_output)
        {
            continue;
        }
        let skip = matches!(camera.output_mode, CameraOutputMode::Skip);
        *cache.skips_bevy_blit.entry(id).or_insert(true) &= skip;
        // Bevy omits the output attachment for Skip, but a camera with a clear
        // color still needs one to get a ViewTarget. Respect screenshot redirection.
        if skip && let Some(gpu_image) = images.get(id) {
            attachments.entry(target.clone()).or_insert_with(|| {
                OutputColorAttachment::new(gpu_image.texture_view.clone(), gpu_image.view_format())
            });
        }
    }
}

#[derive(Default, Resource)]
struct ImageCache {
    images: HashMap<AssetId<Image>, CachedImage>,
    // One entry per active registered render target. True when all its cameras skip the blit.
    skips_bevy_blit: HashMap<AssetId<Image>, bool>,
}

struct CachedImage {
    brush: ImageData,
    source: TextureId,
    source_view: TextureViewId,
    // Absent when the image asset itself is the texture sampled by Vello.
    source_binding: Option<BindGroup>,
    output: TextureView,
    camera_binding: Option<(TextureViewId, BindGroup)>,
}

fn draw_conversion(
    encoder: &mut CommandEncoder,
    output: &TextureView,
    pipeline: &RenderPipeline,
    binding: &BindGroup,
    viewport: Option<&bevy::camera::Viewport>,
) {
    let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
        label: Some("convert Bevy image for Vello"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: output,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: StoreOp::Store,
            },
        })],
        ..default()
    });
    if let Some(viewport) = viewport {
        let pos = viewport.physical_position;
        let size = viewport.physical_size;
        pass.set_scissor_rect(pos.x, pos.y, size.x, size.y);
    }
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, binding, &[]);
    pass.draw(0..3, 0..1);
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
    mut bindings: ResMut<ImageBindings>,
    cache: ResMut<ImageCache>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    blit: Res<BlitPipeline>,
    mut pipelines: ResMut<PipelineCache>,
    mut static_pipeline: Local<Option<CachedRenderPipelineId>>,
) {
    let bindings = bindings.as_mut();
    bindings.uploaded.retain(|id, blob| {
        if blob.upgrade().is_some() {
            true
        } else {
            bindings.textures.remove(*id);
            false
        }
    });
    if sources.entries.is_empty() && cache.images.is_empty() {
        return;
    }
    let cache = cache.into_inner();
    // An inactive camera keeps the last published pixels and their alpha convention.
    let use_image_directly = |id: &AssetId<Image>, image: &GpuImage, previously_direct: bool| {
        cache
            .skips_bevy_blit
            .get(id)
            .copied()
            .unwrap_or(previously_direct)
            && image.view_format() == TextureFormat::Rgba8UnormSrgb
            && image
                .texture_descriptor
                .usage
                .contains(TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT)
            && image
                .texture_descriptor
                .view_formats
                .contains(&TextureFormat::Rgba8Unorm)
    };

    cache.images.retain(|id, entry| {
        let was_direct = entry.source_binding.is_none();
        if !cache.skips_bevy_blit.contains_key(id) {
            entry.camera_binding = None;
        }
        let keep = sources
            .entries
            .get(id)
            .is_some_and(|registered| registered.brush.data.id() == entry.brush.data.id())
            && images.get(*id).is_some_and(|img| {
                img.texture.id() == entry.source
                    && img.texture_view.id() == entry.source_view
                    && use_image_directly(id, img, was_direct) == was_direct
            });
        if !keep {
            bindings
                .textures
                .remove(vello_gpu::TextureId(entry.brush.data.id()));
        }
        keep
    });
    let mut encoder = None;
    for (id, registered) in &sources.entries {
        let brush = &registered.brush;
        let Some(image) = images.get(*id) else {
            continue;
        };
        if !supported(&image.texture_descriptor)
            || image.size_2d() != UVec2::new(brush.width, brush.height)
        {
            continue;
        }
        let direct = if let Some(entry) = cache.images.get(id) {
            if !changes.modified.contains(id) {
                continue;
            }
            entry.source_binding.is_none()
        } else {
            use_image_directly(id, image, false)
        };
        let pipeline = if direct {
            None
        } else {
            let id = *static_pipeline.get_or_insert_with(|| {
                let mut descriptor = blit.specialize(conversion_key());
                let fragment = descriptor.fragment.as_mut().unwrap();
                fragment.shader = CAMERA_SHADER;
                fragment.entry_point = Some("static_image".into());
                pipelines.queue_render_pipeline(descriptor)
            });
            pipelines.block_on_render_pipeline(id);
            let Some(pipeline) = pipelines.get_render_pipeline(id) else {
                continue;
            };
            Some(pipeline)
        };
        let entry = cache.images.entry(*id).or_insert_with(|| {
            let (output, source_binding) = if direct {
                (image.texture_view.clone(), None)
            } else {
                let texture = device.create_texture(&TextureDescriptor {
                    label: Some("Vello raster image"),
                    size: image.texture_descriptor.size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format: TextureFormat::Rgba8Unorm,
                    usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT,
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
                (output, Some(binding))
            };
            let sampled = output.texture().create_view(&wgpu::TextureViewDescriptor {
                format: Some(TextureFormat::Rgba8Unorm),
                ..default()
            });
            bindings
                .textures
                .insert(vello_gpu::TextureId(brush.data.id()), sampled);
            CachedImage {
                brush: brush.clone(),
                source: image.texture.id(),
                source_view: image.texture_view.id(),
                source_binding,
                output,
                camera_binding: None,
            }
        });
        if let (Some(pipeline), Some(binding)) = (pipeline, &entry.source_binding) {
            draw_conversion(
                encoder.get_or_insert_with(|| device.create_command_encoder(&default())),
                &entry.output,
                pipeline,
                binding,
                None,
            );
        }
    }
    if let Some(encoder) = encoder {
        queue.submit([encoder.finish()]);
    }
}

#[allow(clippy::too_many_arguments)]
fn update_camera_image(
    current: Res<CurrentView>,
    cameras: Query<(
        &ExtractedCamera,
        &ViewTarget,
        Option<&ResolvedCompositingSpace>,
    )>,
    blit: Res<BlitPipeline>,
    mut conversions: Local<HashMap<(CompositingSpace, bool), CachedRenderPipelineId>>,
    mut cache: ResMut<ImageCache>,
    mut pipelines: ResMut<PipelineCache>,
    mut ctx: RenderContext,
) {
    let Ok((camera, view_target, space)) = cameras.get(current.0) else {
        return;
    };
    let Some(NormalizedRenderTarget::Image(target)) = &camera.target else {
        return;
    };
    let Some(image) = cache.images.get_mut(&target.handle.id()) else {
        return;
    };
    let direct = image.source_binding.is_none();
    if matches!(camera.output_mode, CameraOutputMode::Skip) != direct {
        return;
    }
    // Screenshot capture temporarily replaces the output attachment.
    let Some(output) = view_target.out_texture() else {
        return;
    };
    let space = ResolvedCompositingSpace::space(space).unwrap_or(CompositingSpace::Linear);
    let pipeline = *conversions.entry((space, direct)).or_insert_with(|| {
        let mut descriptor = blit.specialize(conversion_key());
        let fragment = descriptor.fragment.as_mut().unwrap();
        fragment.shader = CAMERA_SHADER;
        fragment.entry_point = Some("fragment".into());
        if direct {
            fragment.shader_defs.push("CAMERA_MAIN_TEXTURE".into());
        }
        match space {
            CompositingSpace::Srgb => fragment.shader_defs.push("CAMERA_SRGB".into()),
            CompositingSpace::Oklab => fragment.shader_defs.push("CAMERA_OKLAB".into()),
            CompositingSpace::Linear => {}
        }
        pipelines.queue_render_pipeline(descriptor)
    });
    // A producer can be active for just this frame. Finish compiling its first
    // conversion before Bevy releases the current view.
    pipelines.block_on_render_pipeline(pipeline);
    let Some(pipeline) = pipelines.get_render_pipeline(pipeline) else {
        return;
    };
    let input = if direct {
        view_target.main_texture_view()
    } else {
        output
    };
    let redirected_binding;
    let binding = if let Some(binding) = &image.source_binding
        && image.source_view == input.id()
    {
        binding
    } else if !direct {
        // Screenshot redirection lasts one frame.
        redirected_binding = blit.create_bind_group(ctx.render_device(), input, &pipelines);
        &redirected_binding
    } else {
        let cached = &mut image.camera_binding;
        if cached.as_ref().is_none_or(|(id, _)| *id != input.id()) {
            *cached = Some((
                input.id(),
                blit.create_bind_group(ctx.render_device(), input, &pipelines),
            ));
        }
        &cached.as_ref().unwrap().1
    };
    let viewport = camera.viewport.as_ref().filter(|_| direct);
    draw_conversion(
        ctx.command_encoder(),
        &image.output,
        pipeline,
        binding,
        viewport,
    );
    // Bevy captures a target through a temporary attachment and copies it back later.
    // Keep both the current-frame texture and the screenshot up to date.
    if direct && image.source_view != output.id() {
        draw_conversion(ctx.command_encoder(), output, pipeline, binding, viewport);
    }
}

impl ImageBindings {
    pub(crate) fn bind_pixels(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        image: &ImageData,
    ) -> bool {
        use wgpu::util::DeviceExt;
        let Some(len) = image.format.size_in_bytes(image.width, image.height) else {
            return false;
        };
        if image.width == 0
            || image.height == 0
            || image.data.len() != len
            || image.width.max(image.height) > device.limits().max_texture_dimension_2d
        {
            return false;
        }
        let mut bytes = image.data.as_ref().to_vec();
        if image.alpha_type == ImageAlphaType::Alpha {
            for pixel in bytes.as_chunks_mut::<4>().0 {
                let alpha = u16::from(pixel[3]);
                for channel in &mut pixel[..3] {
                    *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
                }
            }
        }
        let format = match image.format {
            ImageFormat::Rgba8 => TextureFormat::Rgba8Unorm,
            ImageFormat::Bgra8 => TextureFormat::Bgra8Unorm,
            _ => return false,
        };
        let texture = device.create_texture_with_data(
            queue,
            &wgpu::TextureDescriptor {
                label: Some("Vello image brush"),
                size: Extent3d {
                    width: image.width,
                    height: image.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format,
                usage: TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::default(),
            &bytes,
        );
        self.uploaded.insert(
            vello_gpu::TextureId(image.data.id()),
            image.data.downgrade(),
        );
        self.textures.insert(
            vello_gpu::TextureId(image.data.id()),
            texture.create_view(&Default::default()),
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_render_target_rejects_invalid_dimensions_before_allocating() {
        let mut images = Assets::default();
        let mut registry = VelloImages::default();
        assert!(matches!(
            registry.create_render_target(&mut images, 0, 4),
            Err(VelloImageError::UnsupportedImage)
        ));
        assert!(matches!(
            registry.create_render_target(&mut images, 4, 8193),
            Err(VelloImageError::TooLarge { .. })
        ));
        assert!(images.is_empty());
    }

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
    fn direct_output_registration_survives_resize_and_ends_on_removal() {
        let mut assets = Assets::default();
        let mut registry = VelloImages::default();
        let (RenderTarget::Image(target), _) =
            registry.create_render_target(&mut assets, 4, 4).unwrap()
        else {
            panic!("expected an image target");
        };
        assets.get_mut(&target.handle).unwrap().resize(Extent3d {
            width: 2,
            height: 2,
            depth_or_array_layers: 1,
        });
        registry.register(&target.handle, &assets).unwrap();
        let id = target.handle.id();
        assert!(registry.entries[&id].direct_camera_output);

        let mut app = App::new();
        app.insert_resource(registry)
            .add_message::<AssetEvent<Image>>()
            .add_systems(Update, forget_removed);
        app.world_mut()
            .write_message(AssetEvent::<Image>::Removed { id });
        app.update();
        assert!(
            !app.world()
                .resource::<VelloImages>()
                .entries
                .contains_key(&id)
        );
    }

    #[test]
    fn reject_images_above_the_registration_limit() {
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
