use std::sync::Arc;

use bevy::{prelude::*, reflect::TypePath};

/// A parsed Lottie animation that can be shared by world and UI entities.
#[derive(Asset, TypePath, Clone)]
pub struct VelloLottie {
    /// The shared animation data, including layers, frame range, and dimensions.
    pub composition: Arc<velato::Composition>,
    /// The opacity of the rendered composition. A value of 1.0 preserves the original opacity.
    pub alpha: f32,
}
