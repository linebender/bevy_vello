//! The left panel is a static Bevy raster image. The right panel shows the
//! earlier camera's live output. Use +/− to zoom the world behind the fixed HUD.
use bevy::{
    asset::RenderAssetUsages,
    camera::{RenderTarget, visibility::RenderLayers},
    camera_controller::pan_camera::{PanCamera, PanCameraPlugin},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use bevy_vello::{VelloPlugin, prelude::*};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            PanCameraPlugin,
            VelloPlugin {
                canvas_render_layers: RenderLayers::layer(0).with(1),
                ..default()
            },
        ))
        .add_systems(Startup, setup)
        .add_systems(Update, rotate)
        .run();
}

#[derive(Component)]
struct Spinner;

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut registry: ResMut<VelloImages>,
) {
    let target = images.add(Image::new_target_texture(
        192,
        128,
        TextureFormat::Bgra8UnormSrgb,
        None,
    ));
    let live = registry.register(&target, &images).unwrap();
    commands.spawn((
        VelloView,
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::srgb(0.08, 0.12, 0.2)),
            ..default()
        },
        RenderTarget::Image(target.into()),
        RenderLayers::layer(1),
    ));
    let mut spinner = VelloScene2d::new();
    spinner.fill(
        peniko::Fill::NonZero,
        kurbo::Affine::IDENTITY,
        peniko::Color::from_rgb8(255, 150, 40),
        None,
        &kurbo::RoundedRect::new(-55., -15., 55., 15., 8.),
    );
    commands.spawn((spinner, Spinner, RenderLayers::layer(1)));

    let camera = commands.spawn((VelloView, PanCamera::default())).id();
    let raster = images.add(Image::new(
        Extent3d {
            width: 2,
            height: 2,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        vec![
            0, 155, 180, 255, 220, 235, 235, 255, 24, 38, 48, 255, 245, 150, 60, 255,
        ],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    let mut scene = VelloScene2d::new();
    let brush = registry.register(&raster, &images).unwrap();
    scene.draw_image(
        &brush,
        kurbo::Affine::scale_non_uniform(96., 64.).then_translate((-208., -64.).into()),
    );
    scene.draw_image(&live, kurbo::Affine::translate((16., -64.)));
    commands.spawn((scene, SourceImage { _handle: raster }));

    let mut hud = UiVelloScene::new();
    hud.fill(
        peniko::Fill::NonZero,
        kurbo::Affine::IDENTITY,
        peniko::Color::WHITE,
        None,
        &kurbo::Rect::new(0., 0., 40., 4.),
    );
    commands.spawn((
        hud,
        UiTargetCamera(camera),
        Node {
            position_type: PositionType::Absolute,
            left: px(20),
            top: px(20),
            width: px(40),
            height: px(4),
            ..default()
        },
    ));
}

// Scenes retain the brush. Keep the underlying Bevy asset alive too.
#[derive(Component)]
struct SourceImage {
    _handle: Handle<Image>,
}

fn rotate(time: Res<Time>, mut spinner: Single<&mut Transform, With<Spinner>>) {
    spinner.rotation = Quat::from_rotation_z(time.elapsed_secs());
}
