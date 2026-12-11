#![allow(clippy::type_complexity)]
#![deny(missing_docs)]
//! Render vector scenes in Bevy with Vello. Enable the `svg`, `lottie`, or `text`
//! feature for the corresponding asset integration.
//!
//! Add [`VelloPlugin`] and attach [`VelloView`](prelude::VelloView) to the camera:
//!
//! ```no_run
//! use bevy::prelude::*;
//! use bevy_vello::{VelloPlugin, prelude::*};
//!
//! App::new()
//!     .add_plugins((DefaultPlugins, VelloPlugin::default()))
//!     .add_systems(Startup, |mut commands: Commands| {
//!         commands.spawn((Camera2d, VelloView));
//!         let mut scene = VelloScene2d::new();
//!         scene.fill(
//!             peniko::Fill::NonZero,
//!             kurbo::Affine::IDENTITY,
//!             peniko::Color::WHITE,
//!             None,
//!             &kurbo::Circle::new((0.0, 0.0), 40.0),
//!         );
//!         commands.spawn(scene);
//!     })
//!     .run();
//! ```

mod bounds;
mod plugin;
pub use plugin::VelloPlugin;

#[cfg(feature = "picking")]
mod picking;

pub mod integrations;
pub mod render;

// Re-exports
#[cfg(feature = "text")]
pub use parley;
#[cfg(feature = "lottie")]
pub use velato;
pub use vello_gpu;
mod scene;
pub use scene::Scene;
#[cfg(feature = "svg")]
pub use vello_svg;

/// Common components, settings, and drawing types for adding Vello content to a Bevy app.
pub mod prelude {
    // Vendor re-exports
    pub use crate::{Scene, vello_gpu};
    pub use vello_gpu::{kurbo, peniko};

    pub use crate::{
        integrations::scene::{UiVelloScene, VelloScene2d},
        render::{VelloView, images::VelloImages},
    };

    #[cfg(feature = "lottie")]
    pub use crate::integrations::lottie::{
        LottieExt, LottiePlayer, PlaybackDirection, PlaybackLoopBehavior, PlaybackOptions,
        PlaybackPlayMode, PlayerState, PlayerTransition, Playhead, Theme, UiVelloLottie,
        VelloLottie, VelloLottie2d, VelloLottieAnchor,
    };
    #[cfg(feature = "svg")]
    pub use crate::integrations::svg::{UiVelloSvg, VelloSvg, VelloSvg2d, VelloSvgAnchor};
    #[cfg(feature = "text")]
    pub use crate::integrations::text::{
        UiVelloText, VelloFont, VelloText2d, VelloTextAlign, VelloTextAnchor, VelloTextStyle,
    };
}
