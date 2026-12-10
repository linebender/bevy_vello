use std::time::Instant;

use bevy::{
    app::PluginsState,
    camera::RenderTarget,
    diagnostic::DiagnosticsStore,
    prelude::*,
    render::{RenderApp, RenderPlugin, renderer::RenderDevice},
};
use bevy_vello::{
    VelloPlugin,
    prelude::*,
    render::diagnostics::{GLYPH_COUNT, UI_TEXT_COUNT, WORLD_TEXT_COUNT},
    vello::wgpu,
};

fn main() {
    let case = std::env::var("VELLO_TEXT_CASE").unwrap_or_else(|_| "static".into());
    let (labels, views) = match case.as_str() {
        "single" => (1, 1),
        "static" | "moving" | "edited" | "ui" => (256, 1),
        "two-views" => (256, 2),
        _ => panic!("expected single, static, two-views, moving, edited, or ui"),
    };

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                ..default()
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            }),
    )
    .add_plugins(VelloPlugin::default());
    while app.plugins_state() != PluginsState::Ready {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();

    let mut cameras = Vec::new();
    for order in 0..views {
        let image = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(Image::new_target_texture(
                960,
                600,
                wgpu::TextureFormat::Rgba8UnormSrgb,
                None,
            ));
        cameras.push(
            app.world_mut()
                .spawn((
                    Camera2d,
                    Camera {
                        order: order as isize,
                        ..default()
                    },
                    RenderTarget::Image(image.into()),
                    VelloView,
                ))
                .id(),
        );
    }

    let mut entities = Vec::new();
    for i in 0..labels {
        let x = (i % 32) as f32 * 28.0;
        let y = (i / 32) as f32 * 17.0;
        let value = format!("Label {i:04} abc");
        let style = VelloTextStyle {
            font_size: 13.0,
            ..default()
        };
        let entity = if case == "ui" {
            app.world_mut().spawn((
                UiVelloText {
                    value,
                    style,
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x),
                    top: px(y),
                    width: px(100),
                    height: px(17),
                    ..default()
                },
                UiTargetCamera(cameras[0]),
            ))
        } else {
            app.world_mut().spawn((
                VelloText2d {
                    value,
                    style,
                    ..default()
                },
                Transform::from_xyz(x - 445.0, y - 240.0, 0.0),
            ))
        };
        entities.push(entity.id());
    }

    let device = app
        .sub_app(RenderApp)
        .world()
        .resource::<RenderDevice>()
        .clone();
    let mut samples = Vec::with_capacity(100);
    for frame in 0..145 {
        let start = Instant::now();
        match case.as_str() {
            "moving" => {
                let delta = if frame % 2 == 0 { 1.0 } else { -1.0 };
                for entity in &entities {
                    app.world_mut()
                        .get_mut::<Transform>(*entity)
                        .unwrap()
                        .translation
                        .x += delta;
                }
            }
            "edited" => {
                for entity in &entities {
                    let mut text = app.world_mut().get_mut::<VelloText2d>(*entity).unwrap();
                    text.value.pop();
                    text.value.push(if frame % 2 == 0 { 'x' } else { 'y' });
                }
            }
            _ => {}
        }
        app.update();
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        if frame >= 45 {
            samples.push(start.elapsed().as_secs_f64() * 1000.0);
        }
    }

    let diagnostics = app.world().resource::<DiagnosticsStore>();
    let count = |path| diagnostics.get(&path).unwrap().value().unwrap() as usize;
    let drawn = count(if case == "ui" {
        UI_TEXT_COUNT
    } else {
        WORLD_TEXT_COUNT
    });
    let glyphs = count(GLYPH_COUNT);
    assert_eq!(drawn, labels * views);
    assert!(glyphs >= drawn);

    samples.sort_by(f64::total_cmp);
    let median = (samples[49] + samples[50]) / 2.0;
    println!(
        "{case} ({drawn} labels across {views} views, {glyphs} glyphs): median {median:.3} ms, p95 {:.3} ms",
        samples[94]
    );
}
