//! Integrations for supported file types. Some are included by cargo feature.
//!
//! # Cargo features
//! - `svg` - Enables SVG loading and rendering
//! - `lottie` - Enable Lottie (JSON) loading and rendering
//! - `text` - Enable text loading and rendering

pub mod scene;

#[cfg(feature = "svg")]
pub mod svg;

#[cfg(feature = "lottie")]
pub mod lottie;

#[cfg(feature = "text")]
pub mod text;

mod error;
pub use error::VectorLoaderError;

use bevy::{
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    prelude::*,
};

fn insert_missing_aabbs<T: Component>(
    mut commands: Commands,
    entities: Query<Entity, (With<T>, Without<Aabb>, Without<NoAutoAabb>)>,
) {
    for entity in &entities {
        commands.entity(entity).insert(Aabb::default());
    }
}
