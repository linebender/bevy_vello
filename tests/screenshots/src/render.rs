use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use bevy::{
    camera::{CompositingSpace, RenderTarget},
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
    let mut vello = VelloPlugin {
        canvas_render_layers: layered_cube::layers().with(0),
        ..default()
    };
    if case == Case::UiStack {
        vello.ui_stacking = VelloUiStacking::Interleaved;
    }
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
    .add_plugins((bevy::app::ScheduleRunnerPlugin::default(), vello));

    let world = app.world_mut();
    let size = if case == Case::LayeredCube { 512 } else { 256 };
    let image = Image::new_target_texture(size, size, TextureFormat::Rgba8UnormSrgb, None);
    let target = world.resource_mut::<Assets<Image>>().add(image);
    let camera = spawn_case(&mut app, case, target.clone());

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
        app.add_systems(
            Update,
            (
                super::camera_image::flip_panels,
                super::camera_image::render_once,
            ),
        );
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

fn spawn_case(app: &mut App, case: Case, target: Handle<Image>) -> Entity {
    let world = app.world_mut();
    let server = world.resource::<AssetServer>().clone();
    let asset = match case {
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
        Case::UiStack | Case::UiStackDefault => {
            // Sibling order puts the first SVG above the background. ZIndex puts
            // the second SVG above the blue overlay even though it is spawned first.
            let svg = bevy_vello::integrations::svg::load_svg_from_str(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"><rect width="64" height="64" fill="lime"/><rect y="24" width="64" height="16" fill="gray"/></svg>"#,
            ).unwrap();
            let handle = world.resource_mut::<Assets<VelloSvg>>().add(svg);
            let node = |left, top, width, height| Node {
                position_type: PositionType::Absolute,
                left: px(left),
                top: px(top),
                width: px(width),
                height: px(height),
                ..default()
            };
            let camera = world
                .spawn((
                    VelloView,
                    CompositingSpace::Srgb,
                    RenderTarget::Image(target.into()),
                ))
                .id();
            let red = BackgroundColor(Color::srgb(1., 0., 0.));
            let blue = BackgroundColor(Color::srgb(0., 0., 1.));
            world.spawn((
                UiTargetCamera(camera),
                Node::default(),
                children![
                    (node(0., 64., 256., 64.), red),
                    (node(32., 64., 64., 64.), UiVelloSvg(handle.clone())),
                    (
                        node(160., 64., 64., 64.),
                        UiVelloSvg(handle.clone()),
                        ZIndex(1)
                    ),
                    (node(64., 64., 128., 64.), blue),
                    (
                        node(0., 160., 96., 64.),
                        ZIndex(-1),
                        children![(
                            node(16., 0., 64., 64.),
                            UiVelloSvg(handle.clone()),
                            GlobalZIndex(2)
                        )],
                    ),
                    (node(40., 160., 80., 64.), blue),
                    (
                        Node {
                            overflow: Overflow::clip(),
                            ..node(160., 160., 56., 56.)
                        },
                        children![
                            (node(-12., -12., 80., 80.), UiVelloSvg(handle)),
                            (node(26., 6., 52., 30.), blue),
                        ],
                    ),
                ],
            ));
            return camera;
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
        Case::LayeredCube => return layered_cube::spawn(world, RenderTarget::Image(target.into())),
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
    };

    let camera = world.spawn_empty().id();
    app.add_systems(
        Update,
        (move |mut commands: Commands| {
            commands
                .entity(camera)
                .insert((VelloView, RenderTarget::Image(target.clone().into())));
        })
        .run_if(
            (move || asset.is_none_or(|id| server.is_loaded_with_dependencies(id)))
                .and_then(run_once),
        ),
    );
    camera
}
