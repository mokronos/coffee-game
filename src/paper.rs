//! Recipe pages: written, drawn or torn. The same page hangs at the bench and lies in the notebook.

use bevy::prelude::*;
use coffee_sim::recipes::{Page, Recipe};

use crate::ui::{INK, RUST, Ui};

/// Where the free paper lies on the card, in its own pixels.
const INNER: Rect = Rect { min: Vec2::new(11.0, 17.0), max: Vec2::new(89.0, 119.0) };

pub fn card(parent: &mut ChildSpawnerCommands, ui: &Ui, recipe: &Recipe, pieces: u8, scale: f32) {
    let torn = recipe.pieces() > 1;
    let look = if torn { 2 } else { matches!(recipe.page, Page::Words) as usize * (recipe.icon.len() % 2) };
    parent.spawn(ui.picture("recipe_card", look, scale)).with_children(|card| {
        let paper = Node {
            position_type: PositionType::Absolute,
            left: px(INNER.min.x * scale),
            top: px(INNER.min.y * scale),
            width: px(INNER.width() * scale),
            height: px(INNER.height() * scale),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(1.2 * scale),
            ..default()
        };
        card.spawn(paper).with_children(|paper| {
            paper.spawn((ui.text(recipe.name(), 8.4 * scale, RUST), TextLayout::justify(Justify::Center)));
            match recipe.page {
                Page::Words => {
                    let words = recipe.words();
                    let parts: Vec<&str> = words.split(" | ").collect();
                    let shown: Vec<&str> = parts.iter().enumerate().map(|(i, part)| if torn && i as u8 >= pieces { "- - - - -" } else { part }).collect();
                    paper.spawn((ui.text(shown.join("\n\n"), 5.7 * scale, INK), Node { width: percent(100), ..default() }));
                }
                Page::Drawing(rows) => {
                    for &(icon, count) in rows {
                        paper.spawn(Node { column_gap: px(scale), flex_grow: 1.0, align_items: AlignItems::Center, ..default() }).with_children(|row| {
                            (0..count).for_each(|_| _ = row.spawn(ui.icon(icon, scale)));
                        });
                    }
                }
            }
        });
    });
}
