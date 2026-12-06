use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    core_pipeline::tonemapping::Tonemapping,
    prelude::*,
};
use bevy_vello::prelude::*;

const FAR: usize = 1;
const NEAR: usize = 2;

pub fn layers() -> RenderLayers {
    RenderLayers::layer(FAR).with(NEAR)
}

#[derive(Component)]
pub struct Cube;

pub fn cube_rotation(angle: f32) -> Quat {
    Quat::from_rotation_x(0.4) * Quat::from_rotation_y(angle)
}

/// Spawn the two Vello views and the 3D scene on one target. Returns the front camera.
pub fn spawn(world: &mut World, target: RenderTarget) -> Entity {
    let [_, front_camera] = [
        (FAR, -1, -64., peniko::Color::from_rgb8(68, 179, 184)),
        (NEAR, 1, 64., peniko::Color::from_rgb8(255, 183, 86)),
    ]
    .map(|(layer, order, height, color)| {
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
        world.spawn((scene, RenderLayers::layer(layer)));
        world
            .spawn((
                VelloView,
                target.clone(),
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
            ))
            .id()
    });

    // The middle camera draws the cube on the default render layer.
    world.spawn((
        Camera3d::default(),
        target,
        Tonemapping::None,
        Camera {
            clear_color: ClearColorConfig::None,
            ..default()
        },
        Transform::from_xyz(0., 0., 8.).looking_at(Vec3::ZERO, Vec3::Y),
        Msaa::Off,
    ));
    let mesh = world
        .resource_mut::<Assets<Mesh>>()
        .add(Cuboid::from_length(1.7));
    let material = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(Color::srgb_u8(129, 151, 246));
    world.spawn((
        Cube,
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_rotation(cube_rotation(0.6)),
    ));
    world.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(-3., 5., 6.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    front_camera
}
