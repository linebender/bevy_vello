use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    prelude::*,
    render::{
        RenderApp,
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
};
use bevy_vello::{VelloPlugin, prelude::*, vello::wgpu::TextureFormat};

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
            canvas_render_layers: RenderLayers::layer(0).with(1),
            ..default()
        },
    ));

    let world = app.world_mut();
    let asset = spawn_case(world, case);
    let server = world.resource::<AssetServer>().clone();
    let image = Image::new_target_texture(256, 256, TextureFormat::Rgba8UnormSrgb, None);
    let target = world.resource_mut::<Assets<Image>>().add(image);
    let camera_target = target.clone();
    app.add_systems(
        Update,
        (move |mut commands: Commands, source: Option<Res<super::camera_image::StaticImage>>| {
            let camera = commands
                .spawn((
                    Camera2d,
                    VelloView,
                    RenderTarget::Image(camera_target.clone().into()),
                ))
                .id();
            if let Some(source) = source {
                super::camera_image::spawn_hud(&mut commands, camera, &source);
            }
        })
        .run_if(
            (move || asset.is_none_or(|id| server.is_loaded_with_dependencies(id)))
                .and_then(run_once),
        ),
    );

    // The render world signals after the camera has submitted its first frame.
    let rendered = Arc::new(AtomicBool::new(false));
    let signal = rendered.clone();
    let capture_target = target.id();
    app.sub_app_mut(RenderApp).add_observer(move |event: On<bevy_vello::render::VelloViewRendered>, cameras: Query<&bevy::render::camera::ExtractedCamera>| {
        if let Ok(camera) = cameras.get(event.0) && matches!(&camera.target,Some(bevy::camera::NormalizedRenderTarget::Image(image)) if image.handle.id()==capture_target) {
            signal.store(true, Ordering::Relaxed);
        }
    });
    if case == Case::CameraImage {
        app.add_systems(Update, super::camera_image::flip_panels);
    }
    app.add_systems(
        Update,
        (move |mut commands: Commands, source: Option<Res<super::camera_image::StaticImage>>| {
            if let Some(source) = source {
                // Redirect the producer into Bevy's screenshot attachment on the capture frame.
                commands.spawn(Screenshot::image(source.producer.clone()));
            }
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
