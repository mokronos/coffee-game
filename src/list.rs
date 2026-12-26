//! Menus made of rows. Keys or the mouse move the choice; E, Enter, Space or a click take it.

use std::ops::Range;

use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
    ui::UiGlobalTransform,
};

use crate::{
    controls::{self, Control, Controls, YES},
    sound::Sounds,
    ui::PICKED,
};

/// The menu on screen. There is never more than one.
#[derive(Resource, Default, Clone, Copy, PartialEq)]
pub struct List {
    pub row: usize,
    len: usize,
    chosen: bool,
}

#[derive(Component)]
pub struct ListRow(pub usize);

impl List {
    pub fn new(len: usize) -> Self {
        Self { row: 0, len, chosen: false }
    }

    pub fn resize(&mut self, len: usize) {
        self.len = len;
        self.row = self.row.min(len.saturating_sub(1));
    }

    /// The row that was taken in this frame.
    pub fn chosen(&self) -> Option<usize> {
        self.chosen.then_some(self.row)
    }

    /// The rows to draw when only some fit.
    pub fn window(&self, visible: usize) -> Range<usize> {
        let first = self.row.saturating_sub(visible.saturating_sub(2)).min(self.len.saturating_sub(visible));
        first..(first + visible).min(self.len)
    }
}

/// Friends take things out of a list while somebody looks at it.
pub fn fit(list: &mut ResMut<List>, len: usize) {
    if list.len != len {
        list.resize(len);
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<List>().add_systems(PreUpdate, steer.after(controls::read)).add_systems(PostUpdate, highlight);
}

/// Whether the mouse is over a part of the interface.
pub fn is_under(window: &Window, node: &ComputedNode, transform: &UiGlobalTransform) -> bool {
    window.physical_cursor_position().is_some_and(|cursor| node.contains_point(*transform, cursor))
}

pub fn steer(
    controls: Res<Controls>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    window: Single<&Window>,
    rows: Query<(&ListRow, &ComputedNode, &UiGlobalTransform)>,
    mut list: ResMut<List>,
    mut sounds: Sounds,
) {
    let mut new = List { chosen: false, ..*list };
    if !rows.is_empty() && list.len > 0 {
        let down = controls.just_pressed(Control::Down) || scroll.delta.y < 0.0;
        let up = controls.just_pressed(Control::Up) || scroll.delta.y > 0.0;
        // Keys go round, the wheel stops at the ends.
        if down && (scroll.delta.y == 0.0 || new.row + 1 < new.len) {
            new.row = (new.row + 1) % new.len;
        } else if up && (scroll.delta.y == 0.0 || new.row > 0) {
            new.row = (new.row + new.len - 1) % new.len;
        }
        let click = mouse.just_pressed(MouseButton::Left);
        if motion.delta != Vec2::ZERO || click {
            let pointed = rows.iter().find(|(_, node, transform)| is_under(&window, node, transform));
            if let Some((row, ..)) = pointed {
                new.row = row.0;
                new.chosen = click;
            }
        }
        new.chosen |= controls.any_just_pressed(YES);
        if new.row != list.row {
            sounds.play("ui_move");
        }
    }
    list.set_if_neq(new);
}

fn highlight(list: Res<List>, mut rows: Query<(&ListRow, &mut BackgroundColor)>) {
    for (row, mut color) in &mut rows {
        color.set_if_neq(BackgroundColor(if row.0 == list.row { PICKED } else { Color::NONE }));
    }
}
