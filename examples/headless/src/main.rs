use bevy::{asset::embedded_asset, prelude::*, window::WindowResolution};
use bevy_vello::{VelloPlugin, prelude::*, vello::peniko::color::AlphaColor};
use example_harness::ExampleAssets;

fn main() {
    let mut app = example_harness::headless(Window {
        resolution: WindowResolution::new(900, 900),
        ..default()
    });
    app.add_plugins(VelloPlugin::default())
        .add_systems(Startup, (setup_camera, load_svg, load_text));
    embedded_asset!(app, "assets/Ghostscript_Tiger.svg");
    app.run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((Camera2d, VelloView));
}

fn load_svg(mut commands: Commands, mut asset_server: ExampleAssets) {
    commands.spawn(VelloSvg2d(
        asset_server.load("embedded://headless/assets/Ghostscript_Tiger.svg"),
    ));
}

fn load_text(mut commands: Commands) {
    commands.spawn((
        VelloText2d {
            value: "bevy_vello".to_string(),
            style: VelloTextStyle {
                brush: peniko::Brush::Solid(AlphaColor::from_rgb8(255, 0, 255)),
                font_size: 96.0,
                ..default()
            },
            ..default()
        },
        VelloTextAnchor::Center,
    ));
}
