use std::{
    f64::consts::{FRAC_PI_4, SQRT_2},
    ops::DerefMut,
};

use bevy::{
    camera_controller::pan_camera::{PanCamera, PanCameraPlugin},
    color::palettes::css,
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::Button,
};
use bevy_vello::{VelloPlugin, prelude::*};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(PanCameraPlugin)
        .add_plugins(VelloPlugin::default())
        .add_systems(Startup, setup_camera)
        .add_systems(Startup, enable_debug)
        .add_systems(Startup, setup_ui)
        .add_systems(Update, update_ui)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((Camera2d, PanCamera::default(), VelloView));
}

fn enable_debug(mut options: ResMut<GlobalUiDebugOptions>) {
    options.enabled = true;
}

fn setup_ui(mut commands: Commands) {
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
        Button,
        Hovered::default(),
        UiVelloScene::new(),
    ));
}
fn update_ui(mut query: Single<(&ComputedNode, &Hovered, Has<Pressed>, &mut UiVelloScene)>) {
    let (node, hovered, pressed, scene) = query.deref_mut();

    // We draw with logical pixels. We need the logical size of this node.
    let logical_size = node.size() * node.inverse_scale_factor();

    let dmin = f32::min(logical_size.x, logical_size.y);
    let radius = (dmin / 2.0) as f64;
    let center = logical_size / 2.0;
    let center = kurbo::Point::from((center.x as f64, center.y as f64));

    scene.reset();
    if hovered.0 || *pressed {
        let green = if *pressed { 110 } else { 255 };
        let color = peniko::Color::from_rgb8(0, green, 0);
        scene.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::default(),
            color,
            None,
            &kurbo::Circle::new(center, radius),
        );
        scene.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::rotate_about(FRAC_PI_4, center)
                .then_translate(kurbo::Vec2::new(SQRT_2 / 2.0, SQRT_2 / 2.0) * radius * 0.2)
                .then_translate(kurbo::Vec2::new(0.0, radius * -0.1)),
            peniko::Color::WHITE,
            None,
            &kurbo::Rect::from_center_size(center, (radius * 0.2, radius)),
        );
        scene.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::rotate_about(-FRAC_PI_4, center)
                .then_translate(kurbo::Vec2::new(SQRT_2 / -2.0, SQRT_2 / -2.0) * radius * 0.1)
                .then_translate(kurbo::Vec2::new(SQRT_2 / -2.0, SQRT_2 / 2.0) * radius * 0.4)
                .then_translate(kurbo::Vec2::new(0.0, radius * -0.1)),
            peniko::Color::WHITE,
            None,
            &kurbo::Rect::from_center_size(center, (radius * 0.2, radius * 0.5)),
        );
    } else {
        scene.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::default(),
            peniko::Color::from_rgba8(255, 0, 0, 255),
            None,
            &kurbo::Circle::new(center, radius),
        );
        scene.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::rotate_about(FRAC_PI_4, center),
            peniko::Color::WHITE,
            None,
            &kurbo::Rect::from_center_size(center, (radius * 0.2, radius * 1.25)),
        );
        scene.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::rotate_about(-FRAC_PI_4, center),
            peniko::Color::WHITE,
            None,
            &kurbo::Rect::from_center_size(center, (radius * 0.2, radius * 1.25)),
        );
    }
}
