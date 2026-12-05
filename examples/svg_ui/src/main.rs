use bevy::{asset::embedded_asset, color::palettes::css, prelude::*};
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
    let one_third = Val::Percent(100.0 / 3.0);
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: one_third,
            top: one_third,
            width: one_third,
            height: one_third,
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BorderColor::all(css::FUCHSIA.with_alpha(0.5)),
        UiVelloSvg(asset_server.load("embedded://svg_ui/assets/Ghostscript_Tiger.svg")),
    ));
}
