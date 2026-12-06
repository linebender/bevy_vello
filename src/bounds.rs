use bevy::{
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    prelude::*,
};

pub(crate) fn insert_missing_aabbs<T: Component>(
    mut commands: Commands,
    entities: Query<Entity, (With<T>, Without<Aabb>, Without<NoAutoAabb>)>,
) {
    for entity in &entities {
        commands.entity(entity).insert(Aabb::default());
    }
}
