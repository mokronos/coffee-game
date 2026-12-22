use bevy::prelude::*;
use coffee_sim::recipes::Recipe;

use crate::{
    Mode,
    controls::{Control, Controls, YES},
    paper::card,
    settings::{Settings, TEXT_SPEEDS},
    sound::Sounds,
    ui::{INK, RUST, Ui},
};

pub enum Face {
    Person(usize),
    /// An icon, for things that are explained.
    Thing(String),
}

/// One thing that is said to the player. Insert it and switch to `Mode::Talk`.
#[derive(Resource)]
pub struct Talk {
    pub face: Face,
    pub name: String,
    pub role: String,
    /// Friendship from 0 to 5 for people who live here.
    pub hearts: Option<usize>,
    /// A recipe page that is handed over, and how many pieces of it you have.
    pub page: Option<(&'static Recipe, u8)>,
    pub text: String,
}

/// Text that appears letter by letter, with a little voice.
#[derive(Component)]
pub struct Typed {
    text: String,
    shown: f32,
    /// Which voice, or none for printed notes.
    voice: Option<usize>,
}

impl Typed {
    pub fn new(text: impl Into<String>, voice: Option<usize>) -> Self {
        Self { text: text.into(), shown: 0.0, voice }
    }

    pub fn is_done(&self) -> bool {
        self.shown >= self.text.chars().count() as f32
    }

    pub fn finish(&mut self) {
        self.shown = self.text.chars().count() as f32;
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Talk), open).add_systems(Update, (go_on.run_if(in_state(Mode::Talk)), type_out).chain());
}

fn open(mut commands: Commands, ui: Ui, talk: Res<Talk>, mut sounds: Sounds) {
    let panel = Node {
        position_type: PositionType::Absolute,
        bottom: px(30),
        left: px(260),
        width: px(920),
        min_height: px(196),
        padding: UiRect::axes(px(40), px(30)).with_bottom(px(42)),
        column_gap: px(28),
        align_items: AlignItems::Center,
        ..default()
    };
    let voice = match talk.face {
        Face::Person(index) => Some(index),
        Face::Thing(_) => {
            sounds.play("page");
            None
        }
    };
    if let Some((recipe, pieces)) = talk.page {
        let spot = Node { position_type: PositionType::Absolute, top: px(14), width: percent(100), justify_content: JustifyContent::Center, ..default() };
        commands.spawn((DespawnOnExit(Mode::Talk), spot)).with_children(|spot| card(spot, &ui, recipe, pieces, 4.2));
    }
    commands.spawn((DespawnOnExit(Mode::Talk), ui.frame(true), panel)).with_children(|panel| {
        match &talk.face {
            Face::Person(index) => panel.spawn(ui.face(*index, 5.0)),
            Face::Thing(icon) => panel.spawn(ui.icon(icon, 5.0)),
        };
        panel.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(6), flex_grow: 1.0, flex_basis: px(0), ..default() }).with_children(|column| {
            column.spawn(Node { align_items: AlignItems::Center, column_gap: px(14), ..default() }).with_children(|title| {
                title.spawn(ui.text(&talk.name, 38.0, INK));
                title.spawn(ui.text(&talk.role, 24.0, RUST));
                for i in 0..talk.hearts.map_or(0, |_| 5) {
                    title.spawn(ui.icon(if i < talk.hearts.unwrap_or(0) { "heart" } else { "heart_empty" }, 1.5));
                }
            });
            column.spawn((Typed::new(&talk.text, voice), ui.text("", 32.0, INK)));
        });
        panel.spawn((ui.text("E: continue", 22.0, RUST), Node { position_type: PositionType::Absolute, bottom: px(16), right: px(36), ..default() }));
    });
}

fn go_on(controls: Res<Controls>, mouse: Res<ButtonInput<MouseButton>>, mut line: Single<&mut Typed>, mut next: ResMut<NextState<Mode>>) {
    if !controls.any_just_pressed(YES) && !controls.just_pressed(Control::Back) && !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    if line.is_done() {
        next.set(Mode::World);
    } else {
        line.finish();
    }
}

const VOICES: [&str; 3] = ["talk_low", "talk_mid", "talk_high"];

fn type_out(time: Res<Time<Real>>, settings: Res<Settings>, mut lines: Query<(&mut Typed, &mut Text)>, mut sounds: Sounds, mut blip: Local<f32>) {
    let speed = TEXT_SPEEDS[settings.text_speed.min(TEXT_SPEEDS.len() - 1)].1;
    *blip -= time.delta_secs();
    for (mut line, mut text) in &mut lines {
        if !line.is_done() {
            line.shown += time.delta_secs() * speed;
            if let Some(voice) = line.voice.filter(|_| *blip <= 0.0) {
                *blip = 0.075;
                let pitch = 0.88 + 0.045 * (voice % 7) as f32 + 0.06 * (line.shown * 1.7).sin();
                sounds.play_at(VOICES[voice % 3], 0.6, pitch);
            }
        }
        let end = line.text.char_indices().nth(line.shown as usize).map_or(line.text.len(), |(i, _)| i);
        if text.0.len() != end {
            text.0 = line.text[..end].into();
        }
    }
}
