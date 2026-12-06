use bevy::{
    camera_controller::pan_camera::{PanCamera, PanCameraPlugin},
    prelude::*,
    window::PrimaryWindow,
};
use bevy_vello::{VelloPlugin, prelude::*};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(PanCameraPlugin)
        .add_plugins(VelloPlugin::default())
        .add_systems(Startup, setup_camera)
        .add_systems(Startup, setup_vector_graphics)
        .add_systems(Update, animate_screenspace)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((Camera2d, PanCamera::default(), VelloView));
}

fn setup_vector_graphics(mut commands: Commands) {
    commands.spawn((VelloScene2d::new(), Transform::from_scale(Vec3::splat(1.0))));
}

fn animate_screenspace(
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera_query: Single<&Transform, With<Camera2d>>,
    scene_query: Single<(&mut Transform, &mut VelloScene2d), Without<Camera2d>>,
) {
    let window = *window;
    let camera_tf = *camera_query;
    let (mut transform, mut scene) = scene_query.into_inner();

    // Reset scene every frame
    scene.reset();

    // Keep the orbit centered and the same size on screen as the camera moves.
    let radius = window.width().min(window.height()) * 0.25;
    let angle = time.elapsed_secs() * 2.0;
    let offset = Vec2::from_angle(angle) * radius;
    let position = camera_tf.transform_point(offset.extend(0.0));
    transform.translation = position.truncate().extend(transform.translation.z);

    // Animate color green to blue
    let sin_time = time.elapsed_secs().sin().mul_add(0.5, 0.5);
    let c = Vec3::lerp(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 1.0, 1.0), sin_time);

    // Animate the corner radius
    scene.fill(
        peniko::Fill::NonZero,
        kurbo::Affine::default(),
        peniko::Color::new([c.x, c.y, c.z, 1.0]),
        None,
        &kurbo::RoundedRect::new(-50.0, -50.0, 50.0, 50.0, (sin_time as f64) * 50.0),
    );

    // Animate rotation
    transform.rotation = Quat::from_rotation_z(std::f32::consts::TAU * sin_time);
}
