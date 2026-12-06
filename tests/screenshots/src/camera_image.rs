//! Mirror both scenes every frame. The white rectangle stays on the left
//! when the display camera samples the current frame, and moves right if it lags.
use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    prelude::*,
    render::render_resource::TextureFormat,
};
use bevy_vello::prelude::*;

pub(super) fn setup(world: &mut World) {
    let target = world
        .resource_mut::<Assets<Image>>()
        .add(Image::new_target_texture(
            128,
            64,
            TextureFormat::Bgra8UnormSrgb,
            None,
        ));
    let live = world.resource_scope(|world, mut images: Mut<VelloImages>| {
        images
            .register(&target, world.resource::<Assets<Image>>())
            .unwrap()
    });

    world.spawn((
        VelloView,
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        RenderTarget::Image(target.into()),
        RenderLayers::layer(1),
    ));
    let mut source = VelloScene2d::new();
    source.fill(
        peniko::Fill::NonZero,
        kurbo::Affine::IDENTITY,
        peniko::Color::WHITE,
        None,
        &kurbo::Rect::new(-64., -32., 0., 32.),
    );
    world.spawn((source, RenderLayers::layer(1)));

    let mut display = VelloScene2d::new();
    display.draw_image(&live, kurbo::Affine::translate((-64., -32.)));
    world.spawn(display);
}

pub(super) fn flip_panels(mut panels: Query<&mut Transform, With<VelloScene2d>>) {
    for mut panel in &mut panels {
        panel.scale.x *= -1.;
    }
}
