//! The two rows exercise ordinary and dedicated camera targets. Both mirror their
//! source and display every frame, so a one-frame delay flips the colored panels.
use bevy::{
    camera::{CameraOutputMode, CompositingSpace, RenderTarget, visibility::RenderLayers},
    prelude::*,
    render::render_resource::TextureFormat,
};
use bevy_vello::prelude::*;

pub(super) fn setup(world: &mut World) {
    let mut display = VelloScene2d::new();
    for (direct, y, order) in [(false, -64., -2), (true, 0., -1)] {
        let (target, brush) = world.resource_scope(|world, mut registry: Mut<VelloImages>| {
            let mut images = world.resource_mut::<Assets<Image>>();
            if direct {
                registry.create_render_target(&mut images, 128, 64).unwrap()
            } else {
                let handle = images.add(Image::new_target_texture(
                    128,
                    64,
                    TextureFormat::Bgra8UnormSrgb,
                    None,
                ));
                let brush = registry.register(&handle, &images).unwrap();
                (RenderTarget::Image(handle.into()), brush)
            }
        });
        world.spawn((
            VelloView,
            Camera {
                order,
                clear_color: ClearColorConfig::Custom(Color::NONE),
                output_mode: if direct {
                    CameraOutputMode::Skip
                } else {
                    CameraOutputMode::default()
                },
                ..default()
            },
            target,
            RenderLayers::layer(1),
        ));
        display.draw_image(&brush, kurbo::Affine::translate((-64., y)));
    }

    // Use a distinct conversion pipeline for a camera that renders only once.
    // Its white strip must still be visible when a later frame is captured.
    let (target, brush) = world.resource_scope(|world, mut registry: Mut<VelloImages>| {
        registry
            .create_render_target(&mut world.resource_mut::<Assets<Image>>(), 64, 8)
            .unwrap()
    });
    world.spawn((
        Camera2d,
        Camera {
            order: -3,
            clear_color: ClearColorConfig::Custom(Color::WHITE),
            output_mode: CameraOutputMode::Skip,
            ..default()
        },
        CompositingSpace::Linear,
        OneFrameProducer,
        target,
        RenderLayers::layer(2),
    ));
    display.draw_image(&brush, kurbo::Affine::translate((-32., -80.)));

    let mut source = VelloScene2d::new();
    for (x, color) in [
        (-64., peniko::Color::from_rgba8(212, 88, 32, 128)),
        (-32., peniko::Color::from_rgb8(40, 160, 192)),
    ] {
        source.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::IDENTITY,
            color,
            None,
            &kurbo::Rect::new(x, -32., x + 32., 32.),
        );
    }
    world.spawn((source, RenderLayers::layer(1)));
    world.spawn(display);
}

pub(super) fn flip_panels(mut panels: Query<&mut Transform, With<VelloScene2d>>) {
    for mut panel in &mut panels {
        panel.scale.x *= -1.;
    }
}

#[derive(Component)]
pub(super) struct OneFrameProducer;

pub(super) fn render_once(
    mut producer: Single<&mut Camera, With<OneFrameProducer>>,
    mut ran: Local<bool>,
) {
    producer.is_active = !*ran;
    *ran = true;
}
