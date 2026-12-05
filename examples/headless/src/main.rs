use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use bevy::{
    asset::embedded_asset,
    camera::{RenderTarget, Viewport},
    core_pipeline::Core2d,
    prelude::*,
    render::{
        RenderApp,
        camera::CameraRenderGraph,
        renderer::{RenderGraph, RenderGraphSystems},
        view::{
            ViewTarget,
            screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
        },
    },
};
use bevy_vello::{
    VelloPlugin,
    prelude::*,
    vello::{peniko::color::AlphaColor, wgpu::TextureFormat},
};

#[derive(Resource)]
struct ScreenshotTarget(Handle<Image>);

fn main() {
    let rendered = Arc::new(AtomicBool::new(false));
    let render_signal = Arc::clone(&rendered);
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::render::RenderPlugin {
            // Compile the canvas pipeline before the frame is captured.
            synchronous_pipeline_compilation: true,
            ..default()
        },
        bevy::image::ImagePlugin::default(),
        bevy::camera::CameraPlugin,
        bevy::core_pipeline::CorePipelinePlugin,
        bevy::mesh::MeshPlugin,
        bevy::window::WindowPlugin::default(),
        bevy::sprite::SpritePlugin,
        bevy::sprite_render::SpriteRenderPlugin,
        bevy::text::TextPlugin,
    ))
    .add_plugins(VelloPlugin::default())
    .add_systems(Startup, (load_svg, load_text))
    .add_systems(Update, setup_camera.run_if(tiger_loaded.and_then(run_once)))
    .add_systems(
        Update,
        screenshot.run_if((move || rendered.load(Ordering::Relaxed)).and_then(run_once)),
    );
    // The camera exists only after the SVG loads. Signal once its frame has been submitted.
    app.sub_app_mut(RenderApp).add_systems(
        RenderGraph,
        (move |_: Single<&ViewTarget, With<VelloView>>| {
            render_signal.store(true, Ordering::Relaxed)
        })
        .in_set(RenderGraphSystems::Finish),
    );
    embedded_asset!(app, "assets/Ghostscript_Tiger.svg");
    app.run();
}

fn setup_camera(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // Create image render target
    let image = Image::new_target_texture(900, 900, TextureFormat::Rgba8UnormSrgb, None);
    let image_handle = images.add(image);

    commands.spawn((
        Camera2d,
        Camera {
            viewport: Some(Viewport {
                physical_size: UVec2 { x: 900, y: 900 },
                ..Default::default()
            }),
            ..default()
        },
        RenderTarget::Image(image_handle.clone().into()),
        CameraRenderGraph::new(Core2d),
        VelloView,
    ));

    // Store the image handle for screenshot
    commands.insert_resource(ScreenshotTarget(image_handle));
}

fn load_svg(mut commands: Commands, asset_server: ResMut<AssetServer>) {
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

fn tiger_loaded(tiger: Single<&VelloSvg2d>, svgs: Res<Assets<VelloSvg>>) -> bool {
    svgs.contains(tiger.id())
}

fn screenshot(mut commands: Commands, target: Res<ScreenshotTarget>) {
    let path = "./screenshot.png";
    commands
        .spawn(Screenshot::image(target.0.clone()))
        .observe(save_to_disk(path))
        .observe(exit_system);
}

fn exit_system(_trigger: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>) {
    exit.write(AppExit::Success);
}
