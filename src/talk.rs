use bevy::prelude::*;

use crate::{
    Mode,
    ui::{CREAM, INK, SOFT, Ui},
};

const LETTERS_PER_SECOND: f32 = 55.0;

/// One thing someone says to the player. Insert it and switch to `Mode::Talk`.
#[derive(Resource)]
pub struct Talk {
    pub face: usize,
    pub name: &'static str,
    pub role: &'static str,
    /// Friendship from 0 to 5 for people who live here.
    pub hearts: Option<usize>,
    pub text: String,
}

#[derive(Component, Default)]
struct Line(f32);

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Talk), open).add_systems(Update, speak.run_if(in_state(Mode::Talk)));
}

fn open(mut commands: Commands, ui: Ui, talk: Res<Talk>) {
    let panel = Node {
        position_type: PositionType::Absolute,
        bottom: px(30),
        left: px(260),
        width: px(920),
        min_height: px(196),
        padding: UiRect::axes(px(40), px(30)),
        column_gap: px(28),
        align_items: AlignItems::Center,
        ..default()
    };
    commands.spawn((DespawnOnExit(Mode::Talk), ui.frame(true), panel)).with_children(|panel| {
        panel.spawn(ui.face(talk.face, 5.0));
        panel.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(6), flex_grow: 1.0, flex_basis: px(0), ..default() }).with_children(|column| {
            column.spawn(Node { align_items: AlignItems::Center, column_gap: px(14), ..default() }).with_children(|title| {
                title.spawn(ui.text(talk.name, 38.0, INK));
                title.spawn(ui.text(talk.role, 24.0, Color::srgb_u8(0x96, 0x57, 0x3a)));
                for i in 0..talk.hearts.map_or(0, |_| 5) {
                    title.spawn(ui.icon(if i < talk.hearts.unwrap_or(0) { "heart" } else { "heart_empty" }, 1.5));
                }
            });
            column.spawn((Line::default(), ui.text("", 32.0, INK)));
        });
    });
    commands.spawn((
        DespawnOnExit(Mode::Talk),
        Node { position_type: PositionType::Absolute, bottom: px(6), right: px(280), ..default() },
        children![ui.text("E: continue", 22.0, CREAM)],
        BackgroundColor(SOFT.with_alpha(0.0)),
    ));
}

fn speak(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    talk: Res<Talk>,
    line: Single<(&mut Line, &mut Text)>,
    mut next: ResMut<NextState<Mode>>,
) {
    let (mut line, mut text) = line.into_inner();
    let length = talk.text.chars().count();
    let go_on = keys.any_just_pressed([KeyCode::KeyE, KeyCode::Space, KeyCode::Enter, KeyCode::Escape]) || mouse.just_pressed(MouseButton::Left);
    let done = line.0 >= length as f32;
    line.0 += time.delta_secs() * LETTERS_PER_SECOND;
    if go_on && done {
        next.set(Mode::World);
    } else if go_on {
        line.0 = length as f32;
    }
    let shown: String = talk.text.chars().take(line.0 as usize).collect();
    if text.0 != shown {
        text.0 = shown;
    }
}
