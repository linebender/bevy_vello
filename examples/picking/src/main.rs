use bevy::{
    asset::{AssetMetaCheck, embedded_asset},
    camera_controller::pan_camera::{PanCamera, PanCameraPlugin},
    color::palettes::css,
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
    .add_systems(Startup, enable_debug)
    .add_systems(Startup, load_lottie.spawn())
    .add_systems(Update, print_metadata);
    embedded_asset!(app, "assets/calendar.json");
    app.run();
}

fn setup_camera() -> impl Scene {
    bsn! { Camera2d PanCamera VelloView }
}

fn enable_debug(mut config: ResMut<GizmoConfigStore>) {
    config.config_mut::<AabbGizmoConfigGroup>().1.draw_all = true;
}

fn load_lottie() -> impl Scene {
    bsn! {
        VelloLottie2d("embedded://picking/assets/calendar.json")
        Theme::new().add("calendar", css::YELLOW.into())
        PlaybackOptions {
            speed: 0.0,
        }
        Transform::from_scale(Vec3::splat(20.0))
        on(on_pointer_press)
        on(on_pointer_release)
        on(on_pointer_enter)
        on(on_pointer_leave)
    }
}

fn on_pointer_enter(trigger: On<PointerOver>, mut theme: Single<&mut Theme>) {
    println!("Mouse entered: {:?}", trigger.event());
    *(theme.as_mut()) = Theme::new().add("calendar", css::ORANGE.into());
}

fn on_pointer_press(trigger: On<PointerPress>, mut theme: Single<&mut Theme>) {
    println!("Mouse pressed: {:?}", trigger.event());
    *(theme.as_mut()) = Theme::new().add("calendar", css::RED.into());
}

fn on_pointer_release(trigger: On<PointerRelease>, mut theme: Single<&mut Theme>) {
    println!("Mouse released: {:?}", trigger.event());
    *(theme.as_mut()) = Theme::new().add("calendar", css::ORANGE.into());
}

fn on_pointer_leave(trigger: On<PointerOut>, mut theme: Single<&mut Theme>) {
    println!("Mouse exited ({:?})", trigger.event());
    *(theme.as_mut()) = Theme::new().add("calendar", css::YELLOW.into());
}

fn print_metadata(
    mut asset_ev: MessageReader<AssetEvent<VelloLottie>>,
    assets: Res<Assets<VelloLottie>>,
) {
    for ev in asset_ev.read() {
        if let AssetEvent::LoadedWithDependencies { id } = ev {
            let asset = assets.get(*id).unwrap();
            println!(
                "Lottie layers in composition:\n{:#?}",
                asset.composition.as_ref().get_layers().collect::<Vec<_>>()
            );
        }
    }
}
