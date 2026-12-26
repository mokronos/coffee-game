//! The water beds: jumping into them for fun, and the whole way from one day to the next, which begins once everybody sleeps.

use bevy::prelude::*;
use coffee_text::tr;
use coffee_sim::{game::{BEDTIME, Today}, weather::Weather};

use crate::{
    Mode, Play,
    anim::Animation,
    controls::{Control, Controls, YES},
    fx::{Fx, Puff},
    player::{Facing, Focus, Player, Rest},
    save::Saves,
    together::{Happened, Happening, Party},
    touch::say_once,
    ui::{CREAM, GOLD, INK, SHADE, SOFT, Ui, set_text},
    world::{Map, Spot, SpotKind},
};

/// Seconds and height of every jump. The first one goes from the floor into the middle of the bed.
const JUMPS: [(f32, f32); 4] = [(0.44, 32.0), (0.4, 20.0), (0.32, 11.0), (0.22, 4.0)];
/// How high above the foot of the bed somebody stands in its middle, and lies with the head on the pillow.
const MATTRESS: f32 = 46.0;
const PILLOW: f32 = 52.0;
const CLOSE: f32 = 0.5;
const SLEEP: f32 = 1.7;
/// The moon crosses the sky, and the sun comes up while it sets.
const NIGHT: f32 = 2.8;
const MOONSET: f32 = 1.9;
const SUNRISE: f32 = 1.35;
const HOP: f32 = 0.5;
const STRETCH: f32 = 1.55;
const FADE: f32 = 0.3;
/// How far two people lie apart in one bed.
const ASIDE: f32 = 17.0;
/// Seconds between the breaths of somebody who sleeps.
const BREATH: f32 = 2.4;
/// Interface pixels for every pixel of the pictures of the sky.
const SCALE: f32 = 3.0;
const SKY: Vec2 = Vec2::new(640.0, 270.0);
const TOP: Color = Color::srgb(0.059, 0.071, 0.2);

/// Both know where they stand.
#[derive(Component)]
pub struct Bed(pub Vec2);
#[derive(Component)]
pub struct Cover(pub Vec2);

/// Everybody has slept, and the valley is a day older.
#[derive(Event)]
pub struct Morning;

/// Jumping on the bed.
#[derive(Resource)]
struct Springs {
    bed: Vec2,
    age: f32,
    /// Where the first jump started, seen from the middle of the bed.
    from: Vec2,
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Jump,
    Asleep,
    Sky,
    Summary,
    Hop,
    Stretch,
}

/// From the jump into the bed to the first step of the new day.
#[derive(Resource)]
struct Sleep {
    stage: Stage,
    age: f32,
    bed: Spot,
    /// It is morning for everybody.
    dawns: bool,
    day: u32,
    today: Today,
}

/// The view over the valley. Its layers belong to the night or to the morning.
#[derive(Component)]
struct View;
#[derive(Component, Clone, Copy, PartialEq)]
enum Layer {
    Night,
    Dawn,
    Moon,
    Sun,
}
#[derive(Component)]
struct Summary;
/// Whom the night waits for.
#[derive(Component)]
struct Waiting;
#[derive(Component)]
struct WaitingFor;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Night), fall_asleep)
        .add_systems(Update, (oversleep, spring, (dream, turn_sky, wait).chain().run_if(in_state(Mode::Night)), tuck_in).chain())
        .add_systems(OnExit(Mode::Night), |mut commands: Commands, mut party: ResMut<Party>| {
            commands.remove_resource::<Sleep>();
            party.tell(Happening::InBed(false));
        });
}

/// Which jump it is at this moment, and how much of it is over.
fn jump(age: f32) -> Option<(usize, f32)> {
    let mut start = 0.0;
    JUMPS.iter().enumerate().find_map(|(i, &(long, _))| {
        let share = (age - start) / long;
        start += long;
        (share < 1.0).then_some((i, share))
    })
}

fn pose(pose: &'static str, height: f32) -> Option<Rest> {
    Some(Rest { pose, height, flies: false })
}

/// The bed that somebody means who stands there.
fn nearest(map: &Map, at: Vec2) -> &Spot {
    map.spots.iter().filter(|s| s.kind == SpotKind::WaterBed).min_by(|a, b| a.stand().distance(at).total_cmp(&b.stand().distance(at))).expect("there are beds at home")
}

/// Off the floor and into the bed, or into what is left of it.
pub fn jump_in(commands: &mut Commands, map: &Map, party: &Party, player: &mut Player) {
    let spot = nearest(map, player.at);
    let taken: Vec<f32> = party.mates.values().filter_map(|mate| mate.at()).filter(|at| at.distance(spot.at()) < 1.5 * ASIDE).map(|at| at.x - spot.at().x).collect();
    let aside = [0.0, ASIDE, -ASIDE].into_iter().find(|x| taken.iter().all(|other| (other - x).abs() > ASIDE - 4.0)).unwrap_or(0.0);
    let bed = spot.at() + Vec2::new(aside, 1.0);
    let from = player.at - (bed - Vec2::Y * MATTRESS);
    player.back = spot.stand();
    player.at = bed;
    player.velocity = Vec2::ZERO;
    player.facing = Facing::Down;
    player.rest = pose("cheer", MATTRESS);
    commands.insert_resource(Springs { bed: spot.at(), age: 0.0, from });
}

fn spring(mut commands: Commands, time: Res<Time<Real>>, mode: Res<State<Mode>>, mut play: ResMut<Play>, springs: Option<ResMut<Springs>>, mut player: Single<&mut Player>, mut beds: Query<(&Bed, &mut Animation)>, mut fx: Fx) {
    let Some(mut springs) = springs else { return };
    let old = jump(springs.age);
    springs.age += time.delta_secs().min(0.1);
    let now = jump(springs.age);
    let mut shows = |tag| beds.iter_mut().filter(|(bed, _)| bed.0 == springs.bed).for_each(|(_, mut bed)| bed.play(tag));
    if player.rest.is_none() || **mode != Mode::Night && now.is_none() && springs.age > 4.0 {
        player.offset = Vec2::ZERO;
        shows("still");
        commands.remove_resource::<Springs>();
        return;
    }
    if let Some((i, _)) = old.filter(|(i, _)| now.is_none_or(|(j, _)| j != *i)) {
        land(&mut fx, player.at - Vec2::Y * MATTRESS, 1.0 - 0.22 * i as f32);
    }
    let since = springs.age - now.map_or(JUMPS.iter().map(|j| j.0).sum(), |(i, _)| JUMPS[..i].iter().map(|j| j.0).sum::<f32>());
    if old != now && now.is_none_or(|(i, _)| i > 0) {
        shows(if since < 0.2 { "press" } else { "wave" });
    }
    if let Some((i, share)) = now {
        let start = if i == 0 { springs.from * (1.0 - share) } else { Vec2::ZERO };
        player.offset = Vec2::new(start.x, JUMPS[i].1 * 4.0 * share * (1.0 - share) - start.y);
        player.rest = pose(if i + 1 < JUMPS.len() { "cheer" } else { "sit" }, MATTRESS);
    } else if old.is_some() {
        player.offset = Vec2::ZERO;
        player.rest = pose("sit", MATTRESS);
        if **mode != Mode::Night {
            say_once(&mut fx, &mut play, player.at - Vec2::Y * MATTRESS, "not tired", &tr!("not-tired", hour = BEDTIME as u32));
        }
    }
}

fn land(fx: &mut Fx, at: Vec2, force: f32) {
    fx.sounds.play_at("boing", 0.35 + 0.65 * force, 1.35 - 0.4 * force);
    fx.puff(Puff::Steam, at + Vec2::Y * 50.0, 48.0, (8.0 * force) as usize);
}

fn fall_asleep(mut commands: Commands, ui: Ui, play: Res<Play>, map: Res<Map>, party: Res<Party>, mut player: Single<&mut Player>, mut focus: ResMut<Focus>) {
    let bed = nearest(&map, player.at).clone();
    jump_in(&mut commands, &map, &party, &mut player);
    focus.on = Some((bed.at() - Vec2::Y * 52.0, CLOSE));
    commands.insert_resource(Sleep { stage: Stage::Jump, age: 0.0, bed, dawns: false, day: play.day, today: play.today });
    let line = Node { position_type: PositionType::Absolute, bottom: px(60), width: percent(100), justify_content: JustifyContent::Center, ..default() };
    commands.spawn((DespawnOnExit(Mode::Night), Waiting, line, Visibility::Hidden)).with_children(|line| {
        line.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(4), padding: UiRect::axes(px(26), px(12)), ..default() }, BackgroundColor(SHADE))).with_children(|words| {
            words.spawn((WaitingFor, ui.text("", 30.0, CREAM)));
            words.spawn(ui.text(tr!("keys-waiting"), 22.0, SOFT));
        });
    });
}

fn wait(sleep: Res<Sleep>, party: Res<Party>, mut panel: Single<&mut Visibility, With<Waiting>>, mut words: Single<&mut Text, With<WaitingFor>>) {
    let names: Vec<&str> = party.awake().collect();
    let waits = sleep.stage == Stage::Asleep && sleep.age > SLEEP && !names.is_empty();
    panel.set_if_neq(if waits { Visibility::Inherited } else { Visibility::Hidden });
    if waits {
        set_text(&mut words, tr!("waiting-for", names = names.join(", ")));
    }
}

/// Whoever is out of bed when the night is over gets a new day all the same.
fn oversleep(mut happened: MessageReader<Happened>, sleep: Option<ResMut<Sleep>>, mut commands: Commands, mut play: ResMut<Play>, mut party: ResMut<Party>) {
    let Some((day, today)) = happened.read().filter_map(|Happened(_, what)| if let Happening::Dawn { day, today } = what { Some((*day, *today)) } else { None }).last() else { return };
    party.wake_all();
    match sleep {
        Some(mut sleep) if sleep.stage == Stage::Asleep => (sleep.dawns, sleep.day, sleep.today) = (true, day, today),
        _ => {
            play.wake();
            commands.trigger(Morning);
        }
    }
}

/// Every bed looks like whoever sleeps in it.
fn tuck_in(sleep: Option<Res<Sleep>>, party: Res<Party>, mut beds: Query<(&Bed, &mut Animation)>, mut covers: Query<(&Cover, &mut Visibility)>) {
    let me = sleep.filter(|sleep| matches!(sleep.stage, Stage::Asleep | Stage::Sky | Stage::Summary)).map(|sleep| sleep.bed.at());
    let sleepers: Vec<Vec2> = party.mates.values().filter(|mate| mate.is_in_bed()).filter_map(|mate| mate.at()).chain(me).collect();
    let used = |bed: Vec2| sleepers.iter().any(|at| at.distance(bed) < 1.5 * ASIDE);
    for (bed, mut animation) in &mut beds {
        if used(bed.0) {
            animation.play("sunk");
        } else if animation.tag() == "sunk" {
            animation.play("still");
        }
    }
    for (cover, mut visibility) in &mut covers {
        visibility.set_if_neq(if used(cover.0) { Visibility::Inherited } else { Visibility::Hidden });
    }
}

fn dream(
    time: Res<Time<Real>>,
    controls: Res<Controls>,
    saves: Res<Saves>,
    ui: Ui,
    mut sleep: ResMut<Sleep>,
    mut play: ResMut<Play>,
    mut party: ResMut<Party>,
    mut player: Single<&mut Player>,
    mut focus: ResMut<Focus>,
    mut next: ResMut<NextState<Mode>>,
    mut beds: Query<(&Bed, &mut Animation)>,
    summary: Query<Entity, With<Summary>>,
    mut fx: Fx,
) {
    if party.is_cut() {
        return;
    }
    let before = sleep.age;
    sleep.age += time.delta_secs().min(0.1);
    let age = sleep.age;
    let hurry = before > 0.15 && controls.any_just_pressed(YES);
    let passes = |moment: f32| before < moment && age >= moment;
    let (at, stand) = (sleep.bed.at(), sleep.bed.stand());
    let mut shows = |tag| beds.iter_mut().filter(|(bed, _)| bed.0 == at).for_each(|(_, mut bed)| bed.play(tag));
    let mut get_up = |player: &mut Player, focus: &mut Focus, fx: &mut Fx| {
        shows("wave");
        player.rest = pose("cheer", MATTRESS);
        focus.on = None;
        land(fx, at - Vec2::Y * MATTRESS, 0.8);
    };
    let stage = match sleep.stage {
        Stage::Jump if hurry || jump(age).is_none() => {
            fx.commands.remove_resource::<Springs>();
            fx.sounds.play("sleep");
            player.offset = Vec2::ZERO;
            player.rest = pose("sleep", PILLOW);
            party.tell(Happening::InBed(true));
            Stage::Asleep
        }
        Stage::Asleep if controls.just_pressed(Control::Back) => {
            party.tell(Happening::InBed(false));
            get_up(&mut player, &mut focus, &mut fx);
            Stage::Hop
        }
        Stage::Asleep if sleep.dawns || !party.is_visiting() && party.awake().next().is_none() && (hurry || age > SLEEP) => {
            if !party.is_visiting() {
                party.tell(Happening::Dawn { day: sleep.day, today: play.today });
                party.wake_all();
                sleep.today = play.today;
                sleep.dawns = true;
            }
            show_sky(&mut fx.commands, &ui);
            Stage::Sky
        }
        Stage::Asleep => {
            for (i, z) in ["z", "z", "Z"].into_iter().enumerate() {
                let moment = 0.2 + 0.45 * i as f32 + (before / BREATH).floor() * BREATH;
                if passes(moment) {
                    fx.text(at + Vec2::new(12.0 + 4.0 * i as f32, -34.0), z, CREAM);
                }
            }
            return;
        }
        Stage::Sky => {
            if passes(SUNRISE) {
                fx.sounds.play("wake");
            }
            // With friends the night takes equally long for everybody.
            if age < NIGHT && (!hurry || party.has_company()) {
                return;
            }
            play.wake();
            if !party.is_visiting() {
                play.night();
                saves.store(&play);
            }
            fx.commands.trigger(Morning);
            show_summary(&mut fx.commands, &ui, &sleep, &play);
            Stage::Summary
        }
        Stage::Summary if hurry => {
            summary.iter().for_each(|panel| fx.commands.entity(panel).despawn());
            get_up(&mut player, &mut focus, &mut fx);
            Stage::Hop
        }
        Stage::Hop => {
            let share = (age / HOP).min(1.0);
            let way = (stand - (player.at - Vec2::Y * MATTRESS)) * share;
            player.offset = Vec2::new(way.x, 26.0 * 4.0 * share * (1.0 - share) - way.y);
            if share < 1.0 {
                return;
            }
            fx.sounds.play("step_wood");
            fx.sounds.play("yawn");
            player.at = stand;
            player.offset = Vec2::ZERO;
            player.rest = pose("stretch", 0.0);
            Stage::Stretch
        }
        Stage::Stretch if hurry || age > STRETCH => {
            player.rest = None;
            shows("still");
            if sleep.dawns {
                fx.say(stand, tr!("coffee-time"));
            }
            next.set(Mode::World);
            return;
        }
        _ => return,
    };
    (sleep.stage, sleep.age) = (stage, 0.0);
}

fn show_sky(commands: &mut Commands, ui: &Ui) {
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), overflow: Overflow::clip(), ..default() };
    commands.spawn((DespawnOnExit(Mode::Night), View, whole, BackgroundColor(TOP.with_alpha(0.0)), GlobalZIndex(9))).with_children(|view| {
        for (layer, sheet, frame) in [(Layer::Night, "night_sky", 0), (Layer::Dawn, "night_sky", 1), (Layer::Moon, "sky_lights", 0), (Layer::Sun, "sky_lights", 1), (Layer::Night, "night_hills", 0), (Layer::Dawn, "night_hills", 1)] {
            let (mut image, node) = ui.picture(sheet, frame, SCALE);
            image.color = Color::NONE;
            let wide = !matches!(layer, Layer::Moon | Layer::Sun);
            let place = Node { position_type: PositionType::Absolute, left: percent(50), bottom: px(0), margin: px(if wide { -SKY.x * SCALE / 2.0 } else { 0.0 }).left(), ..node };
            view.spawn((layer, image, place));
        }
    });
}

fn turn_sky(sleep: Res<Sleep>, mut view: Query<&mut BackgroundColor, With<View>>, mut layers: Query<(&Layer, &mut ImageNode, &mut Node)>) {
    let (age, shown) = match sleep.stage {
        Stage::Sky => (sleep.age, (sleep.age / FADE).min(1.0)),
        Stage::Summary => (NIGHT, 1.0),
        Stage::Hop if sleep.dawns => (NIGHT, 1.0 - sleep.age / FADE),
        _ => (NIGHT, 0.0),
    };
    let shown = shown.max(0.0);
    let dawn = ((age - 1.1) / 1.3).clamp(0.0, 1.0);
    let dawn = dawn * dawn * (3.0 - 2.0 * dawn);
    view.iter_mut().for_each(|mut color| color.0 = TOP.mix(&Color::srgb(0.435, 0.66, 0.84), dawn).with_alpha(shown));
    for (layer, mut image, mut node) in &mut layers {
        let moon = age / MOONSET * 2.0 - 1.0;
        let sun = ((age - SUNRISE) / (NIGHT - SUNRISE)).clamp(0.0, 1.0);
        let (alpha, at) = match layer {
            Layer::Night => (1.0, None),
            Layer::Dawn => (dawn, None),
            Layer::Moon => (1.0 - dawn, Some(Vec2::new(moon * 190.0 - 28.0, 200.0 - 112.0 * moon * moon))),
            Layer::Sun => (1.0, Some(Vec2::new(-60.0, 52.0 + 88.0 * (1.0 - (1.0 - sun).powi(2))))),
        };
        image.color = Color::WHITE.with_alpha(alpha * shown);
        if let Some(at) = at {
            (node.margin.left, node.bottom) = (px((at.x * SCALE).round()), px((at.y * SCALE).round()));
        }
    }
}

fn show_summary(commands: &mut Commands, ui: &Ui, sleep: &Sleep, play: &Play) {
    let today = sleep.today;
    let words = match today.cups {
        0 => tr!("day-quiet"),
        1..=3 => tr!("day-some"),
        4..=8 => tr!("day-many"),
        _ => tr!("day-full"),
    };
    commands.spawn((DespawnOnExit(Mode::Night), Summary, GlobalZIndex(10), ui.window(620.0, 0.0))).with_children(|panel| {
        panel.spawn(ui.text(tr!("day", day = sleep.day), 48.0, CREAM));
        panel.spawn((ui.text(words, 27.0, SOFT), Node { margin: px(14).bottom(), ..default() }));
        let rows = [("espresso", tr!("day-cups"), today.cups.to_string()), ("coin", tr!("day-earned"), today.earned.to_string()), ("heart", tr!("day-tips"), today.tips.to_string()), ("bag", tr!("day-purse"), play.coins.to_string())];
        for (icon, what, amount) in rows {
            panel.spawn(Node { align_items: AlignItems::Center, column_gap: px(16), ..default() }).with_children(|row| {
                row.spawn(ui.icon(icon, 2.0));
                row.spawn((Node { flex_grow: 1.0, ..default() }, children![ui.text(what, 30.0, CREAM)]));
                row.spawn(ui.text(amount, 34.0, GOLD));
            });
        }
        panel.spawn((Node { height: px(2), margin: px(14).vertical(), ..default() }, BackgroundColor(INK)));
        panel.spawn(ui.text(Weather::on(sleep.day + 1).omen(), 27.0, CREAM));
        panel.spawn((ui.text(tr!("keys-get-up"), 22.0, SOFT), Node { margin: px(10).top(), ..default() }));
    });
}
