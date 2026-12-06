use crate::prelude::*;
use bevy::{
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    prelude::*,
    ui::{ContentSize, NodeMeasure},
};

fn helper_calculate_aabb(svg: &VelloSvg, anchor: &VelloSvgAnchor) -> Aabb {
    let (width, height) = (svg.width, svg.height);
    let half_size = Vec3::new(width / 2.0, height / 2.0, 0.0);
    let (dx, dy) = {
        match anchor {
            VelloSvgAnchor::TopLeft => (half_size.x, -half_size.y),
            VelloSvgAnchor::Left => (half_size.x, 0.0),
            VelloSvgAnchor::BottomLeft => (half_size.x, half_size.y),
            VelloSvgAnchor::Top => (0.0, -half_size.y),
            VelloSvgAnchor::Center => (0.0, 0.0),
            VelloSvgAnchor::Bottom => (0.0, half_size.y),
            VelloSvgAnchor::TopRight => (-half_size.x, -half_size.y),
            VelloSvgAnchor::Right => (-half_size.x, 0.0),
            VelloSvgAnchor::BottomRight => (-half_size.x, half_size.y),
        }
    };
    let adjustment = Vec3::new(dx, dy, 0.0);
    let min = -half_size + adjustment;
    let max = half_size + adjustment;
    Aabb::from_min_max(min, max)
}

pub fn update_svg_2d_aabb_on_asset_load(
    mut asset_events: MessageReader<AssetEvent<VelloSvg>>,
    mut world_svgs: Query<(&mut Aabb, &VelloSvg2d, &VelloSvgAnchor), Without<NoAutoAabb>>,
    svgs: Res<Assets<VelloSvg>>,
) {
    for event in asset_events.read() {
        let id = if let AssetEvent::LoadedWithDependencies { id } = event {
            *id
        } else {
            continue;
        };
        let Some(svg) = svgs.get(id) else {
            // Not yet loaded
            continue;
        };
        for (mut aabb, _, anchor) in world_svgs.iter_mut().filter(|(_, svg, _)| svg.id() == id) {
            let new_aabb = helper_calculate_aabb(svg, anchor);
            *aabb = new_aabb;
        }
    }
}

pub fn update_svg_2d_aabb_on_change(
    mut world_svgs: Query<
        (&mut Aabb, &VelloSvg2d, &VelloSvgAnchor),
        (
            Without<NoAutoAabb>,
            Or<(Added<Aabb>, Changed<VelloSvg2d>, Changed<VelloSvgAnchor>)>,
        ),
    >,
    svgs: Res<Assets<VelloSvg>>,
) {
    for (mut aabb, svg, anchor) in world_svgs.iter_mut() {
        let Some(svg) = svgs.get(&svg.0) else {
            // Not yet loaded
            continue;
        };
        let new_aabb = helper_calculate_aabb(svg, anchor);
        *aabb = new_aabb;
    }
}

pub fn update_ui_svg_content_size_on_change(
    mut text_q: Query<
        (&mut ContentSize, &ComputedNode, &mut UiVelloSvg),
        Or<(Changed<UiVelloSvg>, Changed<ComputedNode>)>,
    >,
    svgs: Res<Assets<VelloSvg>>,
) {
    for (mut content_size, node, svg) in text_q.iter_mut() {
        let Some(svg) = svgs.get(&svg.0) else {
            // Not yet loaded
            continue;
        };

        let size = Vec2::new(svg.width, svg.height) / node.inverse_scale_factor();
        let measure = NodeMeasure::Fixed(bevy::ui::FixedMeasure { size });
        content_size.set(measure);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrations::svg::{SvgIntegrationPlugin, load_svg_from_str};

    #[test]
    fn respects_no_auto_aabb_on_spawn_and_asset_load() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), SvgIntegrationPlugin));
        let svg = load_svg_from_str(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"/>"#,
        )
        .unwrap();
        let handle = app.world_mut().resource_mut::<Assets<VelloSvg>>().add(svg);
        let automatic = app.world_mut().spawn(VelloSvg2d(handle.clone())).id();
        let disabled = app
            .world_mut()
            .spawn((VelloSvg2d(handle.clone()), NoAutoAabb))
            .id();
        let custom = Aabb::from_min_max(Vec3::ZERO, Vec3::splat(4.0));
        let manual = app
            .world_mut()
            .spawn((VelloSvg2d(handle.clone()), NoAutoAabb, custom))
            .id();
        app.update();
        app.world_mut()
            .write_message(AssetEvent::<VelloSvg>::LoadedWithDependencies { id: handle.id() });
        app.update();

        assert!(app.world().get::<Aabb>(disabled).is_none());
        assert_eq!(
            app.world().get::<Aabb>(manual).unwrap().half_extents,
            custom.half_extents
        );
        let expected = Vec3::new(10.0, 5.0, 0.0);
        assert_eq!(
            Vec3::from(app.world().get::<Aabb>(automatic).unwrap().half_extents),
            expected
        );
        app.world_mut().entity_mut(disabled).remove::<NoAutoAabb>();
        app.world_mut().entity_mut(manual).remove::<NoAutoAabb>();
        app.update();
        assert_eq!(
            Vec3::from(app.world().get::<Aabb>(disabled).unwrap().half_extents),
            expected
        );
        assert_eq!(app.world().get::<Aabb>(manual), Some(&custom));

        app.world_mut()
            .entity_mut(manual)
            .insert(VelloSvgAnchor::TopLeft);
        app.update();
        let updated = app.world().get::<Aabb>(manual).unwrap();
        assert_eq!(Vec3::from(updated.half_extents), expected);
        assert_eq!(Vec3::from(updated.center), Vec3::new(10.0, -5.0, 0.0));
    }
}
