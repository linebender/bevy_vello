//! Two Vello views each draw half an orbit into their own texture. Camera order
//! composites the far arc, the rotating Bevy mesh, and the near arc in sequence.
use bevy::{camera::visibility::RenderLayers, core_pipeline::tonemapping::Tonemapping, prelude::*};
use bevy_vello::{VelloPlugin, prelude::*};

const FAR: usize = 1;
const NEAR: usize = 2;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            VelloPlugin {
                canvas_render_layers: RenderLayers::layer(FAR).with(NEAR),
                ..default()
            },
        ))
        .add_systems(Startup, setup)
        .add_systems(Update, rotate)
        .run();
}

#[derive(Component)]
struct Cube;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (layer, order, height, color) in [
        (FAR, -1, -64., peniko::Color::from_rgb8(68, 179, 184)),
        (NEAR, 1, 64., peniko::Color::from_rgb8(255, 183, 86)),
    ] {
        let mut arc = kurbo::BezPath::new();
        arc.move_to((-220., 0.));
        arc.curve_to((-220., height), (220., height), (220., 0.));
        let mut scene = VelloScene2d::new();
        scene.stroke(
            &kurbo::Stroke::new(9.),
            kurbo::Affine::rotate(-0.16),
            color,
            None,
            &arc,
        );
        commands.spawn((scene, RenderLayers::layer(layer)));
        commands.spawn((
            VelloView,
            Camera {
                order,
                clear_color: if layer == FAR {
                    ClearColorConfig::Custom(Color::srgb_u8(20, 27, 43))
                } else {
                    ClearColorConfig::None
                },
                ..default()
            },
            RenderLayers::layer(layer),
            Msaa::Off,
        ));
    }

    // The middle camera draws the cube on the default render layer.
    commands.spawn((
        Camera3d::default(),
        Tonemapping::None,
        Camera {
            clear_color: ClearColorConfig::None,
            ..default()
        },
        Transform::from_xyz(0., 0., 8.).looking_at(Vec3::ZERO, Vec3::Y),
        Msaa::Off,
    ));
    commands.spawn((
        Cube,
        Mesh3d(meshes.add(Cuboid::from_length(1.7))),
        MeshMaterial3d(materials.add(Color::srgb_u8(129, 151, 246))),
    ));
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(-3., 5., 6.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn rotate(time: Res<Time>, mut cube: Single<&mut Transform, With<Cube>>) {
    cube.rotation = Quat::from_rotation_x(0.4) * Quat::from_rotation_y(time.elapsed_secs() * 0.7);
}
