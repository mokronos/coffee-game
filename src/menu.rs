//! The market list and the night.

use bevy::prelude::*;
use coffee_sim::game::{Upgrade, Ware};

use crate::{
    Mode, Play,
    save::Save,
    ui::{CREAM, GOLD, INK, SOFT, Ui, seed_icon},
};

const VISIBLE_ROWS: usize = 9;

#[derive(Resource, Default)]
struct Cursor {
    row: usize,
    note: &'static str,
}

#[derive(Component)]
struct List;
#[derive(Component)]
struct Curtain(f32);

pub fn plugin(app: &mut App) {
    app.init_resource::<Cursor>()
        .add_systems(OnEnter(Mode::Market), open_market)
        .add_systems(Update, (browse, list).chain().run_if(in_state(Mode::Market)))
        .add_systems(OnEnter(Mode::Night), fall_asleep)
        .add_systems(Update, dream.run_if(in_state(Mode::Night)));
}

fn open_market(mut commands: Commands, ui: Ui, mut cursor: ResMut<Cursor>) {
    *cursor = Cursor { row: 0, note: "Fresh seeds, cold milk, bad puns! What will it be?" };
    let panel = Node {
        position_type: PositionType::Absolute,
        left: px(330),
        top: px(70),
        width: px(780),
        height: px(670),
        padding: UiRect::axes(px(44), px(36)),
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        ..default()
    };
    commands.spawn((DespawnOnExit(Mode::Market), List, ui.frame(false), panel));
}

fn browse(keys: Res<ButtonInput<KeyCode>>, mut cursor: ResMut<Cursor>, mut play: ResMut<Play>, mut next: ResMut<NextState<Mode>>) {
    let wares = play.wares();
    if keys.any_just_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
        cursor.row = (cursor.row + 1) % wares.len();
    }
    if keys.any_just_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
        cursor.row = (cursor.row + wares.len() - 1) % wares.len();
    }
    if keys.any_just_pressed([KeyCode::KeyE, KeyCode::Enter, KeyCode::Space]) {
        let ware = wares[cursor.row];
        cursor.note = match (play.buy(ware), ware) {
            (false, _) => "Not quite enough coins, friend. I'll keep it warm for you.",
            (true, Ware::Milk) => "Straight from the cow. Say thanks to the cow.",
            (true, Ware::Seed(_)) => "Water it every day and it'll be ripe in four.",
            (true, Ware::Upgrade(_)) => "Ooh, the good stuff! It'll be there before you are.",
        };
        cursor.row = cursor.row.min(play.wares().len() - 1);
    }
    if keys.any_just_pressed([KeyCode::Escape, KeyCode::Tab, KeyCode::Backspace]) {
        next.set(Mode::World);
    }
}

fn list(mut commands: Commands, ui: Ui, cursor: Res<Cursor>, play: Res<Play>, panel: Single<Entity, With<List>>) {
    if !cursor.is_changed() && !play.is_changed() {
        return;
    }
    let wares = play.wares();
    let first = cursor.row.saturating_sub(VISIBLE_ROWS - 2).min(wares.len().saturating_sub(VISIBLE_ROWS));
    commands.entity(*panel).despawn_children().with_children(|panel| {
        panel.spawn(Node { align_items: AlignItems::Center, column_gap: px(18), margin: px(10).bottom(), ..default() }).with_children(|head| {
            head.spawn(ui.face(6, 3.0));
            head.spawn(Node { flex_direction: FlexDirection::Column, width: px(460), ..default() }).with_children(|column| {
                column.spawn(ui.text("Basil's market stall", 34.0, CREAM));
                column.spawn(ui.text(cursor.note, 24.0, SOFT));
            });
            head.spawn(ui.icon("coin", 2.0));
            head.spawn(ui.text(play.coins.to_string(), 34.0, GOLD));
        });
        for (i, ware) in wares.iter().enumerate().skip(first).take(VISIBLE_ROWS) {
            let selected = i == cursor.row;
            let (icon, name, about) = describe(*ware);
            let color = if play.coins < ware.price() { SOFT } else { CREAM };
            let row = Node { align_items: AlignItems::Center, column_gap: px(14), padding: UiRect::axes(px(12), px(5)), ..default() };
            let shade = if selected { Color::srgba_u8(0xff, 0xe5, 0x8a, 0x30) } else { Color::NONE };
            panel.spawn((row, BackgroundColor(shade))).with_children(|row| {
                row.spawn(ui.icon(&icon, 2.0));
                row.spawn((Node { width: px(230), ..default() }, children![ui.text(name, 27.0, color)]));
                row.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..default() }, children![ui.text(about, 21.0, SOFT)]));
                row.spawn(ui.text(ware.price().to_string(), 28.0, if selected { GOLD } else { color }));
            });
        }
        panel.spawn(Node { flex_grow: 1.0, ..default() });
        panel.spawn(ui.text("W/S: choose    E: buy    Esc: leave", 22.0, SOFT));
    });
}

fn describe(ware: Ware) -> (String, String, String) {
    match ware {
        Ware::Milk => ("milk".into(), "Milk".into(), "One latte's worth.".into()),
        Ware::Seed(v) => (seed_icon(v), format!("{} seed", v.name()), v.notes().into()),
        Ware::Upgrade(u) => {
            let icon = match u {
                Upgrade::WideCan | Upgrade::Sprinkler => "drop",
                Upgrade::SecondRow | Upgrade::ThirdRow => "bag",
                _ => "gear",
            };
            (icon.into(), u.name().into(), u.about().into())
        }
    }
}

fn fall_asleep(mut commands: Commands, ui: Ui, play: Res<Play>) {
    let today = play.today;
    let words = match today.cups {
        0 => "A quiet day. Those count too.",
        1..=3 => "A few cups, a few smiles.",
        4..=8 => "The terrace was full of voices today.",
        _ => "The whole valley smelled of coffee.",
    };
    let cover = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(12),
        ..default()
    };
    commands.spawn((DespawnOnExit(Mode::Night), Curtain(0.0), cover, BackgroundColor(INK.with_alpha(0.0)), GlobalZIndex(10))).with_children(|night| {
        night.spawn(ui.icon("moon", 4.0));
        night.spawn(ui.text(format!("End of day {}", play.day), 52.0, CREAM));
        night.spawn(ui.text(words, 30.0, SOFT));
        night.spawn(ui.text(format!("{} {} served     {} coins earned     {} in tips", today.cups, if today.cups == 1 { "cup" } else { "cups" }, today.earned, today.tips), 32.0, GOLD));
        night.spawn(ui.text("E: wake up", 24.0, SOFT));
    });
}

fn dream(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    curtain: Single<(&mut Curtain, &mut BackgroundColor)>,
    mut play: ResMut<Play>,
    mut save: MessageWriter<Save>,
    mut next: ResMut<NextState<Mode>>,
) {
    let (mut curtain, mut color) = curtain.into_inner();
    curtain.0 += time.delta_secs();
    color.0.set_alpha((curtain.0 * 1.6).min(0.96));
    if curtain.0 > 0.7 && keys.any_just_pressed([KeyCode::KeyE, KeyCode::Space, KeyCode::Enter]) {
        play.sleep();
        save.write(Save);
        next.set(Mode::World);
    }
}
