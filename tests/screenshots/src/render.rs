use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        RenderApp,
        render_resource::PipelineCache,
        sync_world::MainEntity,
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
};
use bevy_vello::{VelloPlugin, prelude::*, render::VelloViewRendered, vello::wgpu::TextureFormat};

use super::Case;

pub fn run(case: Case, output: PathBuf) -> AppExit {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/assets").into(),
                ..default()
            })
            .set(WindowPlugin {
                // Keep the headless fixtures at a reproducible resolution.
                primary_window: Some(Window {
                    resolution: (256, 256).into(),
                    ..default()
                }),
                ..default()
            })
            .set(bevy::render::RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            }),
    )
    .add_plugins((
        bevy::app::ScheduleRunnerPlugin::default(),
        VelloPlugin {
            canvas_render_layers: layered_cube::layers().with(0),
            ..default()
        },
    ));

    let world = app.world_mut();
    let size = if case == Case::LayeredCube { 512 } else { 256 };
    let image = Image::new_target_texture(size, size, TextureFormat::Rgba8UnormSrgb, None);
    let target = world.resource_mut::<Assets<Image>>().add(image);
    let camera = if case == Case::LayeredCube {
        layered_cube::spawn(world, RenderTarget::Image(target.clone().into()))
    } else {
        let camera = world.spawn_empty().id();
        let asset = spawn_case(world, case);
        let server = world.resource::<AssetServer>().clone();
        let camera_target = target.clone();
        app.add_systems(
            Update,
            (move |mut commands: Commands| {
                commands
                    .entity(camera)
                    .insert((VelloView, RenderTarget::Image(camera_target.clone().into())));
            })
            .run_if(
                (move || asset.is_none_or(|id| server.is_loaded_with_dependencies(id)))
                    .and_then(run_once),
            ),
        );
        camera
    };

    // The render world signals once the display camera has rendered and its pipelines are ready.
    let rendered = Arc::new(AtomicBool::new(false));
    let signal = rendered.clone();
    app.sub_app_mut(RenderApp).add_observer(
        move |event: On<VelloViewRendered>,
              views: Query<&MainEntity>,
              pipelines: Res<PipelineCache>| {
            if views.get(event.0).is_ok_and(|view| view.id() == camera)
                && pipelines.waiting_pipelines().next().is_none()
            {
                signal.store(true, Ordering::Relaxed);
            }
        },
    );
    if case == Case::CameraImage {
        app.add_systems(Update, super::camera_image::flip_panels);
    }
    app.add_systems(
        Update,
        (move |mut commands: Commands| {
            let path = output.clone();
            commands.spawn(Screenshot::image(target.clone())).observe(
                move |capture: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    let image = capture
                        .image
                        .clone()
                        .try_into_dynamic()
                        .expect("could not decode screenshot");
                    let result = match image.to_rgb8().save(&path) {
                        Ok(()) => AppExit::Success,
                        Err(error) => {
                            eprintln!("Could not save {}: {error}", path.display());
                            AppExit::error()
                        }
                    };
                    exit.write(result);
                },
            );
        })
        .run_if((move || rendered.load(Ordering::Relaxed)).and_then(run_once)),
    );
    app.run()
}

fn spawn_case(world: &mut World, case: Case) -> Option<bevy::asset::UntypedAssetId> {
    let server = world.resource::<AssetServer>().clone();
    match case {
        Case::CameraImage => {
            super::camera_image::setup(world);
            None
        }
        Case::TextDefault | Case::TextCustom | Case::TextStyled => {
            let mut style = VelloTextStyle {
                font_size: 32.0,
                ..default()
            };
            if case == Case::TextCustom {
                style.font = server.load("DejaVuSans.ttf");
            } else if case == Case::TextStyled {
                style.letter_spacing = 3.0;
                style.brush = peniko::Color::from_rgb8(255, 145, 48).into();
            }
            let font = (case == Case::TextCustom).then(|| style.font.id().untyped());
            world.spawn((
                VelloText2d {
                    value: "Vello 012".into(),
                    style,
                    ..default()
                },
                VelloTextAnchor::Center,
            ));
            font
        }
        Case::SvgTiger => {
            let svg = server.load("Ghostscript_Tiger.svg");
            let id = svg.id().untyped();
            world.spawn((VelloSvg2d(svg), Transform::from_scale(Vec3::splat(0.25))));
            Some(id)
        }
        Case::LottieTiger => {
            let tiger = server.load("Tiger.json");
            let id = tiger.id().untyped();
            world.spawn((
                VelloLottie2d(tiger),
                PlaybackOptions {
                    speed: 0.,
                    ..default()
                },
                Transform::from_scale(Vec3::splat(0.23)),
            ));
            Some(id)
        }
        Case::LayeredCube => unreachable!("the layered cube spawns its own cameras"),
        Case::Scene => {
            let mut scene = VelloScene2d::new();
            scene.fill(
                peniko::Fill::NonZero,
                kurbo::Affine::IDENTITY,
                peniko::Color::from_rgb8(28, 160, 210),
                None,
                &kurbo::RoundedRect::new(-85., -60., 55., 40., 14.),
            );
            scene.fill(
                peniko::Fill::NonZero,
                kurbo::Affine::IDENTITY,
                peniko::Color::from_rgba8(235, 65, 70, 180),
                None,
                &kurbo::Circle::new((42., 25.), 48.),
            );
            world.spawn(scene);
            None
        }
    }
}
