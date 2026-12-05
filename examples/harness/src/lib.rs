//! Shared windowed and offscreen setup for the examples.
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use bevy::{
    app::ScheduleRunnerPlugin,
    asset::{AssetMetaCheck, AssetPath, UntypedAssetId, UntypedAssetLoadFailedEvent},
    camera::{CameraUpdateSystems, NormalizedRenderTarget, RenderTarget},
    ecs::system::SystemParam,
    prelude::*,
    render::{
        RenderApp, RenderPlugin,
        camera::ExtractedCamera,
        render_resource::TextureFormat,
        renderer::{RenderGraph, RenderGraphSystems},
        view::{
            ViewTarget,
            screenshot::{Screenshot, ScreenshotCaptured},
        },
    },
    ui::DefaultUiCamera,
    window::{PrimaryWindow, WindowRef},
};

pub fn app() -> App {
    app_with_window(Window::default())
}

pub fn app_with_window(window: Window) -> App {
    build(window, cfg!(feature = "headless"))
}

pub fn headless(window: Window) -> App {
    build(window, true)
}

fn build(window: Window, headless: bool) -> App {
    let size = window.resolution.physical_size();
    let mut plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        })
        .set(AssetPlugin {
            meta_check: AssetMetaCheck::Never,
            ..default()
        });
    let mut app = App::new();
    if !headless {
        app.add_plugins(plugins);
        return app;
    }

    #[cfg(feature = "window")]
    {
        plugins = plugins.disable::<bevy::winit::WinitPlugin>();
    }
    plugins = plugins.set(RenderPlugin {
        synchronous_pipeline_compilation: true,
        ..default()
    });
    app.add_plugins(plugins)
        .add_plugins(ScheduleRunnerPlugin::default());
    let image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    let image = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    let target = NormalizedRenderTarget::Image(image.clone().into());
    let submitted = Arc::new(AtomicBool::new(false));
    let signal = Arc::clone(&submitted);
    app.sub_app_mut(RenderApp).add_systems(
        RenderGraph,
        (move |views: Query<&ExtractedCamera, With<ViewTarget>>| {
            if views
                .iter()
                .any(|camera| camera.target.as_ref() == Some(&target))
            {
                signal.store(true, Ordering::Relaxed);
            }
        })
        .in_set(RenderGraphSystems::Finish),
    );
    app.insert_resource(CaptureTarget(image))
        .init_resource::<StartupAssets>()
        .add_systems(PostStartup, preserve_ui_camera)
        .add_systems(PostUpdate, redirect_cameras.before(CameraUpdateSystems))
        .add_systems(
            Update,
            capture.run_if((move || submitted.load(Ordering::Relaxed)).and_then(run_once)),
        );
    app
}

#[derive(Resource)]
struct CaptureTarget(Handle<Image>);

#[derive(Resource, Default)]
struct StartupAssets(Vec<UntypedAssetId>);

/// Loads scene assets and lets a headless capture wait for their dependencies.
#[derive(SystemParam)]
pub struct ExampleAssets<'w> {
    server: Res<'w, AssetServer>,
    pending: Option<ResMut<'w, StartupAssets>>,
}

impl ExampleAssets<'_> {
    pub fn load<'a, A: Asset>(&mut self, path: impl Into<AssetPath<'a>>) -> Handle<A> {
        let handle = self.server.load(path);
        if let Some(pending) = &mut self.pending {
            pending.0.push(handle.id().untyped());
        }
        handle
    }
}

// Bevy implicitly selects a UI camera from cameras targeting the primary window.
// Keep that selection when those cameras move to the image.
fn preserve_ui_camera(mut commands: Commands, ui_camera: DefaultUiCamera) {
    if let Some(camera) = ui_camera.get() {
        commands.entity(camera).insert(IsDefaultUiCamera);
    }
}

fn redirect_cameras(
    target: Res<CaptureTarget>,
    assets: Res<StartupAssets>,
    server: Res<AssetServer>,
    mut failures: MessageReader<UntypedAssetLoadFailedEvent>,
    window: Single<Entity, With<PrimaryWindow>>,
    mut cameras: Query<&mut RenderTarget, With<Camera>>,
) {
    if let Some(failure) = failures.read().next() {
        panic!("Failed to load {}: {}", failure.path, failure.error);
    }
    if !assets
        .0
        .iter()
        .all(|id| server.is_loaded_with_dependencies(*id))
    {
        return;
    }
    for mut camera in &mut cameras {
        if matches!(*camera, RenderTarget::Window(WindowRef::Primary))
            || matches!(*camera, RenderTarget::Window(WindowRef::Entity(id)) if id == *window)
        {
            *camera = RenderTarget::Image(target.0.clone().into());
        }
    }
}

fn capture(mut commands: Commands, target: Res<CaptureTarget>) {
    commands
        .spawn(Screenshot::image(target.0.clone()))
        .observe(save_and_exit);
}

fn save_and_exit(event: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = std::env::args_os()
            .nth(1)
            .unwrap_or_else(|| "screenshot.png".into());
        event
            .image
            .clone()
            .try_into_dynamic()
            .expect("screenshot format")
            .to_rgb8()
            .save(&path)
            .expect("save screenshot");
    }
    #[cfg(target_arch = "wasm32")]
    bevy::render::view::screenshot::save_to_disk("screenshot.png")(event);
    exit.write(AppExit::Success);
}
