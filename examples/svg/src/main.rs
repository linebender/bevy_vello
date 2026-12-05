use bevy::{asset::embedded_asset, prelude::*};
use bevy_vello::{VelloPlugin, prelude::*};
use example_harness::ExampleAssets;

fn main() {
    let mut app = example_harness::app();
    app.add_plugins(VelloPlugin::default())
        .add_systems(Startup, setup_camera)
        .add_systems(Startup, load_svg);
    embedded_asset!(app, "assets/Ghostscript_Tiger.svg");
    app.run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((Camera2d, VelloView));
}

fn load_svg(mut commands: Commands, mut asset_server: ExampleAssets) {
    commands
        .spawn((
            VelloSvg2d(asset_server.load("embedded://svg/assets/Ghostscript_Tiger.svg")),
            VelloSvgAnchor::Center,
        ))
        .insert(Transform::from_scale(Vec3::splat(0.5)));
}
