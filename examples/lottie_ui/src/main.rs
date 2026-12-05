use bevy::{asset::embedded_asset, prelude::*};
use bevy_vello::{VelloPlugin, prelude::*};
use example_harness::ExampleAssets;

fn main() {
    let mut app = example_harness::app();
    app.add_plugins(VelloPlugin::default())
        .add_systems(Startup, enable_debug)
        .add_systems(Startup, setup_camera)
        .add_systems(Startup, load_lottie);
    embedded_asset!(app, "assets/Tiger.json");
    app.run();
}

fn enable_debug(mut options: ResMut<GlobalUiDebugOptions>) {
    options.enabled = true;
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((Camera2d, VelloView));
}

fn load_lottie(mut commands: Commands, mut asset_server: ExampleAssets) {
    let one_third = Val::Percent(100.0 / 3.0);
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: one_third,
            top: one_third,
            width: one_third,
            height: one_third,
            ..default()
        },
        UiVelloLottie(asset_server.load("embedded://lottie_ui/assets/Tiger.json")),
    ));
}
