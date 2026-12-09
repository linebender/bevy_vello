use bevy::{
    asset::load_internal_asset,
    camera::visibility::VisibilitySystems,
    core_pipeline::schedule::{Core2d, Core2dSystems},
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems, extract_component::ExtractComponentPlugin,
        renderer::RenderDevice,
    },
    sprite_render::Material2dPlugin,
};

use super::{VelloCanvasSettings, VelloRenderSettings, composite, systems};
use crate::VelloUiStacking;
use crate::render::{
    RT_SHADER_HANDLE, VelloCanvasMaterial, VelloEntityCountData, VelloFrameProfileData,
    VelloRenderer, VelloView, VelloViewQueues, diagnostics::VelloRenderDiagnosticsPlugin,
    extract::VelloExtractStep,
};

#[derive(Default)]
pub struct VelloRenderPlugin {
    pub ui_stacking: VelloUiStacking,

    /// Settings used for the canvas
    pub canvas_settings: VelloCanvasSettings,

    /// Settings used for rendering with Vello
    pub render_settings: VelloRenderSettings,
}

impl Plugin for VelloRenderPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(
            app,
            RT_SHADER_HANDLE,
            "../../shaders/vello_rendertarget.wesl",
            Shader::from_wesl
        );

        load_internal_asset!(
            app,
            composite::OKLAB_SHADER,
            "../../shaders/vello_oklab.wesl",
            Shader::from_wesl
        );

        // Diagnostics
        app.add_plugins(VelloRenderDiagnosticsPlugin);
        app.add_plugins(super::images::VelloImagesPlugin);

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        let prepare_set = match self.ui_stacking {
            VelloUiStacking::VelloOnly => RenderSystems::PrepareBindGroups,
            VelloUiStacking::Interleaved => RenderSystems::Queue,
        };
        render_app
            .insert_resource(self.render_settings.clone())
            .insert_resource(self.canvas_settings.clone())
            .init_resource::<VelloEntityCountData>()
            .init_resource::<VelloFrameProfileData>()
            .init_resource::<VelloViewQueues>()
            .configure_sets(
                ExtractSchedule,
                (
                    VelloExtractStep::ExtractAssets,
                    VelloExtractStep::RunDiagnostics,
                )
                    .chain()
                    .after(VisibilitySystems::CheckVisibility),
            )
            .add_systems(
                Render,
                (systems::sort_render_items, composite::prepare_canvases)
                    .in_set(prepare_set)
                    .run_if(resource_exists::<RenderDevice>),
            )
            .add_systems(
                Core2d,
                (systems::render_frame, composite::composite_canvas)
                    .chain()
                    .after(Core2dSystems::MainPass)
                    .before(Core2dSystems::EarlyPostProcess),
            )
            .add_systems(
                Render,
                systems::render_settings_change_detection.in_set(RenderSystems::Cleanup),
            );

        app.add_plugins(ExtractComponentPlugin::<VelloView>::default());

        app.add_plugins(Material2dPlugin::<VelloCanvasMaterial>::default());
    }

    fn finish(&self, app: &mut App) {
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app.init_resource::<VelloRenderer>();
        if self.ui_stacking == VelloUiStacking::Interleaved {
            super::ui::register(render_app);
        }
    }
}
