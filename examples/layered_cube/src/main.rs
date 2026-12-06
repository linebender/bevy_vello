//! Two Vello views each draw half an orbit into their own texture. Camera order
//! composites the far arc, the rotating Bevy mesh, and the near arc in sequence.
use bevy::prelude::*;
use bevy_vello::VelloPlugin;
use layered_cube::{Cube, cube_rotation};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            VelloPlugin {
                canvas_render_layers: layered_cube::layers(),
                ..default()
            },
        ))
        .add_systems(Startup, |world: &mut World| {
            layered_cube::spawn(world, default());
        })
        .add_systems(Update, rotate)
        .run();
}

fn rotate(time: Res<Time>, mut cube: Single<&mut Transform, With<Cube>>) {
    cube.rotation = cube_rotation(time.elapsed_secs() * 0.7);
}
