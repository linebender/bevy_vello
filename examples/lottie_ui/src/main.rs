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
    .add_systems(Startup, enable_debug)
    .add_systems(Startup, setup_camera.spawn())
    .add_systems(Startup, load_lottie.spawn());
    embedded_asset!(app, "assets/Tiger.json");
    app.run();
}

fn enable_debug(mut options: ResMut<GlobalUiDebugOptions>) {
    options.enabled = true;
}

fn setup_camera() -> impl Scene {
    bsn! { Camera2d PanCamera VelloView }
}

fn load_lottie() -> impl Scene {
    let one_third = Val::Percent(100.0 / 3.0);
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: one_third,
            top: one_third,
            width: one_third,
            height: one_third,
        }
        UiVelloLottie("embedded://lottie_ui/assets/Tiger.json")
    }
}
