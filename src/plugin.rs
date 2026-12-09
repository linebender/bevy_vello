use bevy::{camera::visibility::RenderLayers, prelude::*};
use vello::AaConfig;

use crate::render::{VelloCanvasSettings, VelloRenderPlugin, VelloRenderSettings};

/// How Vello UI nodes are composited with native Bevy UI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VelloUiStacking {
    /// Draw Vello nodes in UI stack order on the camera's shared Vello canvas.
    /// Native UI draws over this canvas.
    #[default]
    VelloOnly,
    /// Draw Vello nodes at their positions in Bevy's UI stack. Each run of Vello
    /// draws separated by native draws uses a viewport-sized texture per camera.
    Interleaved,
}

/// Install Vello rendering and the scene and asset integrations enabled by Cargo features.
#[derive(Clone)]
pub struct VelloPlugin {
    /// Only composite Vello into cameras intersecting these render layers.
    pub canvas_render_layers: RenderLayers,

    /// How Vello UI is ordered relative to native Bevy UI.
    pub ui_stacking: VelloUiStacking,

    /// Use CPU instead of GPU
    pub use_cpu: bool,

    /// Which antialiasing strategy to use
    pub antialiasing: AaConfig,
}

impl Default for VelloPlugin {
    fn default() -> Self {
        let default_canvas_settings = VelloCanvasSettings::default();
        let default_render_settings = VelloRenderSettings::default();
        Self {
            canvas_render_layers: default_canvas_settings.render_layers,
            ui_stacking: VelloUiStacking::default(),
            use_cpu: default_render_settings.use_cpu,
            antialiasing: default_render_settings.antialiasing,
        }
    }
}

impl Plugin for VelloPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(VelloRenderPlugin {
            ui_stacking: self.ui_stacking,
            canvas_settings: VelloCanvasSettings {
                render_layers: self.canvas_render_layers.clone(),
            },
            render_settings: VelloRenderSettings {
                use_cpu: self.use_cpu,
                antialiasing: self.antialiasing,
            },
        });
        app.add_plugins(crate::integrations::scene::SceneIntegrationPlugin);
        #[cfg(feature = "svg")]
        app.add_plugins(crate::integrations::svg::SvgIntegrationPlugin);
        #[cfg(feature = "lottie")]
        app.add_plugins(crate::integrations::lottie::LottieIntegrationPlugin);
        #[cfg(feature = "text")]
        app.add_plugins(crate::integrations::text::VelloTextIntegrationPlugin);
    }
}
