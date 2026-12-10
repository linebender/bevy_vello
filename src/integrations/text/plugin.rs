use crate::bounds::insert_missing_aabbs;
use bevy::{
    prelude::*,
    render::{Render, RenderApp, RenderSystems, render_asset::RenderAssetPlugin},
};

use super::{VelloFont, VelloText2d, font_loader::VelloFontLoader, render};
use crate::{integrations::text::systems, render::extract::VelloExtractStep};

pub struct VelloTextIntegrationPlugin;

impl Plugin for VelloTextIntegrationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            crate::render::extract::include_unculled::<VelloText2d>
                .after(bevy::camera::visibility::VisibilitySystems::CheckVisibility),
        );
        #[cfg(feature = "picking")]
        app.add_plugins(crate::picking::WorldPickingPlugin::<VelloText2d>::default());

        app.init_asset::<VelloFont>()
            .init_asset_loader::<VelloFontLoader>()
            .add_plugins(RenderAssetPlugin::<VelloFont>::default())
            .add_systems(
                PostUpdate,
                (
                    systems::update_text_layouts
                        .before(bevy::ui::UiSystems::Content)
                        .before(bevy::camera::visibility::VisibilitySystems::CalculateBounds),
                    (
                        insert_missing_aabbs::<VelloText2d>,
                        systems::update_text_2d_aabb_on_change,
                    )
                        .chain()
                        .in_set(bevy::camera::visibility::VisibilitySystems::CalculateBounds),
                    systems::update_ui_text_content_size_on_change
                        .in_set(bevy::ui::UiSystems::Content),
                ),
            );

        #[cfg(feature = "default_font")]
        {
            let mut fonts = app
                .world_mut()
                .get_resource_mut::<Assets<VelloFont>>()
                .unwrap();

            let _ = fonts.insert(
                Handle::default().id(),
                super::font_loader::load_into_font_context(bevy::text::DEFAULT_FONT_DATA.to_vec()),
            );
        }

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .add_systems(
                ExtractSchedule,
                (render::extract_ui_text, render::extract_world_text)
                    .in_set(VelloExtractStep::ExtractAssets),
            )
            .add_systems(
                Render,
                render::prepare_text_affines.in_set(RenderSystems::PrepareResources),
            );
    }
}
