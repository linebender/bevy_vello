//! Use Bevy image assets as brushes in Vello scenes.
use bevy::{
    asset::RenderAssetUsages,
    core_pipeline::blit::{BlitPipeline, BlitPipelineKey},
    platform::collections::HashMap,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_asset::{ExtractedAssets, RenderAssets},
        render_resource::*,
        renderer::{RenderDevice, RenderQueue},
        texture::GpuImage,
    },
};
use vello::peniko::{ImageAlphaType, ImageData, ImageFormat};

use super::VelloRenderer;

/// Registry of Bevy image assets used by Vello scenes.
#[derive(Default, Clone, Resource, ExtractResource)]
pub struct VelloImages(HashMap<AssetId<Image>, ImageData>);

#[derive(Debug, thiserror::Error)]
pub enum VelloImageError {
    #[error("the Bevy image has not loaded")]
    NotLoaded,
    #[error(
        "expected a sampleable, single-layer, single-sample 2D RGBA8 or BGRA8 image in the render world"
    )]
    UnsupportedImage,
    #[error("image dimensions {width}×{height} exceed Vello’s 8192-pixel atlas limit")]
    TooLarge { width: u32, height: u32 },
}

impl VelloImages {
    /// Return a brush for `Scene::draw_image`. Keep the source handle alive while drawing.
    /// Colors may be linear or sRGB and alpha must be straight. The brush follows pixel
    /// updates. Register again and rebuild the scene if the image dimensions change.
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

pub(super) struct VelloImagesPlugin;
impl Plugin for VelloImagesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VelloImages>()
            .add_plugins(ExtractResourcePlugin::<VelloImages>::default())
            .add_systems(PostUpdate, forget_removed);
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.init_resource::<ImageCache>().add_systems(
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
    binding: BindGroup,
    output: TextureView,
}

impl CachedImage {
    fn convert(&self, encoder: &mut CommandEncoder, pipeline: &RenderPipeline) {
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
        pass.set_bind_group(0, &self.binding, &[]);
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
            && images
                .get(*id)
                .is_some_and(|img| img.texture.id() == entry.source);
        if !keep {
            vello.override_image(&entry.brush, None);
        }
        keep
    });
    let id = specialized.specialize(&pipelines, &blit, conversion_key());
    let Some(pipeline) = pipelines.get_render_pipeline(id) else {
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
                binding,
                output,
            }
        });
        entry.convert(
            encoder.get_or_insert_with(|| device.create_command_encoder(&default())),
            pipeline,
        );
        vello.mark_override_image_dirty(brush);
    }
    if let Some(encoder) = encoder {
        queue.submit([encoder.finish()]);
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
