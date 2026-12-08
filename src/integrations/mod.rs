//! Integrations for supported file types. Some are included by cargo feature.
//!
//! # Cargo features
//! - `svg` - Enables SVG loading and rendering
//! - `lottie` - Enable Lottie (JSON) loading and rendering
//! - `text` - Enable text loading and rendering

/// Render Vello scenes in world space or Bevy UI.
pub mod scene;

/// Load SVG artwork and render it in world space or Bevy UI.
#[cfg(feature = "svg")]
pub mod svg;

/// Load and play Lottie animations in world space or Bevy UI.
#[cfg(feature = "lottie")]
pub mod lottie;

#[cfg(feature = "text")]
pub mod text;

mod error;
pub use error::VectorLoaderError;
