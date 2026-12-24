//! Furnishing the cafe: take things from the store room, move them, change their colour.

use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*, window::PrimaryWindow};
use coffee_text::tr;
use coffee_sim::decor::{self, COLORS, GROUNDS, Misfit, Piece};

use crate::{
    Eye, Mode, Play,
    controls::{Control, Controls},
    fx::{Fx, Puff},
    games::portrait,
    guests::Guest,
    player::{Focus, Player},
    ui::{CREAM, GOLD, SOFT, Ui},
    world::{BUBBLE_LAYER, Furniture, Map, SpotKind, block, piece_sprite, place},
};

/// Whether somebody stands close enough to the cafe to change it.
pub fn is_at_home(at: Vec2) -> bool {
    let (x0, y0, x1, y1) = GROUNDS;
    Rect::new(x0 as f32, y0 as f32, x1 as f32, y1 as f32).inflate(30.0).contains(at)
}

const STEP: f32 = 8.0;
const GOOD: Color = Color::srgb(0.75, 1.0, 0.75);
const BAD: Color = Color::srgb(1.0, 0.45, 0.42);

/// What the player holds, and where it goes when they change their mind.
struct Held {
    piece: Piece,
    from: Option<Piece>,
}

#[derive(Resource, Default)]
struct Decorating {
    cursor: Vec2,
    held: Option<Held>,
    /// Which piece of the store room comes next.
    next: usize,
    verdict: Option<Refusal>,
    /// Something has changed since it was last drawn and judged.
    fresh: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Refusal {
    Misfit(Misfit),
    Person,
}

#[derive(Component)]
struct Ghost;
#[derive(Component)]
struct Hand;
#[derive(Component)]
struct Note;

pub fn plugin(app: &mut App) {
    app.init_resource::<Decorating>()
        .add_systems(OnEnter(Mode::Decorate), open)
        .add_systems(Update, (aim, handle, draw).chain().run_if(in_state(Mode::Decorate)))
        .add_systems(OnExit(Mode::Decorate), close);
}

fn open(mut commands: Commands, ui: Ui, player: Single<&Player>, mut state: ResMut<Decorating>) {
    *state = Decorating { cursor: snap(player.at), fresh: true, ..default() };
    commands.spawn((DespawnOnExit(Mode::Decorate), Hand, ui.sheets.looping("marker", "bob"), Transform::default()));
    let bottom = Node { position_type: PositionType::Absolute, bottom: px(20), left: px(220), width: px(1000), min_height: px(130), padding: UiRect::axes(px(36), px(24)), align_items: AlignItems::Center, column_gap: px(24), ..default() };
    commands.spawn((DespawnOnExit(Mode::Decorate), ui.frame(false), bottom, Note));
}

fn snap(at: Vec2) -> Vec2 {
    let (x0, y0, x1, y1) = GROUNDS;
    (at / STEP).round().clamp(Vec2::new(x0 as f32, y0 as f32) / STEP, Vec2::new(x1 as f32, y1 as f32) / STEP) * STEP
}

fn aim(
    controls: Res<Controls>,
    motion: Res<AccumulatedMouseMotion>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Eye>>,
    time: Res<Time>,
    mut state: ResMut<Decorating>,
    mut focus: ResMut<Focus>,
    mut wait: Local<f32>,
) {
    let axis = |neg, pos| controls.pressed(pos) as i8 as f32 - controls.pressed(neg) as i8 as f32;
    let keys = Vec2::new(axis(Control::Left, Control::Right), axis(Control::Up, Control::Down));
    let tapped = controls.any_just_pressed([Control::Left, Control::Right, Control::Up, Control::Down]);
    let mut to = state.cursor;
    *wait -= time.delta_secs();
    if tapped {
        *wait = 0.22;
        to += keys * STEP;
    } else if keys != Vec2::ZERO && *wait <= 0.0 {
        *wait = 0.05;
        to += keys * STEP;
    }
    let (camera, view) = *camera;
    let pointed = window.cursor_position().and_then(|c| camera.viewport_to_world_2d(view, c).ok());
    if motion.delta != Vec2::ZERO
        && let Some(world) = pointed
    {
        to = Vec2::new(world.x, -world.y);
    }
    let to = snap(to);
    if to != state.cursor {
        state.cursor = to;
        state.fresh = true;
    }
    // The view follows halfway, so that aiming with the mouse stays calm.
    let (x0, y0, x1, y1) = GROUNDS;
    let middle = Vec2::new((x0 + x1) as f32, (y0 + y1) as f32) / 2.0;
    focus.on = Some((middle + (state.cursor - middle) * 0.45, 1.0));
}

fn is_near(piece: &Piece, at: Vec2) -> bool {
    let (x0, y0, x1, y1) = piece.rect();
    let grab = if piece.kind.is_flat() { 0 } else { 12 };
    Rect::new(x0 as f32, (y0 - grab) as f32, x1 as f32, (y1 + 4) as f32).contains(at)
}

/// Points around the cafe that everybody must still be able to reach.
fn needed(map: &Map) -> Vec<(f32, f32)> {
    let mut stands = vec![map.spot(SpotKind::Entrance, 0).stand().into()];
    let grounds = Rect::new(GROUNDS.0 as f32, GROUNDS.1 as f32, GROUNDS.2 as f32, GROUNDS.3 as f32).inflate(60.0);
    stands.extend(map.spots.iter().map(|s| s.stand()).filter(|at| grounds.contains(*at)).map(<(f32, f32)>::from));
    stands
}

fn judge(piece: &Piece, play: &Play, map: &mut Map, people: &[Vec2]) -> Option<Refusal> {
    let (x0, y0, x1, y1) = piece.rect();
    let room = Rect::new(x0 as f32, y0 as f32, x1 as f32, y1 as f32).inflate(6.0);
    if !piece.kind.is_flat() && people.iter().any(|at| room.contains(*at)) {
        return Some(Refusal::Person);
    }
    let needed = needed(map);
    let verdict = decor::fits(&mut map.grid, &play.decor, piece, &needed).err().map(Refusal::Misfit);
    block(map, play);
    verdict
}

fn handle(
    controls: Res<Controls>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut state: ResMut<Decorating>,
    mut play: ResMut<Play>,
    mut map: ResMut<Map>,
    player: Single<&Player>,
    guests: Query<&Guest>,
    mut next: ResMut<NextState<Mode>>,
    mut fx: Fx,
) {
    if controls.any_just_pressed([Control::Back, Control::Build]) {
        if let Some(held) = state.held.take() {
            put_back(&mut play, held);
            state.fresh = true;
            fx.sounds.play("lift");
        } else {
            next.set(Mode::World);
        }
        return;
    }
    let at = state.cursor;
    let under = play.decor.iter().enumerate().filter(|(_, p)| is_near(p, at)).max_by_key(|(_, p)| (!p.kind.is_flat(), p.y)).map(|(i, _)| i);
    if controls.just_pressed(Control::Swap) && !play.storage.is_empty() {
        let index = state.next % play.storage.len();
        if let Some(held) = state.held.take() {
            put_back(&mut play, held);
        }
        let last = play.storage.len() - 1;
        let piece = play.storage.remove(index.min(last));
        state.held = Some(Held { piece, from: None });
        state.next = index;
        state.fresh = true;
        fx.sounds.play("lift");
    }
    if controls.just_pressed(Control::Color) {
        let piece = match &mut state.held {
            Some(held) => Some(&mut held.piece),
            None => under.map(|i| &mut play.decor[i]),
        };
        if let Some(piece) = piece {
            piece.color = (piece.color + 1) % COLORS as u8;
            state.fresh = true;
            fx.sounds.play("pop");
        }
    }
    if controls.just_pressed(Control::Remove) {
        if let Some(held) = state.held.take() {
            play.storage.push(held.piece);
        } else if let Some(i) = under.filter(|&i| !is_used(&play.decor[i], &guests)) {
            let piece = play.decor.remove(i);
            play.storage.push(piece);
        } else {
            fx.sounds.play("ui_no");
            return;
        }
        state.fresh = true;
        fx.sounds.play("pickup");
    }
    if controls.any_just_pressed([Control::Use, Control::Enter, Control::Space]) || mouse.just_pressed(MouseButton::Left) {
        if let Some(held) = &mut state.held {
            held.piece.x = at.x as i32;
            held.piece.y = at.y as i32;
            let piece = held.piece;
            let people: Vec<Vec2> = guests.iter().map(|g| g.at).chain([player.at]).collect();
            if judge(&piece, &play, &mut map, &people).is_some() {
                fx.sounds.play("ui_no");
                return;
            }
            play.decor.push(piece);
            state.held = None;
            fx.sounds.play("place");
            fx.puff(Puff::Dust, at, 2.0, 14);
            if decor::charm(&play.decor) > 0.0 {
                fx.puff(Puff::Spark, at, 16.0, 8);
            }
        } else if let Some(i) = under {
            if is_used(&play.decor[i], &guests) {
                fx.sounds.play("ui_no");
                fx.text(at, tr!("sitting-here"), GOLD);
                return;
            }
            let piece = play.decor.remove(i);
            state.held = Some(Held { piece, from: Some(piece) });
            fx.sounds.play("lift");
        }
        state.fresh = true;
    }
    if state.fresh
        && let Some(held) = &mut state.held
    {
        held.piece.x = at.x as i32;
        held.piece.y = at.y as i32;
        let piece = held.piece;
        let people: Vec<Vec2> = guests.iter().map(|g| g.at).chain([player.at]).collect();
        state.verdict = judge(&piece, &play, &mut map, &people);
    }
}

/// Whether a guest sits on it, at it, or is on the way there.
fn is_used(piece: &Piece, guests: &Query<&Guest>) -> bool {
    let at = Vec2::new(piece.x as f32, piece.y as f32);
    let reach = if piece.kind.is_table() { 46.0 } else { 16.0 };
    (piece.kind.is_table() || !piece.kind.seats().is_empty()) && guests.iter().any(|g| g.needs_seat() && g.seat.distance(at) < reach)
}

fn put_back(play: &mut Play, held: Held) {
    match held.from {
        Some(piece) => play.decor.push(piece),
        None => play.storage.push(held.piece),
    }
}

fn draw(
    mut commands: Commands,
    ui: Ui,
    play: Res<Play>,
    mut state: ResMut<Decorating>,
    ghosts: Query<Entity, With<Ghost>>,
    mut sprites: Query<&mut Sprite, With<Furniture>>,
    note: Single<Entity, With<Note>>,
    mut hand: Single<&mut Transform, With<Hand>>,
) {
    hand.translation = place(state.cursor) + Vec3::new(0.0, 22.0, BUBBLE_LAYER + 5.0);
    if !std::mem::take(&mut state.fresh) {
        return;
    }
    ghosts.iter().for_each(|ghost| commands.entity(ghost).despawn());
    // Everything else steps back a little while something is held.
    let light = if state.held.is_some() { 0.82 } else { 1.0 };
    sprites.iter_mut().for_each(|mut sprite| sprite.color = Color::srgb(light, light, light));
    if let Some(held) = &state.held {
        let ghost = piece_sprite(&mut commands, &ui.sheets, &held.piece);
        let color = if state.verdict.is_some() { BAD } else { GOOD };
        commands.entity(ghost).insert((Ghost, DespawnOnExit(Mode::Decorate))).queue(move |mut entity: EntityWorldMut| {
            if let Some(mut sprite) = entity.get_mut::<Sprite>() {
                sprite.color = color.with_alpha(0.85);
            }
        });
    }
    let under = play.decor.iter().filter(|p| is_near(p, state.cursor)).max_by_key(|p| (!p.kind.is_flat(), p.y));
    commands.entity(*note).despawn_children().with_children(|note| {
        let shown = state.held.as_ref().map(|h| &h.piece).or(under);
        if let Some(piece) = shown {
            note.spawn(Node { width: px(90), justify_content: JustifyContent::Center, ..default() }).with_child(portrait(&ui, piece.kind, piece.color as usize, 84.0));
        }
        note.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), row_gap: px(4), ..default() }).with_children(|column| {
            let (title, text) = match (&state.held, shown) {
                (Some(held), _) => {
                    let text = match state.verdict {
                        None => held.piece.kind.about(),
                        Some(Refusal::Person) => tr!("standing-here"),
                        Some(Refusal::Misfit(Misfit::Taken)) => tr!("no-room"),
                        Some(Refusal::Misfit(Misfit::InTheWay)) => tr!("in-the-way"),
                    };
                    (held.piece.kind.name(), text)
                }
                (None, Some(piece)) => (piece.kind.name(), piece.kind.about()),
                _ => (tr!("furnish"), tr!("furnish.about")),
            };
            column.spawn(ui.text(title, 30.0, CREAM));
            column.spawn(ui.text(text, 24.0, if state.verdict.is_some() && state.held.is_some() { GOLD } else { SOFT }));
            let keys = if state.held.is_some() { tr!("keys-holding") } else { tr!("keys-furnish") };
            column.spawn(ui.text(keys, 22.0, SOFT));
        });
        note.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::End, ..default() }).with_children(|column| {
            column.spawn(Node { align_items: AlignItems::Center, column_gap: px(8), ..default() }).with_children(|line| {
                line.spawn(ui.icon("charm", 2.0));
                line.spawn(ui.text(format!("{:.0}", play.charm()), 32.0, GOLD));
            });
            column.spawn(ui.text(tr!("seats", count = decor::seats(&play.decor).len()), 24.0, CREAM));
            column.spawn(ui.text(tr!("in-store", count = play.storage.len()), 24.0, CREAM));
        });
    });
}

fn close(mut state: ResMut<Decorating>, mut play: ResMut<Play>, mut focus: ResMut<Focus>, mut sprites: Query<&mut Sprite, With<Furniture>>) {
    if let Some(held) = state.held.take() {
        put_back(&mut play, held);
    }
    focus.on = None;
    sprites.iter_mut().for_each(|mut sprite| sprite.color = Color::WHITE);
}
