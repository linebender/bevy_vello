//! Flip the producer and consumer together every frame. Their transforms cancel
//! only if the consumer samples the current frame of the producer.
use bevy::{
    asset::RenderAssetUsages,
    camera::{
        CompositingSpace, Hdr, RenderTarget,
        visibility::{NoCpuCulling, RenderLayers},
    },
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use bevy_vello::prelude::*;

#[derive(Component)]
pub(super) struct Panel;

pub(super) fn setup(world: &mut World) {
    let mut images = world.resource_mut::<Assets<Image>>();
    let static_image = images.add(Image::new(
        Extent3d {
            width: 2,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        vec![32, 112, 240, 255, 200, 160, 32, 192],
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    let target = images.add(Image::new_target_texture(
        64,
        32,
        TextureFormat::Bgra8UnormSrgb,
        None,
    ));
    let (pixels, live) = world.resource_scope(|world, mut registry: Mut<VelloImages>| {
        let images = world.resource::<Assets<Image>>();
        (
            registry.register(&static_image, images).unwrap(),
            registry.register(&target, images).unwrap(),
        )
    });
    // Keep the static asset alive for the lifetime of this fixture.
    world.insert_resource(StaticImage {
        _handle: static_image,
        producer: target.clone(),
        brush: pixels,
    });
    world.spawn((
        VelloView,
        Hdr,
        CompositingSpace::Oklab,
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        RenderTarget::Image(target.into()),
        RenderLayers::layer(1),
    ));
    let mut producer = VelloScene2d::new();
    // A solid-only pass exercises Vello 0.10's image-atlas reset between cameras.
    producer.fill(
        peniko::Fill::NonZero,
        kurbo::Affine::IDENTITY,
        peniko::Color::from_rgba8(255, 255, 255, 128),
        None,
        &kurbo::Rect::new(-32., -16., 0., 16.),
    );
    producer.fill(
        peniko::Fill::NonZero,
        kurbo::Affine::IDENTITY,
        peniko::Color::from_rgb8(27, 141, 176),
        None,
        &kurbo::Rect::new(0., -16., 32., 16.),
    );
    world.spawn((producer, Panel, NoCpuCulling, RenderLayers::layer(1)));
    let mut consumer = VelloScene2d::new();
    consumer.draw_image(
        &live,
        kurbo::Affine::scale(2.).then_translate((-64., -32.).into()),
    );
    world.spawn((consumer, Panel));
}

#[derive(Resource)]
pub(super) struct StaticImage {
    _handle: Handle<Image>,
    pub(super) producer: Handle<Image>,
    brush: peniko::ImageData,
}

pub(super) fn flip_panels(
    mut mirrored: Local<bool>,
    mut panels: Query<(&mut Transform, Has<RenderLayers>), With<Panel>>,
    mut display_camera: Query<&mut Projection, (With<VelloView>, Without<RenderLayers>)>,
) {
    *mirrored = !*mirrored;
    let zoom = if *mirrored { 2.0 } else { 1.0 };
    for mut projection in &mut display_camera {
        if let Projection::Orthographic(camera) = &mut *projection {
            camera.scale = zoom;
        }
    }
    for (mut panel, offscreen) in &mut panels {
        // Compensate for the display camera's zoom on its world panel only.
        // The UI marker stays put without any compensation.
        let scale = if offscreen { 1.0 } else { zoom };
        panel.scale = Vec3::new(if *mirrored { -scale } else { scale }, scale, 1.0);
    }
}

pub(super) fn spawn_hud(commands: &mut Commands, camera: Entity, source: &StaticImage) {
    // Sample the same static image across frames, separate from the live brush.
    let brush =
        peniko::ImageBrush::from(source.brush.clone()).with_quality(peniko::ImageQuality::Low);
    let mut hud = UiVelloScene::new();
    hud.draw_image(
        &brush,
        kurbo::Affine::scale(16.).then_translate((0., 12.).into()),
    );
    // A native brush must also survive the preceding solid-only pass.
    let marker = peniko::ImageData {
        data: vec![255; 4].into(),
        width: 1,
        height: 1,
        format: peniko::ImageFormat::Rgba8,
        alpha_type: peniko::ImageAlphaType::Alpha,
    };
    hud.draw_image(&marker, kurbo::Affine::scale_non_uniform(20., 4.));
    commands.spawn((
        hud,
        UiTargetCamera(camera),
        Node {
            position_type: PositionType::Absolute,
            left: px(12),
            top: px(12),
            width: px(32),
            height: px(28),
            ..default()
        },
    ));
}
