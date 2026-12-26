//! What the river carries along, and who lives in it.

use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::rng::Rng;

use crate::{
    Mode, Play,
    anim::Sheets,
    fx::{Dice, Fx, Puff, Scenery},
    player::Player,
    together::is_alive,
    world::{FLOOR, Map, nearness},
};

const FLECKS: usize = 90;
const FISH: usize = 26;
/// Seconds that foam and leaves stay on the water.
const JOURNEY: f32 = 16.0;
/// From here a fish notices somebody in the water.
const SHY: f32 = 52.0;
const DART: f32 = 130.0;

/// Foam or a leaf on the water.
#[derive(Component)]
struct Fleck {
    at: Vec2,
    age: f32,
    seen: f32,
}

/// Stands against the current and darts away from swimmers.
#[derive(Component)]
struct Fish {
    home: Vec2,
    at: Vec2,
    to: Vec2,
    rest: f32,
    fear: f32,
    turn: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(PostStartup, spawn).add_systems(Update, (carry, swim, (leap, spray).run_if(is_alive), steam.run_if(in_state(Mode::World))));
}

fn somewhere(map: &Map, dice: &mut Rng) -> Vec2 {
    map.river.place(dice.unit(), dice.range(-0.75, 0.75)).into()
}

fn spawn(mut commands: Commands, map: Res<Map>, sheets: Res<Sheets>, mut dice: ResMut<Dice>) {
    let dice = &mut dice.0;
    for i in 0..FLECKS {
        let (color, size) = match i % 9 {
            0 => (Color::srgb_u8(0x9c, 0xc5, 0x52), Vec2::new(3.0, 2.0)),
            1 => (Color::srgb_u8(0xd9, 0x8a, 0x3c), Vec2::new(3.0, 2.0)),
            2 => (Color::srgb_u8(0xf0, 0xa3, 0xbb), Vec2::splat(2.0)),
            _ => (Color::srgb_u8(0xd6, 0xf3, 0xea), Vec2::new(dice.range(2.0, 6.0).round(), 1.0)),
        };
        let seen = if i % 9 < 3 { 0.95 } else { 0.6 };
        commands.spawn((Fleck { at: somewhere(&map, dice), age: dice.range(0.0, JOURNEY), seen }, Sprite::from_color(color.with_alpha(0.0), size), Transform::default()));
    }
    for i in 0..FISH {
        let home = somewhere(&map, dice);
        let picture = sheets.looping_from("fish", if i % 3 == 0 { "trout" } else { "fry" }, dice.unit());
        commands.spawn((picture, Fish { home, at: home, to: home, rest: dice.range(0.0, 4.0), fear: 0.0, turn: 0.0 }, Transform::default())).insert(Anchor::CENTER);
    }
}

fn carry(time: Res<Time>, map: Res<Map>, mut dice: ResMut<Dice>, mut flecks: Query<(&mut Fleck, &mut Transform, &mut Sprite)>) {
    let dt = time.delta_secs();
    if dt == 0.0 {
        return;
    }
    for (mut fleck, mut transform, mut sprite) in &mut flecks {
        fleck.age += dt;
        let flow = Vec2::from(map.river.flow(fleck.at.into()));
        let swirl = Vec2::new((fleck.age * 1.7 + fleck.seen).sin(), (fleck.age * 1.3).cos()) * 3.0;
        fleck.at += (flow + swirl) * dt;
        if fleck.age > JOURNEY || !map.grid.is_water(fleck.at.into(), 3.0) {
            fleck.at = somewhere(&map, &mut dice.0);
            fleck.age = 0.0;
        }
        let fade = (fleck.age.min(JOURNEY - fleck.age) * 0.8).clamp(0.0, 1.0);
        let open = !map.grid.is_below_bridge(fleck.at.into()) && map.grid.is_water(fleck.at.into(), 3.0);
        sprite.color.set_alpha(fade * fleck.seen * open as u8 as f32);
        transform.translation = Vec3::new(fleck.at.x.round(), -fleck.at.y.round(), FLOOR + 0.08);
    }
}

fn swim(time: Res<Time>, map: Res<Map>, player: Single<&Player>, mut dice: ResMut<Dice>, mut fish: Query<(&mut Fish, &mut Transform, &mut Sprite)>) {
    let dt = time.delta_secs();
    if dt == 0.0 {
        return;
    }
    for (mut fish, mut transform, mut sprite) in &mut fish {
        fish.rest -= dt;
        fish.fear = (fish.fear - dt).max(0.0);
        let away = fish.at - player.at;
        if player.sunk > 1.0 && away.length() < SHY && fish.fear < 0.6 {
            fish.fear = 1.4;
            let flight = away.rotate(Vec2::from_angle(dice.0.range(-0.7, 0.7))).normalize_or(Vec2::X) * 90.0;
            fish.to = if map.grid.is_water((fish.at + flight).into(), 6.0) { fish.at + flight } else { fish.at - flight.perp() };
        } else if fish.rest < 0.0 && fish.fear == 0.0 {
            fish.rest = dice.0.range(1.5, 6.0);
            fish.to = fish.home + Vec2::new(dice.0.range(-34.0, 34.0), dice.0.range(-22.0, 22.0));
        }
        let way = fish.to - fish.at;
        let speed = if fish.fear > 0.0 { DART * fish.fear.min(1.0) } else { 16.0 };
        let to = fish.at + way.clamp_length_max(speed * dt);
        if map.grid.is_water(to.into(), 5.0) {
            fish.at = to;
        } else {
            fish.to = fish.home;
            if fish.fear == 0.0 && !map.grid.is_water(fish.at.into(), 5.0) {
                fish.at = fish.home;
            }
        }
        // A resting fish looks upstream.
        let look = if way.length() > 3.0 { way } else { -Vec2::from(map.river.flow(fish.at.into())) };
        if look != Vec2::ZERO {
            let turn = (-look.y).atan2(look.x);
            let off = (turn - fish.turn + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            fish.turn += off * (1.0 - (-if fish.fear > 0.0 { 16.0 } else { 3.0 } * dt).exp());
        }
        let seen = if map.grid.is_below_bridge(fish.at.into()) || !map.grid.is_water(fish.at.into(), 4.0) { 0.0 } else { 0.75 };
        let alpha = sprite.color.alpha();
        sprite.color.set_alpha(alpha + (seen - alpha) * (6.0 * dt).min(1.0));
        transform.translation = Vec3::new(fish.at.x, -fish.at.y, FLOOR + 0.06);
        transform.rotation = Quat::from_rotation_z(fish.turn);
    }
}

/// Now and then one jumps for a fly.
fn leap(time: Res<Time>, player: Single<&Player>, fish: Query<&Fish>, mut next: Local<f32>, mut fx: Scenery) {
    *next -= time.delta_secs();
    if *next > 0.0 {
        return;
    }
    *next = fx.dice.0.range(5.0, 14.0);
    let near: Vec<Vec2> = fish.iter().filter(|f| f.fear == 0.0).map(|f| f.at).filter(|at| (*at - player.at).abs().cmplt(Vec2::new(220.0, 130.0)).all()).collect();
    if !near.is_empty() {
        let at = fx.dice.0.choose(&near);
        fx.ring(at, "ring");
        fx.puff(Puff::Water, at, 2.0, 9);
        fx.sounds.play_at("splash", 0.25 * nearness(at, player.at, 260.0).sqrt(), 1.6);
    }
}

/// Hot coffee can be seen from far away, and so can the lack of it.
fn steam(time: Res<Time>, play: Res<Play>, player: Single<&Player>, mut next: Local<f32>, mut fx: Fx) {
    *next -= time.delta_secs();
    if *next <= 0.0 && play.cup.as_ref().is_some_and(|cup| cup.is_steaming()) {
        *next = 0.35;
        fx.puff(Puff::Steam, player.at + player.facing.vector() * 5.0, 17.0, 1);
    }
}

/// Mist hangs over the foot of the waterfall, and drops jump out of it.
fn spray(time: Res<Time>, map: Res<Map>, player: Single<&Player>, mut fx: Scenery, mut next: Local<f32>) {
    let [top, foot] = map.fall;
    *next -= time.delta_secs();
    if *next > 0.0 || nearness(player.at.clamp(top, foot), player.at, 320.0) <= 0.0 {
        return;
    }
    *next = 0.07;
    let at = Vec2::new(fx.dice.0.range(top.x + 4.0, foot.x - 4.0), foot.y + fx.dice.0.range(-2.0, 6.0));
    fx.puff(Puff::Steam, at, 2.0, 1);
    fx.puff(Puff::Water, at, 1.0, 1);
}
