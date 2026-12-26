//! The first page of the notebook: everything there is to discover, how much of it has turned up, and where to look for the rest.

use bevy::prelude::*;
use coffee_text::{self as text, tr};
use coffee_sim::{
    almanac::{Atlas, Chapter, Entry, tally},
    material::Material,
};

use crate::{
    Mode, Play,
    fx::Scenery,
    quiet::Door,
    ui::{GOLD, INK, RUST, Ui},
    world::{Map, SpotKind},
};

/// Hints and found names that fit on the page.
const HINTS: usize = 8;
const NAMES: usize = 26;
const BAR: f32 = 96.0;
/// Seconds between two looks at what is new.
const LOOK: f32 = 0.8;

#[derive(Resource, Deref)]
pub struct Guide(Atlas);

/// What was known at the last look. Nothing until a game has begun.
#[derive(Resource, Default)]
struct Known(Option<Vec<Vec<bool>>>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Known>()
        .add_systems(PostStartup, build)
        .add_systems(OnEnter(Mode::Title), |mut known: ResMut<Known>| known.0 = None)
        .add_systems(Update, notice.run_if(in_state(Mode::World)));
}

fn build(mut commands: Commands, map: Res<Map>) {
    let cafe = map.spot(SpotKind::Brew, 0).at();
    let mut atlas = Atlas { places: map.areas.iter().map(|area| (area.name, Map::bearing(cafe, area.rect().center()))).collect(), things: Vec::new() };
    for placed in &map.things {
        let area = map.area(placed.at).map(|area| area.name);
        let i = atlas.things.iter().position(|(thing, _)| *thing == placed.thing).unwrap_or_else(|| {
            atlas.things.push((placed.thing, Vec::new()));
            atlas.things.len() - 1
        });
        let places = &mut atlas.things[i].1;
        places.extend(area.filter(|name| !places.contains(name)));
    }
    commands.insert_resource(Guide(atlas));
}

fn notice(time: Res<Time<Real>>, play: Res<Play>, guide: Res<Guide>, mut known: ResMut<Known>, mut fx: Scenery, mut wait: Local<f32>) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = LOOK;
    let chapters: Vec<(Chapter, Vec<Entry>)> = Chapter::ALL.into_iter().map(|c| (c, play.chapter(c, &guide))).collect();
    let now = chapters.iter().map(|(_, entries)| entries.iter().map(|e| e.found).collect()).collect();
    let Some(before) = known.0.replace(now) else { return };
    for ((chapter, entries), before) in chapters.iter().zip(before) {
        for (entry, _) in entries.iter().zip(before).filter(|(entry, before)| entry.found && !before) {
            let find = Material::ALL.into_iter().find(|m| *chapter == Chapter::Finds && m.name() == entry.name);
            fx.news.note(find.map_or(chapter.icon(), Material::id), &text::capital(&entry.name));
            fx.news.ring(Door::Notebook);
            fx.sounds.play_at("glint", 0.7, 1.0);
        }
    }
}

/// As wide as its parent unless a width is given.
pub fn bar(row: &mut ChildSpawnerCommands, width: Option<f32>, share: f32) {
    let node = |width: Val| Node { width, height: px(10), flex_shrink: 0.0, ..default() };
    row.spawn((node(width.map_or(percent(100), px)), BackgroundColor(INK.with_alpha(0.22)))).with_child((node(percent(100.0 * share)), BackgroundColor(if share >= 1.0 { GOLD } else { Color::srgb(0.42, 0.58, 0.3) })));
}

pub fn page(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play, guide: &Guide, row: usize) {
    let (found, all) = play.discovered(guide);
    let share = found as f32 / all as f32;
    paper.spawn(Node { align_items: AlignItems::Center, column_gap: px(18), margin: px(10).bottom(), ..default() }).with_children(|line| {
        line.spawn(ui.text(format!("{:.0} %", (share * 100.0).floor()), 40.0, INK));
        bar(line, Some(400.0), share);
        line.spawn(ui.text(tr!("found-count", found = found, goal = all), 25.0, RUST));
    });
    paper.spawn(Node { column_gap: px(36), ..default() }).with_children(|spread| {
        spread.spawn(Node { width: px(410), flex_shrink: 0.0, flex_direction: FlexDirection::Column, ..default() }).with_children(|column| {
            for (i, chapter) in Chapter::ALL.into_iter().enumerate() {
                let (found, all) = tally(&play.chapter(chapter, guide));
                ui.row(column, i).insert(Node { align_items: AlignItems::Center, column_gap: px(12), padding: UiRect::axes(px(8), px(3)), ..default() }).with_children(|line| {
                    line.spawn(ui.icon(chapter.icon(), 1.75));
                    line.spawn((Node { flex_grow: 1.0, ..default() }, children![ui.text(chapter.name(), 26.0, INK)]));
                    bar(line, Some(BAR), found as f32 / all as f32);
                    line.spawn((Node { width: px(62), justify_content: JustifyContent::End, ..default() }, children![ui.text(format!("{found}/{all}"), 23.0, RUST)]));
                });
            }
        });
        let chapter = Chapter::ALL[row.min(Chapter::ALL.len() - 1)];
        let entries = play.chapter(chapter, guide);
        spread.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), row_gap: px(7), ..default() }).with_children(|side| {
            side.spawn(ui.text(chapter.name(), 34.0, INK));
            side.spawn(ui.text(chapter.about(), 23.0, RUST));
            let (known, open): (Vec<&Entry>, Vec<&Entry>) = entries.iter().partition(|e| e.found);
            if !known.is_empty() {
                let names = known.iter().take(NAMES).map(|e| text::capital(&e.name)).collect::<Vec<_>>().join(",  ");
                let names = if known.len() > NAMES { tr!("found-more", names = names, count = known.len() - NAMES) } else { names };
                side.spawn((ui.text(names, 21.0, Color::srgb(0.24, 0.42, 0.22)), Node { margin: px(4).vertical(), ..default() }));
            }
            // Many things share a hint, and it is enough to read it once.
            let mut hints: Vec<(&str, usize)> = Vec::new();
            for entry in &open {
                match hints.iter_mut().find(|(hint, _)| *hint == entry.hint) {
                    Some(same) => same.1 += 1,
                    None => hints.push((&entry.hint, 1)),
                }
            }
            for &(hint, times) in hints.iter().take(HINTS) {
                side.spawn(Node { column_gap: px(12), align_items: AlignItems::Start, ..default() }).with_children(|line| {
                    line.spawn(ui.text("?", 25.0, RUST));
                    let words = if times > 1 { format!("{hint} ({times})") } else { hint.into() };
                    line.spawn((ui.text(words, 23.0, INK), Node { flex_grow: 1.0, flex_basis: px(0), ..default() }));
                });
            }
            let more: usize = hints.iter().skip(HINTS).map(|(_, times)| times).sum();
            let last = match (open.len(), more) {
                (0, _) => tr!("found-all").to_string(),
                (_, 0) => return,
                (_, n) => tr!("hints-more", count = n),
            };
            side.spawn(ui.text(last, 23.0, RUST));
        });
    });
}
