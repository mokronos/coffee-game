//! Shows the weather: rain and lightning, wind, fog, seeds in the air, rainbows and falling stars. The rules are in the sim.

use std::f32::consts::{PI, TAU};

use bevy::{prelude::*, sprite::Anchor};
use coffee_text::tr;
use coffee_sim::{pastimes::Thing, weather::Sky};

use crate::{
    Eye, Mode, Play, VIEW,
    anim::Sheets,
    fx::{Dice, Fading, Fx, Puff, Scenery},
    light::Moment,
    player::Player,
    together::{Party, is_alive},
    world::{FLOOR, GLOW_LAYER, Map, SpotKind, place},
};

const BOLT: Color = Color::srgb(0.93, 0.95, 1.0);
/// Below the light, so that whatever flies here is lit like the valley.
const AIR_LAYER: f32 = 330.0;
/// Splashes per second in sight.
const SPLASHES: f32 = 46.0;
const PUDDLES: usize = 170;
const PUDDLE_KINDS: usize = 5;
/// Lines that the wind draws, and of how many strokes.
const BREEZES: usize = 5;
const STROKES: usize = 30;
const STROKE: f32 = 4.0;
const CURL: f32 = 9.0;
/// Branches that lightning breaks off in one storm.
const BRANCHES: u32 = 2;
/// Seconds that a falling star can be seen.
const FALL: f32 = 0.9;

/// The sky over the valley as it is shown right now.
#[derive(Resource, Default)]
pub struct Air {
    pub sky: Sky,
    /// The same, but not only as it is where the player is: under a roof it can still be heard.
    pub outside: Sky,
    /// Brightness of a lightning from 0 to 1, and towards which side it throws the shadows.
    pub flash: f32,
    pub glare: f32,
    /// Where a rainbow ends, while there is one.
    pub rainbow: Option<Vec2>,
}

#[derive(Resource, Default)]
struct Storm {
    next: f32,
    /// Seconds since the last lightning, and how close it was.
    since: f32,
    strength: f32,
    /// How long it takes until the thunder is here, and what it sounds like.
    thunder: Option<(f32, &'static str, f32)>,
    day: u32,
    branches: u32,
}

/// Something small in the air, by its place in a tile that is a little larger than the view and repeats forever.
#[derive(Component)]
struct Speck {
    kind: Kind,
    at: Vec2,
    share: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Drop,
    Leaf,
    Seed,
    Mist,
}

impl Kind {
    const ALL: [(Self, usize); 4] = [(Self::Drop, 260), (Self::Leaf, 64), (Self::Seed, 70), (Self::Mist, 14)];

    fn amount(self, sky: &Sky) -> f32 {
        match self {
            Self::Drop => sky.rain,
            Self::Leaf => blows(sky.wind),
            Self::Seed => sky.fluff,
            Self::Mist => sky.fog,
        }
    }

    fn alpha(self) -> f32 {
        match self {
            Self::Drop => 0.42,
            Self::Mist => 0.7,
            _ => 1.0,
        }
    }

    /// How far out of sight it starts over.
    fn margin(self) -> f32 {
        if self == Self::Mist { 124.0 } else { 24.0 }
    }

    /// Pixels per second, with y pointing up.
    fn speed(self, wind: f32, share: f32, time: f32) -> Vec2 {
        let phase = share * 60.0;
        match self {
            Self::Drop => Vec2::new(20.0 + 290.0 * wind, -390.0 - 90.0 * wind) * (0.85 + 0.3 * share),
            Self::Leaf => Vec2::new(130.0 + 150.0 * (share * 7.0).fract(), -16.0 + 62.0 * (time * 2.1 + phase).sin()),
            Self::Seed => Vec2::new(9.0 + 16.0 * (share * 7.0).fract() + 7.0 * (time * 0.9 + phase).sin(), 5.0 + 9.0 * (time * 0.7 + phase * 2.0).cos()),
            Self::Mist => Vec2::new(4.0 + 7.0 * share, 0.0),
        }
    }
}

#[derive(Component)]
struct Veil;
/// One stroke of a line that the wind draws.
#[derive(Component)]
struct Breeze(usize, usize);
#[derive(Component)]
struct Puddle(Vec2);
#[derive(Component)]
struct Arch;
#[derive(Component)]
struct Jar;
/// A falling star on its way.
#[derive(Component)]
struct Star {
    from: Vec2,
    to: Vec2,
    age: f32,
    lands: bool,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Air>()
        .init_resource::<Storm>()
        .add_systems(PreUpdate, look)
        .add_systems(PostStartup, spawn)
        .add_systems(Update, (drift, veil, blow, soak, arch))
        .add_systems(Update, ((splash, thunder, stars).run_if(is_alive), reach.run_if(in_state(Mode::World))));
}

fn blows(wind: f32) -> f32 {
    ((wind - 0.35) / 0.55).clamp(0.0, 1.0)
}

fn look(play: Res<Play>, mode: Res<State<Mode>>, moment: Res<Moment>, map: Option<Res<Map>>, player: Query<&Player>, mut air: ResMut<Air>) {
    let away = matches!(**mode, Mode::Loading | Mode::Title | Mode::Story) || moment.0.is_some();
    air.outside = if away { Sky::default() } else { play.sky() };
    let inside = map.as_ref().is_some_and(|map| player.iter().any(|p| map.is_inside(p.at)));
    air.sky = if inside { Sky::default() } else { air.outside };
    let ends = map.filter(|_| air.sky.rainbow > 0.0).and_then(|map| {
        let spots: Vec<Vec2> = map.spots.iter().filter(|s| s.kind == SpotKind::Forage).map(|s| s.stand()).collect();
        spots.get((play.day as usize * 7) % spots.len().max(1)).copied()
    });
    air.rainbow = ends;
}

fn spawn(mut commands: Commands, sheets: Res<Sheets>, map: Res<Map>, mut dice: ResMut<Dice>) {
    let dice = &mut dice.0;
    for (kind, count) in Kind::ALL {
        for i in 0..count {
            let share = i as f32 / count as f32;
            let speck = Speck { kind, at: Vec2::new(dice.range(0.0, 1000.0), dice.range(0.0, 1000.0)), share };
            let mut entity = commands.spawn(speck);
            match kind {
                Kind::Drop => entity.insert((Sprite::from_color(Color::srgb(0.8, 0.9, 1.0), Vec2::new(1.0, 7.0 + 5.0 * (share * 7.0).fract())), Anchor::BOTTOM_CENTER)),
                Kind::Leaf => entity.insert(sheets.looping_from("loose_leaf", ["green", "gold", "red", "green"][i % 4], share)),
                Kind::Seed => entity.insert(sheets.looping_from("seed_fluff", "drift", share)),
                Kind::Mist => entity.insert(sheets.still("fog", 0)),
            };
            let layer = if kind == Kind::Drop { GLOW_LAYER - 30.0 } else { AIR_LAYER + share };
            entity.insert((Transform::from_xyz(0.0, 0.0, layer), Visibility::Hidden));
        }
    }
    commands.spawn((Veil, Sprite::from_color(Color::NONE, VIEW * 2.0), Transform::from_xyz(0.0, 0.0, AIR_LAYER + 2.0), Visibility::Hidden));
    for line in 0..BREEZES {
        for stroke in 0..STROKES {
            commands.spawn((Breeze(line, stroke), Sprite::from_color(Color::NONE, Vec2::new(STROKE, 1.0)), Transform::from_xyz(0.0, 0.0, GLOW_LAYER - 20.0), Visibility::Hidden));
        }
    }
    let mut puddles: Vec<Vec2> = Vec::new();
    for _ in 0..PUDDLES * 20 {
        let at = Vec2::new(dice.range(40.0, map.size.x - 40.0), dice.range(40.0, map.size.y - 40.0)).round();
        let foot = (at.x as i32 - 20, at.y as i32 - 7, at.x as i32 + 20, at.y as i32 + 7);
        let free = map.grid.is_ground(foot) && !map.is_dry(at) && map.footstep(at) != "step_wood";
        if puddles.len() < PUDDLES && free && puddles.iter().all(|p| p.distance(at) > 70.0) && map.spots.iter().all(|s| s.at().distance(at) > 30.0) {
            puddles.push(at);
        }
    }
    for (i, at) in puddles.into_iter().enumerate() {
        commands.spawn((Puddle(at), sheets.still("puddle", i % PUDDLE_KINDS), Transform::from_xyz(at.x, -at.y, FLOOR - 0.1), Visibility::Hidden));
    }
    let mut arch = sheets.still("rainbow", 0);
    arch.color = Color::NONE;
    commands.spawn((Arch, arch, Anchor::BOTTOM_CENTER, Transform::default(), Visibility::Hidden));
    commands.spawn((Jar, sheets.looping("jar", "glint"), Transform::default(), Visibility::Hidden));
}

fn shown(visible: bool) -> Visibility {
    if visible { Visibility::Inherited } else { Visibility::Hidden }
}

fn drift(time: Res<Time>, map: Res<Map>, air: Res<Air>, camera: Single<&Transform, (With<Eye>, Without<Speck>)>, mut specks: Query<(&mut Speck, &mut Transform, &mut Visibility, &mut Sprite)>) {
    let (dt, now) = (time.delta_secs(), time.elapsed_secs());
    for (mut speck, mut transform, mut visibility, mut sprite) in &mut specks {
        let more = (speck.kind.amount(&air.sky) - speck.share) * 9.0;
        visibility.set_if_neq(shown(more > 0.0));
        if more <= 0.0 {
            continue;
        }
        let tile = VIEW + 2.0 * speck.kind.margin();
        let corner = camera.translation.truncate() - tile / 2.0;
        let speed = speck.kind.speed(air.sky.wind, speck.share, now);
        speck.at += speed * dt;
        let at = corner + (speck.at - corner).rem_euclid(tile);
        transform.translation = at.extend(transform.translation.z);
        if speck.kind == Kind::Drop {
            transform.rotation = Quat::from_rotation_z(-(speed.x / speed.y).atan());
        }
        let covered = speck.kind != Kind::Mist && map.is_dry(Vec2::new(at.x, -at.y));
        sprite.color.set_alpha(if covered { 0.0 } else { speck.kind.alpha() * more.min(1.0) });
    }
}

/// Fog swallows the colours.
fn veil(air: Res<Air>, camera: Single<&Transform, (With<Eye>, Without<Veil>)>, veil: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<Veil>>) {
    let (mut sprite, mut transform, mut visibility) = veil.into_inner();
    visibility.set_if_neq(shown(air.sky.fog > 0.0));
    if air.sky.fog > 0.0 {
        sprite.color = Color::srgba(0.84, 0.89, 0.93, 0.3 * air.sky.fog);
        transform.translation = camera.translation.truncate().extend(transform.translation.z);
    }
}

/// The wind writes a line with a curl in it, far enough to be read, and lets it go.
fn blow(time: Res<Time>, air: Res<Air>, camera: Single<&Transform, (With<Eye>, Without<Breeze>)>, mut dice: ResMut<Dice>, mut lines: Local<[(u32, Vec2, f32); BREEZES]>, mut strokes: Query<(&Breeze, &mut Sprite, &mut Transform, &mut Visibility)>) {
    let strength = blows(air.sky.wind);
    let round = |line: usize| time.elapsed_secs() * 0.36 + line as f32 * 0.37;
    if strength > 0.0 {
        for (line, (last, start, curl)) in lines.iter_mut().enumerate() {
            let now = round(line) as u32 + 1;
            if *last != now {
                let offset = Vec2::new(dice.0.range(-0.6, 0.1), dice.0.range(-0.45, 0.45)) * VIEW;
                (*last, *start, *curl) = (now, camera.translation.truncate() + offset, dice.0.range(90.0, 170.0));
            }
        }
    }
    for (&Breeze(line, stroke), mut sprite, mut transform, mut visibility) in &mut strokes {
        let part = round(line).fract();
        let along = part * 420.0 - stroke as f32 * STROKE;
        visibility.set_if_neq(shown(strength > 0.0 && along > 0.0));
        if strength == 0.0 || along <= 0.0 {
            continue;
        }
        let (_, start, curl) = lines[line];
        let turned = ((along - curl) / CURL).clamp(0.0, TAU);
        let straight = along - turned * CURL;
        let at = Vec2::new(straight + CURL * turned.sin(), CURL * (1.0 - turned.cos()) + 5.0 * (straight / 34.0).sin());
        transform.translation = (start + at).extend(transform.translation.z);
        transform.rotation = Quat::from_rotation_z(turned);
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.5 * strength * (part * PI).sin() * (1.0 - stroke as f32 / STROKES as f32));
    }
}

/// Puddles come and go with the rain, and are there to be stepped into.
fn soak(air: Res<Air>, mode: Res<State<Mode>>, player: Single<&Player>, mut puddles: Query<(&Puddle, &mut Sprite, &mut Visibility)>, mut last: Local<f32>, mut stepped: Local<f32>, time: Res<Time>, mut fx: Fx) {
    let wet = (air.sky.wet * 20.0).round() / 20.0;
    if *last != wet {
        *last = wet;
        for (_, mut sprite, mut visibility) in &mut puddles {
            visibility.set_if_neq(shown(wet > 0.0));
            sprite.color.set_alpha(wet);
        }
    }
    *stepped -= time.delta_secs();
    if wet < 0.4 || **mode != Mode::World || *stepped > 0.0 || player.velocity.length() < 20.0 {
        return;
    }
    if puddles.iter().any(|(puddle, ..)| ((player.at - puddle.0) / Vec2::new(16.0, 7.0)).length() < 1.0) {
        *stepped = 0.26;
        fx.ring(player.at + Vec2::Y * 7.0, "ring");
        fx.puff(Puff::Water, player.at, 1.0, 5);
        fx.sounds.play_at("splash", 0.2, 1.7);
    }
}

fn splash(time: Res<Time>, map: Res<Map>, air: Res<Air>, camera: Single<&Transform, With<Eye>>, mut owed: Local<f32>, mut fx: Scenery) {
    *owed += air.sky.rain * SPLASHES * time.delta_secs();
    while *owed > 1.0 {
        *owed -= 1.0;
        let offset = Vec2::new(fx.dice.0.range(-0.5, 0.5), fx.dice.0.range(-0.5, 0.5)) * VIEW;
        let at = camera.translation.truncate() + offset;
        let at = Vec2::new(at.x, -at.y);
        if !map.is_dry(at) {
            fx.ring(at, "drop");
        }
    }
}

/// First the light, then the sound. Close ones hit a tree.
fn thunder(time: Res<Time>, map: Res<Map>, player: Single<&Player>, mut air: ResMut<Air>, mut storm: ResMut<Storm>, party: Res<Party>, mut play: ResMut<Play>, mut fx: Scenery) {
    let dt = time.delta_secs();
    storm.since += dt;
    let again = storm.since - 0.13;
    let flicker = (-storm.since * 10.0).exp() + if again > 0.0 { 0.6 * (-again * 7.0).exp() } else { 0.0 };
    air.flash = if storm.strength > 0.0 && flicker > 0.01 { storm.strength * flicker } else { 0.0 };
    if let Some((left, sound, volume)) = &mut storm.thunder {
        *left -= dt;
        if *left <= 0.0 {
            fx.sounds.play_at(sound, *volume, 1.0);
            if *sound == "thunder_crack" {
                fx.shake.0 = 0.35;
            }
            storm.thunder = None;
        }
    }
    if air.sky.thunder < 0.2 {
        return;
    }
    storm.next -= dt * air.sky.thunder;
    if storm.next > 0.0 {
        return;
    }
    storm.next = fx.dice.0.range(5.0, 13.0);
    storm.since = 0.0;
    air.glare = fx.dice.0.range(-1.6, 1.6);
    let near = |at: Vec2| {
        let gap = (at - player.at).abs();
        gap.length() > 52.0 && gap.x < VIEW.x * 0.42 && gap.y < VIEW.y * 0.4
    };
    let trees: Vec<Vec2> = map.things.iter().filter(|t| t.thing == Thing::Tree && near(t.at)).map(|t| t.at).collect();
    if trees.is_empty() || fx.dice.0.unit() < 0.45 {
        let far = fx.dice.0.unit();
        storm.strength = 0.7 - 0.45 * far;
        let sound = if far < 0.5 { "thunder_near" } else { "thunder_far" };
        storm.thunder = Some((0.5 + 2.0 * far, sound, 1.0 - 0.4 * far));
        return;
    }
    let at = fx.dice.0.choose(&trees);
    storm.strength = 1.0;
    storm.thunder = Some((0.1, "thunder_crack", 1.0));
    bolt(&mut fx, Vec2::new(at.x, 46.0 - at.y));
    fx.puff(Puff::Spark, at, 46.0, 24);
    fx.puff(Puff::Leaf, at, 40.0, 16);
    if storm.day != play.day {
        (storm.day, storm.branches) = (play.day, 0);
    }
    if storm.branches < BRANCHES && !party.is_visiting() {
        storm.branches += 1;
        play.strike((at + Vec2::new(12.0, 9.0)).into());
    }
}

/// A crooked line from above the picture down to a place in it, with a few twigs.
fn bolt(fx: &mut Scenery, end: Vec2) {
    let mut at = end;
    let stroke = |fx: &mut Scenery, from: Vec2, to: Vec2, width: f32, fade: f32| {
        let way = to - from;
        let transform = Transform::from_translation(((from + to) / 2.0).extend(GLOW_LAYER + 5.0)).with_rotation(Quat::from_rotation_z(way.to_angle()));
        fx.commands.spawn((Sprite::from_color(BOLT, Vec2::new(way.length() + 1.0, width)), transform, Fading(fade)));
    };
    while at.y < end.y + VIEW.y {
        let next = at + Vec2::new(fx.dice.0.range(-17.0, 17.0), fx.dice.0.range(12.0, 26.0));
        stroke(fx, at, next, 2.0, 2.6);
        if fx.dice.0.unit() < 0.3 {
            let side = Vec2::new(fx.dice.0.range(-26.0, 26.0), fx.dice.0.range(-24.0, -10.0));
            stroke(fx, next, next + side, 1.0, 4.0);
            stroke(fx, next + side, next + side * 1.7 + Vec2::X * 6.0, 1.0, 5.0);
        }
        at = next;
    }
}

fn arch(play: Res<Play>, air: Res<Air>, mut arch: Query<(&mut Sprite, &mut Transform, &mut Visibility), (With<Arch>, Without<Jar>)>, mut jar: Query<(&mut Transform, &mut Visibility), With<Jar>>) {
    for (mut sprite, mut transform, mut visibility) in &mut arch {
        visibility.set_if_neq(shown(air.rainbow.is_some()));
        if let Some(at) = air.rainbow {
            transform.translation = Vec3::new(at.x, -at.y, AIR_LAYER - 1.0);
            sprite.color = Color::srgba(1.0, 1.0, 1.0, air.sky.rainbow);
        }
    }
    for (mut transform, mut visibility) in &mut jar {
        visibility.set_if_neq(shown(air.rainbow.is_some() && play.awaits_rainbow()));
        if let Some(at) = air.rainbow {
            transform.translation = place(at);
        }
    }
}

/// Whoever gets to the end of the rainbow finds the jar.
fn reach(air: Res<Air>, mut player: Single<&mut Player>, mut play: ResMut<Play>, mut fx: Fx) {
    let Some(at) = air.rainbow.filter(|at| at.distance(player.at) < 17.0 && play.awaits_rainbow()) else { return };
    let coins = play.end_rainbow();
    fx.sounds.play("wish");
    fx.sounds.play("coin");
    fx.puff(Puff::Spark, at, 12.0, 40);
    fx.puff(Puff::Petal, at, 24.0, 24);
    fx.say(at, tr!("rainbow-end"));
    fx.gain(at, "coin", coins);
    player.cheer = 1.6;
}

fn stars(
    time: Res<Time>,
    map: Res<Map>,
    air: Res<Air>,
    camera: Single<&Transform, (With<Eye>, Without<Star>)>,
    player: Single<&Player>,
    party: Res<Party>,
    mut play: ResMut<Play>,
    mut falling: Query<(Entity, &mut Star, &mut Transform)>,
    mut next: Local<f32>,
    mut fx: Scenery,
) {
    let dt = time.delta_secs();
    for (entity, mut star, mut transform) in &mut falling {
        star.age += dt / FALL;
        transform.translation = star.from.lerp(star.to, star.age).extend(transform.translation.z);
        if star.age < 1.0 {
            continue;
        }
        fx.commands.entity(entity).despawn();
        if star.lands {
            let at = Vec2::new(star.to.x, -star.to.y);
            play.land_meteor(at.into());
            fx.sounds.play("rock_break");
            fx.sounds.play_at("star3", 0.8, 0.7);
            fx.shake.0 = 0.4;
            fx.puff(Puff::Ember, at, 4.0, 34);
            fx.puff(Puff::Dust, at, 2.0, 22);
            fx.puff(Puff::Smoke, at, 6.0, 8);
        }
    }
    if air.sky.meteors < 0.3 {
        return;
    }
    *next -= dt * air.sky.meteors;
    if *next > 0.0 {
        return;
    }
    *next = fx.dice.0.range(1.2, 5.0);
    let landing = (play.awaits_meteor() && !party.is_visiting()).then(|| {
        let around = Vec2::from_angle(fx.dice.0.range(0.0, TAU)) * fx.dice.0.range(60.0, 105.0);
        player.at + around
    });
    let landing = landing.filter(|at| map.grid.is_ground((at.x as i32 - 8, at.y as i32 - 8, at.x as i32 + 8, at.y as i32 + 8)) && !map.is_dry(*at));
    let to = match landing {
        Some(at) => Vec2::new(at.x, -at.y),
        None => camera.translation.truncate() + Vec2::new(fx.dice.0.range(-0.6, 0.3), fx.dice.0.range(0.05, 0.4)) * VIEW,
    };
    let way = Vec2::new(-190.0, -150.0) * if landing.is_some() { 1.3 } else { 0.9 };
    let turn = Quat::from_rotation_z(way.to_angle());
    let tail = |far: f32, long: f32, alpha: f32| (Sprite::from_color(Color::srgba(0.86, 0.92, 1.0, alpha), Vec2::new(long, 1.0)), Transform::from_xyz(-far, 0.0, -0.1));
    let head = if landing.is_some() { 3.0 } else { 2.0 };
    fx.commands.spawn((
        Star { from: to - way, to, age: 0.0, lands: landing.is_some() },
        Sprite::from_color(Color::WHITE, Vec2::splat(head)),
        Transform::from_translation((to - way).extend(GLOW_LAYER + 5.0)).with_rotation(turn),
        children![tail(8.0, 14.0, 0.8), tail(22.0, 16.0, 0.45), tail(38.0, 18.0, 0.2)],
    ));
}
