//! Draw a live view of a rotating Vello shape using a camera target as an image brush.
use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    camera_controller::pan_camera::{PanCamera, PanCameraPlugin},
    prelude::*,
    render::render_resource::TextureFormat,
};
use bevy_vello::{VelloPlugin, prelude::*};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            PanCameraPlugin,
            VelloPlugin {
                canvas_render_layers: RenderLayers::layer(0).with(1),
                ..default()
            },
        ))
        .add_systems(Startup, setup)
        .add_systems(Update, rotate)
        .run();
}

#[derive(Component)]
struct Spinner;

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut registry: ResMut<VelloImages>,
) {
    let target = images.add(Image::new_target_texture(
        192,
        128,
        TextureFormat::Bgra8UnormSrgb,
        None,
    ));
    let live = registry.register(&target, &images).unwrap();
    commands.spawn((
        VelloView,
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::srgb(0.08, 0.12, 0.2)),
            ..default()
        },
        RenderTarget::Image(target.into()),
        RenderLayers::layer(1),
    ));
    let mut spinner = VelloScene2d::new();
    spinner.fill(
        peniko::Fill::NonZero,
        kurbo::Affine::IDENTITY,
        peniko::Color::from_rgb8(255, 150, 40),
        None,
        &kurbo::RoundedRect::new(-55., -15., 55., 15., 8.),
    );
    commands.spawn((spinner, Spinner, RenderLayers::layer(1)));

    commands.spawn((VelloView, PanCamera::default()));
    let mut scene = VelloScene2d::new();
    scene.draw_image(&live, kurbo::Affine::translate((-96., -64.)));
    commands.spawn(scene);
}

fn rotate(time: Res<Time>, mut spinner: Single<&mut Transform, With<Spinner>>) {
    spinner.rotation = Quat::from_rotation_z(time.elapsed_secs());
}
