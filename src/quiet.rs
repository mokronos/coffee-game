//! News without big words: a row of small icons that pulse when something for them comes in, and short notes next to them that fade.

use std::collections::VecDeque;

use bevy::prelude::*;
use coffee_sim::skills::Which;

use crate::{
    Eye, Mode, Play,
    decorate::is_at_home,
    fx::Scenery,
    hud::Hud,
    player::Player,
    save::Opened,
    ui::{CREAM, GOLD, INK, SHADE, SOFT, Ui, set_text},
};

/// How long a note stays, how long it takes to come and go, and how many there are at once.
const NOTE: f32 = 3.4;
const EASE: f32 = 0.25;
const NOTES: usize = 3;
const PULSE: f32 = 1.5;
const FLIGHT: f32 = 0.75;
const MOTES: usize = 7;
const TILE: f32 = 44.0;

/// The things behind the icons.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Door {
    Pack,
    Notebook,
    Trees,
    Map,
    Furnish,
}

impl Door {
    const ALL: [Self; 5] = [Self::Pack, Self::Notebook, Self::Trees, Self::Map, Self::Furnish];

    fn key(self) -> &'static str {
        match self {
            Self::Pack => "I",
            Self::Notebook => "J",
            Self::Trees => "K",
            Self::Map => "M",
            Self::Furnish => "B",
        }
    }

    fn picture(self, ui: &Ui) -> (ImageNode, Node) {
        match self {
            Self::Pack => ui.icon("pack", 2.0),
            Self::Notebook => ui.icon("notebook", 2.0),
            Self::Trees => ui.tagged("emblem", "tree", 2.0),
            Self::Map => ui.icon("map", 2.0),
            Self::Furnish => ui.icon("hammer", 2.0),
        }
    }
}

/// Everything that waits to be told.
#[derive(Resource, Default)]
pub struct News {
    notes: VecDeque<(String, String)>,
    rung: Vec<(Door, bool)>,
}

impl News {
    /// A few words that fade by themselves, with an icon.
    pub fn note(&mut self, icon: &str, words: impl Into<String>) {
        self.notes.push_back((icon.into(), words.into()));
    }

    pub fn ring(&mut self, door: Door) {
        self.rung.push((door, false));
    }

    /// Sparks fly from the player to the icon.
    fn celebrate(&mut self, door: Door) {
        self.rung.push((door, true));
    }
}

#[derive(Component)]
struct Pulse(f32);
/// How many points wait to be spent.
#[derive(Component)]
struct Badge;
#[derive(Component)]
struct Notes;
#[derive(Component)]
struct Note(f32);
#[derive(Component)]
struct Mote {
    from: Vec2,
    to: Vec2,
    age: f32,
}

/// The levels at the last look. Nothing until a game has begun.
#[derive(Resource, Default)]
struct Levels(Option<Vec<u32>>);

pub fn plugin(app: &mut App) {
    app.init_resource::<News>()
        .init_resource::<Levels>()
        .add_systems(PostStartup, build)
        .add_observer(|_: On<Opened>, mut commands: Commands, mut news: ResMut<News>, mut levels: ResMut<Levels>, old: Query<Entity, Or<(With<Note>, With<Mote>)>>| {
            *news = News::default();
            levels.0 = None;
            old.iter().for_each(|note| commands.entity(note).despawn());
        })
        .add_systems(Update, ((grow, fill).run_if(in_state(Mode::World)), ring, pulse, fly, furnish, badge, tell, fade).chain());
}

fn build(mut commands: Commands, ui: Ui) {
    let row = Node { position_type: PositionType::Absolute, left: px(18), bottom: px(14), column_gap: px(10), ..default() };
    commands.spawn((Hud, row)).with_children(|row| {
        for door in Door::ALL {
            row.spawn((door, Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(4), ..default() })).with_children(|column| {
                let tile = Node { width: px(TILE), height: px(TILE), align_items: AlignItems::Center, justify_content: JustifyContent::Center, border_radius: BorderRadius::all(px(8)), ..default() };
                column.spawn((door, Pulse(PULSE), tile, UiTransform::default(), BackgroundColor(SHADE))).with_children(|tile| {
                    tile.spawn(door.picture(&ui));
                    if door == Door::Trees {
                        let corner = Node { position_type: PositionType::Absolute, right: px(-8), top: px(-9), min_width: px(22), height: px(22), padding: px(5).horizontal(), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(px(11)), ..default() };
                        tile.spawn((Badge, corner, BackgroundColor(GOLD), Visibility::Hidden)).with_child(ui.text("", 20.0, INK));
                    }
                });
                let cap = Node { padding: px(5).horizontal(), border: px(1).all(), border_radius: BorderRadius::all(px(4)), ..default() };
                column.spawn((cap, BorderColor::all(SOFT.with_alpha(0.45)), BackgroundColor(SHADE.with_alpha(0.4)))).with_child(ui.text(door.key(), 15.0, SOFT.with_alpha(0.8)));
            });
        }
    });
    let column = Node { position_type: PositionType::Absolute, left: px(18), bottom: px(96), flex_direction: FlexDirection::ColumnReverse, align_items: AlignItems::Start, row_gap: px(6), ..default() };
    commands.spawn((Hud, Notes, column));
}

/// Notices that a tree has reached another level.
fn grow(play: Res<Play>, mut levels: ResMut<Levels>, mut fx: Scenery) {
    let now: Vec<u32> = Which::all().map(|w| play.skills.level(w).level).collect();
    let before = levels.0.replace(now.clone()).unwrap_or(now.clone());
    for (which, _) in Which::all().zip(before.iter().zip(&now)).filter(|(_, (before, now))| now > before) {
        let icon = match which {
            Which::Great => "wish",
            Which::Of(skill) => skill.icon(),
        };
        fx.news.note(icon, "+1");
        fx.news.celebrate(Door::Trees);
        fx.sounds.play_at("star4", 0.6, 1.0);
    }
}

fn fill(play: Res<Play>, mut news: ResMut<News>, mut last: Local<usize>) {
    let now = play.pack.len() + play.pockets.len();
    if now > *last {
        news.ring(Door::Pack);
    }
    *last = now;
}

fn ring(
    mut commands: Commands,
    mut news: ResMut<News>,
    scale: Res<UiScale>,
    eye: Single<(&Camera, &GlobalTransform), With<Eye>>,
    player: Single<&Player>,
    mut tiles: Query<(&Door, &mut Pulse, &ComputedNode, &UiGlobalTransform)>,
) {
    if news.rung.is_empty() {
        return;
    }
    let from = eye.0.world_to_viewport(eye.1, Vec3::new(player.at.x, 22.0 - player.at.y, 0.0)).ok();
    for (door, sparks) in news.rung.drain(..) {
        let Some((_, mut pulse, node, at)) = tiles.iter_mut().find(|(d, ..)| **d == door) else { continue };
        if sparks {
            pulse.0 = -FLIGHT;
        } else if pulse.0 >= PULSE {
            pulse.0 = 0.0;
        }
        let Some(from) = from.filter(|_| sparks) else { continue };
        for i in 0..MOTES {
            let mote = Mote { from: from / scale.0, to: at.translation * node.inverse_scale_factor(), age: -0.07 * i as f32 };
            let node = Node { position_type: PositionType::Absolute, width: px(7), height: px(7), ..default() };
            commands.spawn((Hud, mote, node, BackgroundColor(GOLD.with_alpha(0.0))));
        }
    }
}

fn pulse(time: Res<Time<Real>>, mut tiles: Query<(&mut Pulse, &mut UiTransform, &mut BackgroundColor)>) {
    for (mut pulse, mut transform, mut back) in &mut tiles {
        if pulse.0 >= PULSE {
            continue;
        }
        pulse.0 = (pulse.0 + time.delta_secs()).min(PULSE);
        let left = 1.0 - pulse.0 / PULSE;
        let wave = if pulse.0 < 0.0 { 0.0 } else { left * (pulse.0 * 9.0).sin().max(0.0) };
        transform.scale = Vec2::splat(1.0 + 0.22 * wave);
        back.0 = SHADE.mix(&GOLD.with_alpha(0.75), 0.8 * wave);
    }
}

fn fly(mut commands: Commands, time: Res<Time<Real>>, mut motes: Query<(Entity, &mut Mote, &mut Node, &mut BackgroundColor)>) {
    for (entity, mut mote, mut node, mut color) in &mut motes {
        mote.age += time.delta_secs();
        let t = mote.age / FLIGHT;
        if t >= 1.0 {
            commands.entity(entity).despawn();
        } else if t > 0.0 {
            let way = t * t * (3.0 - 2.0 * t);
            let at = mote.from.lerp(mote.to, way) - Vec2::Y * 90.0 * (way * std::f32::consts::PI).sin();
            (node.left, node.top) = (px(at.x - 3.5), px(at.y - 3.5));
            color.0 = GOLD.with_alpha((t * 6.0).min(1.0));
        }
    }
}

fn furnish(player: Single<&Player>, mut doors: Query<(&Door, &mut Node), Without<Pulse>>) {
    for (_, mut node) in doors.iter_mut().filter(|(door, _)| **door == Door::Furnish) {
        let display = if is_at_home(player.at) { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
}

fn badge(play: Res<Play>, badge: Single<(&mut Visibility, &Children), With<Badge>>, mut texts: Query<&mut Text>) {
    let points: u32 = Which::all().map(|w| play.skills.points(w)).sum();
    let (mut visibility, children) = badge.into_inner();
    visibility.set_if_neq(if points > 0 { Visibility::Inherited } else { Visibility::Hidden });
    if let Some(mut text) = children.first().and_then(|&child| texts.get_mut(child).ok()) {
        set_text(&mut text, points.to_string());
    }
}

fn tell(mut commands: Commands, ui: Ui, mut news: ResMut<News>, column: Single<(Entity, Option<&Children>), With<Notes>>) {
    let (column, shown) = column.into_inner();
    let shown = shown.map_or(0, |notes| notes.len());
    if news.notes.is_empty() || shown >= NOTES {
        return;
    }
    let (icon, words) = news.notes.pop_front().expect("there is one");
    let node = Node { align_items: AlignItems::Center, column_gap: px(8), padding: UiRect::axes(px(10), px(4)), border_radius: BorderRadius::all(px(8)), ..default() };
    let (picture, size) = ui.icon(&icon, 1.5);
    let note = commands.spawn((Note(0.0), node, BackgroundColor(Color::NONE), children![(picture.with_color(Color::NONE), size), ui.text(words, 22.0, Color::NONE)])).id();
    commands.entity(column).add_child(note);
}

fn fade(mut commands: Commands, time: Res<Time<Real>>, mode: Res<State<Mode>>, mut notes: Query<(Entity, &mut Note, &mut BackgroundColor, &Children)>, mut icons: Query<&mut ImageNode>, mut texts: Query<&mut TextColor>) {
    if **mode != Mode::World {
        return;
    }
    for (entity, mut note, mut back, children) in &mut notes {
        note.0 += time.delta_secs();
        if note.0 > NOTE {
            commands.entity(entity).despawn();
            continue;
        }
        let alpha = (note.0.min(NOTE - note.0) / EASE).clamp(0.0, 1.0);
        back.0 = SHADE.with_alpha(0.62 * alpha);
        for &child in children {
            if let Ok(mut icon) = icons.get_mut(child) {
                icon.color = Color::WHITE.with_alpha(alpha);
            } else if let Ok(mut color) = texts.get_mut(child) {
                color.0 = CREAM.with_alpha(alpha);
            }
        }
    }
}
