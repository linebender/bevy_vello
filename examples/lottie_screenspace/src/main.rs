use bevy::{
    asset::{AssetMetaCheck, embedded_asset},
    camera_controller::pan_camera::{PanCamera, PanCameraPlugin},
    prelude::*,
    window::PrimaryWindow,
};
use bevy_vello::{VelloPlugin, prelude::*};

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(AssetPlugin {
        meta_check: AssetMetaCheck::Never,
        ..default()
    }))
    .add_plugins(PanCameraPlugin)
    .add_plugins(VelloPlugin::default())
    .add_systems(Startup, setup_camera)
    .add_systems(Startup, load_lottie)
    .add_systems(Update, animate_svg_worldspace);
    embedded_asset!(app, "assets/Tiger.json");
    app.run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((Camera2d, PanCamera::default(), VelloView));
}

fn load_lottie(mut commands: Commands, asset_server: ResMut<AssetServer>) {
    commands
        .spawn((
            VelloLottie2d(asset_server.load("embedded://lottie_screenspace/assets/Tiger.json")),
            VelloLottieAnchor::Center,
        ))
        .insert(Transform::from_scale(Vec3::splat(0.25)));
}

fn animate_svg_worldspace(
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera_query: Single<&Transform, With<Camera2d>>,
    mut transform: Single<&mut Transform, (With<VelloLottie2d>, Without<Camera2d>)>,
) -> Result {
    let window = *window;
    let camera_tf = *camera_query;

    // Keep the orbit centered and the same size on screen as the camera moves.
    let radius = window.width().min(window.height()) * 0.25;
    let angle = time.elapsed_secs() * 2.0;
    let offset = Vec2::from_angle(angle) * radius;
    let position = camera_tf.transform_point(offset.extend(0.0));
    transform.translation = position.truncate().extend(transform.translation.z);

    Ok(())
}
