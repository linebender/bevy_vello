mod model;
use bevy::{
    app::PluginsState,
    camera::{CameraOutputMode, RenderTarget, ScalingMode, visibility::RenderLayers},
    prelude::*,
    render::{
        RenderApp, RenderPlugin,
        render_resource::PollType,
        renderer::RenderDevice,
        view::{
            DebandDither, Tonemapping,
            screenshot::{Screenshot, ScreenshotCaptured},
        },
    },
    window::{ExitCondition, WindowPlugin, WindowResolution},
};
use bevy_vello::{VelloPlugin, prelude::*, vello::wgpu::TextureFormat};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicU32, Ordering},
    time::Instant,
};
const COLS: usize = 25;
const ROWS: usize = 10;
const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1200;
const COUNT: usize = COLS * ROWS;
static FRAMES: AtomicU32 = AtomicU32::new(0);

#[derive(Resource)]
struct Config {
    side: u32,
    show: bool,
}
#[derive(Resource)]
struct Canvas(Handle<Image>);
#[derive(Component)]
struct Penguin(f32);
#[derive(Resource, Default)]
struct Tick(u32);
#[derive(Resource, Default)]
struct Captured(bool);

fn next_random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / 16777216.
}

fn setup(
    mut cmd: Commands,
    cfg: Res<Config>,
    mut images: ResMut<Assets<Image>>,
    mut registry: ResMut<VelloImages>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut room = VelloScene2d::new();
    let mut fill = |rect: kurbo::Rect, r, g, b| {
        room.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::IDENTITY,
            peniko::Color::from_rgb8(r, g, b),
            None,
            &rect,
        );
    };
    fill(kurbo::Rect::new(0., 0., 1920., 1200.), 215, 236, 244);
    for row in (1..ROWS).step_by(2) {
        let y = row as f64 * 120.;
        fill(kurbo::Rect::new(0., y, 1920., y + 120.), 201, 227, 238);
    }
    let sphere = Sphere::new(1.).mesh().uv(16, 12);
    let material = materials.add(StandardMaterial {
        perceptual_roughness: 0.88,
        ..default()
    });
    let focus = Vec3::new(0., 1.15, 0.);
    let mut seed = 0x54328a32;
    for i in 0..COUNT {
        let tint = |h| Color::hsl(h, 0.69, 0.47);
        let body = tint(next_random(&mut seed) * 360.);
        let hat = tint(next_random(&mut seed) * 360.);
        let phase = next_random(&mut seed) * std::f32::consts::TAU;
        let layer = RenderLayers::none().with(i + 1);
        cmd.spawn((
            Penguin(phase),
            Mesh3d(meshes.add(model::model(&sphere, body, hat))),
            MeshMaterial3d(material.clone()),
            layer.clone(),
        ));
        let (target, brush) = registry
            .camera_target(&mut images, cfg.side, cfg.side)
            .unwrap();
        cmd.spawn((
            Camera3d::default(),
            bevy::light::cluster::ClusterConfig::Single,
            bevy::render::view::NoIndirectDrawing,
            Msaa::Sample4,
            Camera {
                order: i as isize - COUNT as isize,
                output_mode: CameraOutputMode::Skip,
                clear_color: ClearColorConfig::Custom(Color::NONE),
                ..default()
            },
            target,
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::FixedVertical {
                    viewport_height: 3.45,
                },
                ..OrthographicProjection::default_3d()
            }),
            Tonemapping::None,
            DebandDither::Disabled,
            Transform::from_translation(focus + Vec3::new(0., 3.2, 8.)).looking_at(focus, Vec3::Y),
            layer,
        ));
        let x = (i % COLS) as f64 * 76.8 + 38.4;
        let y = (i / COLS) as f64 * 120. + 60.;
        let brush = peniko::ImageBrush::new(brush).with_quality(peniko::ImageQuality::High);
        room.draw_image(
            &brush,
            kurbo::Affine::translate((x - 61., y - 61.))
                * kurbo::Affine::scale(122. / f64::from(cfg.side)),
        );
    }
    cmd.spawn((
        DirectionalLight {
            illuminance: 3100.,
            ..default()
        },
        Transform::from_xyz(-3., 6., 5.).looking_at(Vec3::ZERO, Vec3::Y),
        (1..=COUNT).collect::<RenderLayers>(),
    ));
    cmd.spawn((
        room,
        Transform::from_xyz(-960., 600., 0.),
        bevy::camera::primitives::Aabb::from_min_max(
            Vec3::new(0., -1200., -1.),
            Vec3::new(1920., 0., 1.),
        ),
    ));
    let mut cam = cmd.spawn((
        VelloView,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 1200.,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
    if !cfg.show {
        let image = images.add(Image::new_target_texture(
            WIDTH,
            HEIGHT,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));
        cam.insert(RenderTarget::Image(image.clone().into()));
        cmd.insert_resource(Canvas(image));
    }
}
fn animate(mut tick: ResMut<Tick>, mut birds: Query<(&Penguin, &mut Transform)>) {
    for (bird, mut t) in &mut birds {
        let phase = tick.0 as f32 * 0.055 + bird.0;
        t.rotation = Quat::from_rotation_y(phase.sin() * 0.4)
            * Quat::from_rotation_z((2. * phase).sin() * 0.075);
        t.translation.y = (phase * 2.).sin().abs() * 0.065;
    }
    tick.0 += 1;
}
fn capture(app: &mut App, path: PathBuf) {
    let img = app.world().resource::<Canvas>().0.clone();
    app.world_mut().resource_mut::<Captured>().0 = false;
    app.world_mut().spawn(Screenshot::image(img)).observe(
        move |shot: On<ScreenshotCaptured>, mut captured: ResMut<Captured>| {
            let rgb = shot.image.clone().try_into_dynamic().unwrap().to_rgb8();
            rgb.save(&path).unwrap();
            for row in 0..ROWS {
                for col in 0..COLS {
                    let x = (col * WIDTH as usize / COLS) as u32;
                    let y = (row * HEIGHT as usize / ROWS) as u32;
                    let base = rgb.get_pixel(x + 2, y + 2).0;
                    let visible = (y + 12..y + 108)
                        .step_by(2)
                        .flat_map(|j| (x + 5..x + 71).step_by(2).map(move |i| (i, j)))
                        .filter(|&(i, j)| {
                            rgb.get_pixel(i, j)
                                .0
                                .iter()
                                .zip(base)
                                .map(|(a, b)| a.abs_diff(b) as u32)
                                .sum::<u32>()
                                > 120
                        })
                        .count();
                    assert!(
                        visible >= 140,
                        "missing penguin at {row}, {col} in {}",
                        path.display()
                    );
                }
            }
            captured.0 = true;
        },
    );
    for _ in 0..100 {
        app.update();
        if app.world().resource::<Captured>().0 {
            return;
        }
    }
    panic!("Screenshot did not arrive");
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let side = args
        .iter()
        .find(|s| s.as_str() != "--show")
        .map(|s| s.parse::<u32>().expect("texture side"))
        .unwrap_or(128);
    let show = args.iter().any(|s| s == "--show");
    let mut app = App::new();
    let mut plugins = DefaultPlugins.build();
    if !show {
        plugins = plugins.disable::<bevy::winit::WinitPlugin>();
    }
    app.add_plugins((
        plugins
            .set(WindowPlugin {
                primary_window: show.then(|| Window {
                    title: "250 penguins".into(),
                    resolution: WindowResolution::new(960, 600),
                    ..default()
                }),
                exit_condition: if show {
                    ExitCondition::OnAllClosed
                } else {
                    ExitCondition::DontExit
                },
                ..default()
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            }),
        VelloPlugin::default(),
    ))
    .insert_resource(Config { side, show })
    .init_resource::<Tick>()
    .init_resource::<Captured>()
    .add_systems(
        Startup,
        (
            setup,
            |mut lights: ResMut<bevy::light::cluster::GlobalClusterSettings>| {
                lights.gpu_clustering = None
            },
        ),
    )
    .add_systems(Update, animate);
    // Bound the number of camera passes accumulated in a Metal submission.
    app.sub_app_mut(RenderApp).add_systems(
        bevy::core_pipeline::schedule::Core3d,
        (|view: bevy::render::renderer::ViewQuery<&bevy::render::camera::ExtractedCamera>,
          mut pending: bevy::render::renderer::FlushCommands| {
            if view.into_inner().order % 8 == 0 {
                pending.flush();
            }
        })
        .before(bevy::core_pipeline::schedule::Core3dSystems::Prepass),
    );
    if show {
        app.run();
        return;
    }
    app.sub_app_mut(RenderApp)
        .add_observer(|_: On<bevy_vello::render::VelloViewRendered>| {
            FRAMES.fetch_add(1, Ordering::Relaxed);
        });
    while app.plugins_state() == PluginsState::Adding {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();
    let dev = app.world().resource::<RenderDevice>().clone();
    for _ in 0..6 {
        app.update();
    }
    let mut cameras = app
        .world_mut()
        .query_filtered::<(&mut Camera, &RenderTarget), With<Camera3d>>();
    let ids: std::collections::HashSet<_> = cameras
        .iter(app.world())
        .map(|(_, target)| {
            let RenderTarget::Image(target) = target else {
                panic!("expected image")
            };
            target.handle.id()
        })
        .collect();
    assert_eq!(ids.len(), COUNT);
    for (block, direct) in [false, true, true, false, true, false, false, true]
        .into_iter()
        .cycle()
        .take(16)
        .enumerate()
    {
        for (mut c, _) in cameras.iter_mut(app.world_mut()) {
            c.output_mode = if direct {
                CameraOutputMode::Skip
            } else {
                CameraOutputMode::default()
            };
        }
        for _ in 0..4 {
            app.update();
        }
        if block < 2 {
            app.world_mut().resource_mut::<Tick>().0 = 0;
            capture(&mut app, format!("crowd-{side}-{direct}.png").into());
        }
        app.world_mut().resource_mut::<Tick>().0 = 0;
        dev.poll(PollType::wait_indefinitely()).unwrap();
        let frames = FRAMES.load(Ordering::Relaxed);
        let start = Instant::now();
        const BATCH: u32 = 24;
        for _ in 0..BATCH {
            app.update();
        }
        dev.poll(PollType::wait_indefinitely()).unwrap();
        assert_eq!(FRAMES.load(Ordering::Relaxed) - frames, BATCH);
        println!(
            "block {block} side {side} direct {direct} ms/frame {:.4}",
            start.elapsed().as_secs_f64() * 1000. / f64::from(BATCH)
        );
    }
}
