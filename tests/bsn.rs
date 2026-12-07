#![cfg(all(feature = "svg", feature = "lottie"))]

use bevy::{prelude::*, scene::ScenePlugin};
use bevy_vello::prelude::*;

#[test]
fn asset_components_accept_paths_and_handles() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), ScenePlugin))
        .init_asset::<VelloSvg>()
        .init_asset::<VelloLottie>();
    let world = app.world_mut();

    let scene = world
        .spawn_scene(bsn! { VelloSvg2d("tiger.svg") VelloLottie2d("tiger.json") })
        .unwrap();
    let svg = scene.get::<VelloSvg2d>().unwrap().0.clone();
    let lottie = scene.get::<VelloLottie2d>().unwrap().0.clone();
    assert_eq!(
        svg.path().unwrap().path(),
        std::path::Path::new("tiger.svg")
    );
    assert_eq!(
        lottie.path().unwrap().path(),
        std::path::Path::new("tiger.json")
    );

    let ui = world
        .spawn_scene(bsn! { UiVelloSvg({ svg.clone() }) UiVelloLottie({ lottie.clone() }) })
        .unwrap();
    assert_eq!(ui.get::<UiVelloSvg>().unwrap().0, svg);
    assert_eq!(ui.get::<UiVelloLottie>().unwrap().0, lottie);
}
