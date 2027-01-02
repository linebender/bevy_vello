//! Record whole-frame intervals for visible world-space entities.
use bevy::{
    prelude::*,
    render::renderer::RenderAdapterInfo,
    window::{PresentMode, WindowResolution},
    winit::WinitSettings,
};
use bevy_vello::{
    VelloPlugin,
    integrations::{lottie::load_lottie_from_str, svg::load_svg_from_str},
    prelude::*,
};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const COUNTS: [usize; 4] = [1, 16, 64, 128];
const KINDS: [&str; 4] = ["Text", "SVG", "Lottie", "Scene"];
const TRIALS: usize = 3;
const SAMPLES: usize = 90;
const WIDTH: u32 = 960;
const HEIGHT: u32 = 600;

#[derive(Resource)]
struct Fixtures {
    svg: Handle<VelloSvg>,
    lottie: Handle<VelloLottie>,
}

#[derive(Resource)]
struct Sweep {
    output: PathBuf,
    trial: usize,
    start: Option<Duration>,
    samples: Vec<f64>,
    rows: Vec<Value>,
}
impl Sweep {
    fn condition(&self) -> (usize, usize) {
        // Rotate workload order across repetitions to vary which fixture runs first.
        let rep = self.trial / (KINDS.len() * COUNTS.len());
        (
            (self.trial / COUNTS.len() + rep) % KINDS.len(),
            COUNTS[self.trial % COUNTS.len()],
        )
    }
}

#[derive(Component)]
struct Item;

fn main() {
    let output = std::env::args_os()
        .nth(1)
        .expect("supply an output JSON path");
    App::new()
        .insert_resource(WinitSettings::continuous())
        .insert_resource(Sweep {
            output: output.into(),
            trial: 0,
            start: None,
            samples: Vec::new(),
            rows: Vec::new(),
        })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "bevy_vello rendering benchmarks".into(),
                resolution: WindowResolution::new(WIDTH, HEIGHT).with_scale_factor_override(1.),
                resizable: false,
                present_mode: PresentMode::AutoNoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(VelloPlugin::default())
        .add_systems(Startup, setup)
        .add_systems(Update, (prepare, redraw, measure).chain())
        .run();
}

fn setup(
    mut cmd: Commands,
    mut svgs: ResMut<Assets<VelloSvg>>,
    mut animations: ResMut<Assets<VelloLottie>>,
) {
    cmd.spawn((Camera2d, VelloView));
    cmd.insert_resource(Fixtures {
        svg: svgs.add(
            load_svg_from_str(include_str!(
                "../../../examples/assets/Ghostscript_Tiger.svg"
            ))
            .unwrap(),
        ),
        lottie: animations.add(
            load_lottie_from_str(include_str!("../../../examples/assets/Tiger.json")).unwrap(),
        ),
    });
}

fn prepare(
    mut cmd: Commands,
    sweep: Res<Sweep>,
    fixtures: Res<Fixtures>,
    items: Query<Entity, With<Item>>,
) {
    if sweep.start.is_some() || sweep.trial >= TRIALS * KINDS.len() * COUNTS.len() {
        return;
    }
    for entity in items {
        cmd.entity(entity).despawn();
    }
    let (kind, count) = sweep.condition();
    for i in 0..count {
        // Populate the same slots in a 16 by 8 grid. Permutation keeps sparse cases spread out.
        let slot = (i * 73) % 128;
        let x = (slot % 16) as f32 * 60. - 450.;
        let y = (slot / 16) as f32 * 75. - 262.5;
        let mut entity = cmd.spawn((Item, Transform::from_xyz(x, y, 0.)));
        match kind {
            0 => {
                entity.insert((
                    VelloText2d {
                        value: format!("Label {i:03}"),
                        style: VelloTextStyle {
                            font_size: 10.,
                            brush: peniko::Brush::Solid(peniko::Color::WHITE),
                            ..default()
                        },
                        ..default()
                    },
                    VelloTextAnchor::Center,
                ));
            }
            1 => {
                entity.insert((
                    VelloSvg2d(fixtures.svg.clone()),
                    Transform::from_xyz(x, y, 0.).with_scale(Vec3::splat(52. / 900.)),
                ));
            }
            2 => {
                entity.insert((
                    VelloLottie2d(fixtures.lottie.clone()),
                    Transform::from_xyz(x, y, 0.).with_scale(Vec3::splat(52. / 1024.)),
                ));
            }
            _ => {
                entity.insert(VelloScene2d::new());
            }
        }
    }
}

fn redraw(time: Res<Time>, mut scenes: Query<&mut VelloScene2d, With<Item>>) {
    let radius = f64::from(10. + 9. * time.elapsed_secs().sin());
    for mut scene in &mut scenes {
        scene.reset();
        scene.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::IDENTITY,
            peniko::Color::from_rgb8(57, 140, 148),
            None,
            &kurbo::RoundedRect::new(-26., -26., 26., 26., radius),
        );
    }
}

fn measure(
    time: Res<Time<Real>>,
    mut sweep: ResMut<Sweep>,
    adapter: Res<RenderAdapterInfo>,
    window: Single<&Window>,
    mut exit: MessageWriter<AppExit>,
) {
    let now = time.elapsed();
    let start = *sweep.start.get_or_insert(now);
    if now - start < Duration::from_secs(2) {
        return;
    }
    sweep.samples.push(time.delta_secs_f64() * 1000.);
    if sweep.samples.len() < SAMPLES {
        return;
    }
    let (kind, count) = sweep.condition();
    let mut samples = std::mem::take(&mut sweep.samples);
    samples.sort_by(f64::total_cmp);
    let median = (samples[SAMPLES / 2 - 1] + samples[SAMPLES / 2]) / 2.;
    let p95 = samples[(SAMPLES * 95).div_ceil(100) - 1];
    sweep.rows.push(json!({"workload":KINDS[kind],"entities":count,"median_ms":median,"p95_ms":p95,"intervals_ms":samples}));
    println!(
        "{} × {count}: median {median:.2} ms, p95 {p95:.2} ms",
        KINDS[kind]
    );
    sweep.trial += 1;
    sweep.start = None;
    if sweep.trial == TRIALS * KINDS.len() * COUNTS.len() {
        let report = json!({"schema":1,"adapter":adapter.name,"backend":format!("{:?}",adapter.backend),
            "os":std::env::consts::OS,"arch":std::env::consts::ARCH,"resolution":[window.physical_width(),window.physical_height()],
            "warmup_seconds":2,"samples":SAMPLES,"trials":TRIALS,"present_mode":"AutoNoVsync",
            "generated_at_unix_seconds":SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
            "results":sweep.rows});
        std::fs::write(
            &sweep.output,
            serde_json::to_string(&report).unwrap() + "\n",
        )
        .expect("write benchmark report");
        exit.write(AppExit::Success);
    }
}
