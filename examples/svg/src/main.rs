use bevy::{
    asset::{AssetMetaCheck, embedded_asset},
    camera_controller::pan_camera::{PanCamera, PanCameraPlugin},
    prelude::*,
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
    .add_systems(Startup, setup_camera.spawn())
    .add_systems(Startup, load_svg.spawn());
    embedded_asset!(app, "assets/Ghostscript_Tiger.svg");
    app.run();
}

fn setup_camera() -> impl Scene {
    bsn! { Camera2d PanCamera VelloView }
}

fn load_svg() -> impl Scene {
    bsn! {
        VelloSvg2d("embedded://svg/assets/Ghostscript_Tiger.svg")
        VelloSvgAnchor::Center
        Transform::from_scale(Vec3::splat(0.5))
    }
}
