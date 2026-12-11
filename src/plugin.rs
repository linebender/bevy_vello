use bevy::{camera::visibility::RenderLayers, prelude::*};

use crate::render::{VelloCanvasSettings, VelloRenderPlugin};

/// Install Vello rendering and the scene and asset integrations enabled by Cargo features.
#[derive(Clone)]
pub struct VelloPlugin {
    /// Only composite Vello into cameras intersecting these render layers.
    pub canvas_render_layers: RenderLayers,
}

impl Default for VelloPlugin {
    fn default() -> Self {
        let default_canvas_settings = VelloCanvasSettings::default();

        Self {
            canvas_render_layers: default_canvas_settings.render_layers,
        }
    }
}

impl Plugin for VelloPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(VelloRenderPlugin {
            canvas_settings: VelloCanvasSettings {
                render_layers: self.canvas_render_layers.clone(),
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
