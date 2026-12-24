//! The water bed: jumping into it for fun, and the whole way from one day to the next.

use bevy::prelude::*;
use coffee_text::tr;
use coffee_sim::{game::{BEDTIME, Today}, weather::Weather};

use crate::{
    Mode, Play,
    anim::Animation,
    controls::{Controls, YES},
    fx::{Fx, Puff},
    player::{Facing, Focus, Player, Rest},
    save::Saves,
    touch::say_once,
    ui::{CREAM, GOLD, INK, SOFT, Ui},
    world::{Map, SpotKind},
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
/// Interface pixels for every pixel of the pictures of the sky.
const SCALE: f32 = 3.0;
const SKY: Vec2 = Vec2::new(640.0, 270.0);
const TOP: Color = Color::srgb(0.059, 0.071, 0.2);

#[derive(Component)]
pub struct Bed;
#[derive(Component)]
pub struct Cover;

/// Jumping on the bed.
#[derive(Resource)]
struct Springs {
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

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Night), fall_asleep)
        .add_systems(Update, (spring, (dream, turn_sky).chain().run_if(in_state(Mode::Night))).chain())
        .add_systems(OnExit(Mode::Night), |mut commands: Commands| commands.remove_resource::<Sleep>());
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

/// Off the floor and into the bed.
pub fn jump_in(commands: &mut Commands, map: &Map, player: &mut Player) {
    let bed = map.spot(SpotKind::WaterBed, 0).at() + Vec2::Y;
    let from = player.at - (bed - Vec2::Y * MATTRESS);
    player.back = map.spot(SpotKind::WaterBed, 0).stand();
    player.at = bed;
    player.velocity = Vec2::ZERO;
    player.facing = Facing::Down;
    player.rest = pose("cheer", MATTRESS);
    commands.insert_resource(Springs { age: 0.0, from });
}

fn spring(mut commands: Commands, time: Res<Time>, mode: Res<State<Mode>>, mut play: ResMut<Play>, springs: Option<ResMut<Springs>>, mut player: Single<&mut Player>, mut bed: Single<&mut Animation, With<Bed>>, mut fx: Fx) {
    let Some(mut springs) = springs else { return };
    let old = jump(springs.age);
    springs.age += time.delta_secs();
    let now = jump(springs.age);
    if player.rest.is_none() || **mode != Mode::Night && now.is_none() && springs.age > 4.0 {
        player.offset = Vec2::ZERO;
        bed.play("still");
        commands.remove_resource::<Springs>();
        return;
    }
    if let Some((i, _)) = old.filter(|(i, _)| now.is_none_or(|(j, _)| j != *i)) {
        land(&mut fx, player.at - Vec2::Y * MATTRESS, 1.0 - 0.22 * i as f32);
    }
    let since = springs.age - now.map_or(JUMPS.iter().map(|j| j.0).sum(), |(i, _)| JUMPS[..i].iter().map(|j| j.0).sum::<f32>());
    if old != now && now.is_none_or(|(i, _)| i > 0) {
        bed.play(if since < 0.2 { "press" } else { "wave" });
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

fn fall_asleep(mut commands: Commands, play: Res<Play>, map: Res<Map>, mut player: Single<&mut Player>, mut focus: ResMut<Focus>) {
    jump_in(&mut commands, &map, &mut player);
    focus.on = Some((map.spot(SpotKind::WaterBed, 0).at() - Vec2::Y * 52.0, CLOSE));
    commands.insert_resource(Sleep { stage: Stage::Jump, age: 0.0, day: play.day, today: play.today });
}

fn dream(
    time: Res<Time>,
    controls: Res<Controls>,
    map: Res<Map>,
    saves: Res<Saves>,
    ui: Ui,
    mut sleep: ResMut<Sleep>,
    mut play: ResMut<Play>,
    mut player: Single<&mut Player>,
    mut focus: ResMut<Focus>,
    mut next: ResMut<NextState<Mode>>,
    mut bed: Single<&mut Animation, With<Bed>>,
    mut cover: Single<&mut Visibility, With<Cover>>,
    summary: Query<Entity, With<Summary>>,
    mut fx: Fx,
) {
    let before = sleep.age;
    sleep.age += time.delta_secs();
    let age = sleep.age;
    let hurry = before > 0.15 && controls.any_just_pressed(YES);
    let passes = |moment: f32| before < moment && age >= moment;
    let spot = map.spot(SpotKind::WaterBed, 0);
    let stage = match sleep.stage {
        Stage::Jump if hurry || jump(age).is_none() => {
            fx.commands.remove_resource::<Springs>();
            fx.sounds.play("sleep");
            player.offset = Vec2::ZERO;
            player.rest = pose("sleep", PILLOW);
            bed.play("sunk");
            cover.set_if_neq(Visibility::Inherited);
            Stage::Asleep
        }
        Stage::Asleep if hurry || age > SLEEP => {
            show_sky(&mut fx.commands, &ui);
            Stage::Sky
        }
        Stage::Asleep => {
            for (i, z) in ["z", "z", "Z"].into_iter().enumerate() {
                if passes(0.2 + 0.45 * i as f32) {
                    fx.text(spot.at() + Vec2::new(12.0 + 4.0 * i as f32, -34.0), z, CREAM);
                }
            }
            return;
        }
        Stage::Sky => {
            if passes(SUNRISE) {
                fx.sounds.play("wake");
            }
            if !hurry && age < NIGHT {
                return;
            }
            play.sleep();
            saves.store(&play);
            show_summary(&mut fx.commands, &ui, &sleep, &play);
            Stage::Summary
        }
        Stage::Summary if hurry => {
            summary.iter().for_each(|panel| fx.commands.entity(panel).despawn());
            cover.set_if_neq(Visibility::Hidden);
            bed.play("wave");
            player.rest = pose("cheer", MATTRESS);
            focus.on = None;
            land(&mut fx, spot.at() - Vec2::Y * MATTRESS, 0.8);
            Stage::Hop
        }
        Stage::Hop => {
            let share = (age / HOP).min(1.0);
            let way = (spot.stand() - (player.at - Vec2::Y * MATTRESS)) * share;
            player.offset = Vec2::new(way.x, 26.0 * 4.0 * share * (1.0 - share) - way.y);
            if share < 1.0 {
                return;
            }
            fx.sounds.play("step_wood");
            fx.sounds.play("yawn");
            player.at = spot.stand();
            player.offset = Vec2::ZERO;
            player.rest = pose("stretch", 0.0);
            Stage::Stretch
        }
        Stage::Stretch if hurry || age > STRETCH => {
            player.rest = None;
            bed.play("still");
            fx.say(spot.stand(), tr!("coffee-time"));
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
        Stage::Hop => (NIGHT, 1.0 - sleep.age / FADE),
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
        panel.spawn(ui.text(Weather::on(play.day).omen(), 27.0, CREAM));
        panel.spawn((ui.text(tr!("keys-get-up"), 22.0, SOFT), Node { margin: px(10).top(), ..default() }));
    });
}
