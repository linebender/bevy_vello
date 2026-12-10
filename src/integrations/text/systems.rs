use super::{UiTextLayout, WorldTextLayout};
use crate::prelude::*;
use bevy::{
    asset::AssetEvent,
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    prelude::*,
    ui::{ContentSize, NodeMeasure},
};

pub(super) fn update_text_layouts(
    mut events: MessageReader<AssetEvent<VelloFont>>,
    fonts: Res<Assets<VelloFont>>,
    mut world_texts: Query<(Ref<VelloText2d>, &mut WorldTextLayout)>,
    mut ui_texts: Query<(Ref<UiVelloText>, &mut UiTextLayout)>,
) {
    // A newly registered family can also change the fallback glyphs of other fonts.
    let mut fonts_changed = false;
    for event in events.read() {
        fonts_changed |= matches!(
            event,
            AssetEvent::Added { .. } | AssetEvent::Modified { .. } | AssetEvent::Removed { .. }
        );
    }
    for (text, mut layout) in &mut world_texts {
        if text.is_changed() || layout.is_added() || fonts_changed {
            layout.0 = fonts.get(&text.style.font).map(|font| {
                font.layout(&text.value, &text.style, text.text_align, text.max_advance)
                    .into()
            });
        }
    }
    for (text, mut layout) in &mut ui_texts {
        if text.is_changed() || layout.is_added() || fonts_changed {
            layout.0 = fonts.get(&text.style.font).map(|font| {
                font.layout(&text.value, &text.style, text.text_align, text.max_advance)
                    .into()
            });
        }
    }
}

fn calculate_aabb(width: f32, height: f32, text_anchor: &VelloTextAnchor) -> Aabb {
    let half_size = Vec3::new(width / 2.0, height / 2.0, 0.0);
    let (dx, dy) = {
        match text_anchor {
            VelloTextAnchor::TopLeft => (half_size.x, -half_size.y),
            VelloTextAnchor::Left => (half_size.x, 0.0),
            VelloTextAnchor::BottomLeft => (half_size.x, half_size.y),
            VelloTextAnchor::Top => (0.0, -half_size.y),
            VelloTextAnchor::Center => (0.0, 0.0),
            VelloTextAnchor::Bottom => (0.0, half_size.y),
            VelloTextAnchor::TopRight => (-half_size.x, -half_size.y),
            VelloTextAnchor::Right => (-half_size.x, 0.0),
            VelloTextAnchor::BottomRight => (-half_size.x, half_size.y),
        }
    };
    let adjustment = Vec3::new(dx, dy, 0.0);
    let min = -half_size + adjustment;
    let max = half_size + adjustment;
    Aabb::from_min_max(min, max)
}

pub(super) fn update_text_2d_aabb_on_change(
    mut world_texts: Query<
        (&mut Aabb, &WorldTextLayout, &VelloTextAnchor),
        (
            With<VelloText2d>,
            Without<NoAutoAabb>,
            Or<(
                Added<Aabb>,
                Changed<WorldTextLayout>,
                Changed<VelloTextAnchor>,
            )>,
        ),
    >,
) {
    for (mut aabb, layout, anchor) in &mut world_texts {
        if let Some(layout) = &layout.0 {
            *aabb = calculate_aabb(layout.width(), layout.height(), anchor);
        }
    }
}

pub(super) fn update_ui_text_content_size_on_change(
    mut text_q: Query<
        (&mut ContentSize, &ComputedNode, &UiTextLayout),
        (
            With<UiVelloText>,
            Or<(Changed<UiTextLayout>, Changed<ComputedNode>)>,
        ),
    >,
) {
    for (mut content_size, node, layout) in &mut text_q {
        let Some(layout) = &layout.0 else { continue };
        let size = Vec2::new(layout.width(), layout.height()) / node.inverse_scale_factor();
        let measure = NodeMeasure::Fixed(bevy::ui::FixedMeasure { size });
        content_size.set(measure);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn reuses_layout_until_text_or_fonts_change() {
        let mut app = App::new();
        app.init_resource::<Assets<VelloFont>>()
            .add_message::<AssetEvent<VelloFont>>()
            .add_systems(Update, update_text_layouts);
        let font = super::super::font_loader::load_into_font_context(
            include_bytes!("../../../examples/assets/DejaVuSans.ttf").to_vec(),
        );
        let handle = app
            .world_mut()
            .resource_mut::<Assets<VelloFont>>()
            .add(font);
        let style = VelloTextStyle {
            font: handle.clone(),
            ..default()
        };
        let world_label = app
            .world_mut()
            .spawn(VelloText2d {
                value: "Hello".into(),
                style: style.clone(),
                ..default()
            })
            .id();
        let ui_label = app
            .world_mut()
            .spawn(UiVelloText {
                value: "Hello".into(),
                style,
                ..default()
            })
            .id();
        app.update();
        let world_layout = |app: &App| {
            app.world()
                .get::<WorldTextLayout>(world_label)
                .unwrap()
                .0
                .clone()
                .unwrap()
        };
        let ui_layout = |app: &App| {
            app.world()
                .get::<UiTextLayout>(ui_label)
                .unwrap()
                .0
                .clone()
                .unwrap()
        };
        let first_world = world_layout(&app);
        let first_ui = ui_layout(&app);
        app.world_mut()
            .get_mut::<Transform>(world_label)
            .unwrap()
            .translation
            .x += 10.;
        app.world_mut()
            .entity_mut(ui_label)
            .insert(VelloTextAnchor::TopRight);
        app.update();
        assert!(Arc::ptr_eq(&first_world, &world_layout(&app)));
        assert!(Arc::ptr_eq(&first_ui, &ui_layout(&app)));

        app.world_mut()
            .get_mut::<UiVelloText>(ui_label)
            .unwrap()
            .value
            .push('!');
        app.update();
        assert!(ui_layout(&app).width() > first_ui.width());
        app.world_mut()
            .write_message(AssetEvent::<VelloFont>::Modified { id: handle.id() });
        app.update();
        assert!(!Arc::ptr_eq(&first_world, &world_layout(&app)));

        app.world_mut().entity_mut(ui_label).remove::<UiVelloText>();
        assert!(
            app.world()
                .get::<UiTextLayout>(ui_label)
                .unwrap()
                .0
                .is_none()
        );
    }
}
