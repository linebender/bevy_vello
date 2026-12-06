use super::{UiVelloScene, VelloScene2d, render};
use crate::bounds::insert_missing_aabbs;
use crate::render::extract::VelloExtractStep;
use bevy::{
    prelude::*,
    render::{Render, RenderApp, RenderSystems},
};

pub struct SceneIntegrationPlugin;

impl Plugin for SceneIntegrationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            crate::render::extract::include_unculled::<VelloScene2d>
                .after(bevy::camera::visibility::VisibilitySystems::CheckVisibility),
        );
        #[cfg(feature = "picking")]
        app.add_plugins(crate::picking::WorldPickingPlugin::<VelloScene2d>::default());

        app.add_systems(
            PostUpdate,
            (
                insert_missing_aabbs::<VelloScene2d>,
                insert_missing_aabbs::<UiVelloScene>,
            )
                .in_set(bevy::camera::visibility::VisibilitySystems::CalculateBounds),
        );

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
            .add_systems(
                ExtractSchedule,
                (render::extract_world_scenes, render::extract_ui_scenes)
                    .in_set(VelloExtractStep::ExtractAssets),
            )
            .add_systems(
                Render,
                render::prepare_scene_affines.in_set(RenderSystems::PrepareResources),
            );
    }
}
