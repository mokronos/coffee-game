//! A scripted player for checking the game without a person:
//! `COFFEE_DEMO=<folder> COFFEE_PART=<tour|farm|cafe|soak> cargo dev` plays one part with real key presses,
//! saves screenshots, logs frame rate and memory, and quits. Its save lives in the same folder, so use an empty one for each run.

use std::collections::VecDeque;

use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use coffee_sim::{
    beans::{Beans, Form, Pantry, RoastLevel, Variety},
    guests::VILLAGERS,
};

use crate::{
    Mode, Play,
    games::pour::{Autopilot, Hand},
    guests::{Guest, Phase},
    player::Player,
    world::{Map, SpotKind},
};

/// Runs every frame with the seconds since it started, until it returns true.
type Step = Box<dyn FnMut(&mut World, f32) -> bool + Send + Sync>;

#[derive(Resource)]
struct Script {
    steps: VecDeque<Step>,
    time: f32,
    total: f32,
}

const LIMIT_SECONDS: f32 = 75.0;

pub fn plugin(app: &mut App) {
    if std::env::var_os("COFFEE_DEMO").is_none() {
        return;
    }
    let steps = match std::env::var("COFFEE_PART").as_deref() {
        Ok("farm") => farm(),
        Ok("cafe") => cafe(),
        Ok("soak") => soak(),
        _ => tour(),
    };
    app.insert_resource(Script { steps: steps.into(), time: 0.0, total: 0.0 })
        .insert_resource(Autopilot)
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_systems(PreUpdate, run.after(bevy::input::InputSystems));
}

fn run(world: &mut World) {
    let dt = world.resource::<Time<Real>>().delta_secs();
    world.resource_scope(|world, mut script: Mut<Script>| {
        script.time += dt;
        script.total += dt;
        let time = script.time;
        let Some(step) = script.steps.front_mut() else {
            info!("demo finished after {:.0} s", script.total);
            world.write_message(AppExit::Success);
            return;
        };
        if step(world, time) {
            script.steps.pop_front();
            script.time = 0.0;
        } else if script.total > LIMIT_SECONDS {
            error!("demo stuck with {} steps left in {:?}", script.steps.len(), world.resource::<State<Mode>>().get());
            world.write_message(AppExit::error());
        }
    });
}

fn key(world: &mut World, key: KeyCode, down: bool) {
    let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
    if down { keys.press(key) } else { keys.release(key) }
}

fn wait(seconds: f32) -> Step {
    Box::new(move |_, t| t >= seconds)
}

fn hold(code: KeyCode, seconds: f32) -> Step {
    Box::new(move |world, t| {
        key(world, code, t < seconds);
        t >= seconds
    })
}

fn tap(code: KeyCode) -> Step {
    hold(code, 0.06)
}

/// Presses a key for part of every beat, as a careful player would.
fn pulse(code: KeyCode, beat: f32, share: f32, seconds: f32) -> Step {
    Box::new(move |world, t| {
        key(world, code, t < seconds && t % beat < beat * share);
        t >= seconds
    })
}

fn act(mut change: impl FnMut(&mut World) + Send + Sync + 'static) -> Step {
    Box::new(move |world, _| {
        change(world);
        true
    })
}

fn until(mode: Mode) -> Step {
    Box::new(move |world, _| *world.resource::<State<Mode>>().get() == mode)
}

fn shot(name: &'static str) -> Step {
    act(move |world| {
        let fps = world.resource::<DiagnosticsStore>().get(&FrameTimeDiagnosticsPlugin::FPS).and_then(|d| d.smoothed()).unwrap_or(0.0);
        let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        let memory: f32 = status.lines().find_map(|l| l.strip_prefix("VmRSS:")?.trim().strip_suffix(" kB")?.parse().ok()).unwrap_or(0.0);
        info!("demo {name}: {fps:.0} fps, {:.0} MB", memory / 1024.0);
        let folder = std::env::var("COFFEE_DEMO").unwrap_or_default();
        world.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{folder}/{name}.png")));
    })
}

fn put(world: &mut World, at: Vec2) {
    let mut player = world.query::<&mut Player>();
    player.single_mut(world).expect("there is a player").at = at;
}

fn jump(kind: SpotKind, index: usize) -> Step {
    act(move |world| {
        let at = world.resource::<Map>().spot(kind, index).stand();
        put(world, at);
    })
}

/// Walks with the arrow keys along the path a guest would take.
fn walk(kind: SpotKind, index: usize) -> Step {
    use KeyCode::*;
    let mut path: Option<Vec<Vec2>> = None;
    Box::new(move |world, _| {
        let mut player = world.query::<&Player>();
        let at = player.single(world).expect("there is a player").at;
        let map = world.resource::<Map>();
        let path = path.get_or_insert_with(|| map.path(at, map.spot(kind, index).stand()));
        while path.first().is_some_and(|p| p.distance(at) < 5.0) {
            path.remove(0);
        }
        let delta = path.first().map_or(Vec2::ZERO, |p| *p - at);
        for (code, down) in [(ArrowRight, delta.x > 2.5), (ArrowLeft, delta.x < -2.5), (ArrowDown, delta.y > 2.5), (ArrowUp, delta.y < -2.5)] {
            key(world, code, down);
        }
        path.is_empty()
    })
}

fn hour(hour: f32) -> Step {
    act(move |world| world.resource_mut::<Play>().hour = hour)
}

fn check(what: &'static str, holds: impl Fn(&Play) -> bool + Send + Sync + 'static) -> Step {
    act(move |world| {
        if holds(world.resource::<Play>()) {
            info!("demo check passed: {what}");
        } else {
            error!("demo check FAILED: {what}");
        }
    })
}

fn tour() -> Vec<Step> {
    use KeyCode::*;
    let mut steps = vec![
        until(Mode::World), hour(9.0), wait(2.0), shot("tour_home"), hold(KeyS, 0.7), act(|w| key(w, ShiftLeft, true)), act(|w| key(w, KeyD, true)), wait(0.8), shot("tour_sprint"),
        tap(Space), wait(0.03), shot("tour_dash"), wait(0.6), act(|w| key(w, ShiftLeft, false)), act(|w| key(w, KeyD, false)),
    ];
    let places: [(&'static str, SpotKind, usize); 7] = [
        ("tour_cafe", SpotKind::Queue, 1), ("tour_terrace", SpotKind::Cat, 0), ("tour_field", SpotKind::Plot, 2), ("tour_mill", SpotKind::Wash, 0), ("tour_patio", SpotKind::Bed, 0),
        ("tour_forest", SpotKind::Wild, 1), ("tour_market", SpotKind::Market, 0),
    ];
    for (name, kind, index) in places {
        steps.extend([jump(kind, index), wait(1.3), shot(name)]);
    }
    steps.extend([jump(SpotKind::Cat, 0), hour(18.7), wait(1.4), shot("tour_evening"), hour(21.5), wait(1.0), shot("tour_night"), wait(0.5)]);
    steps
}

/// A busy day at ten times the speed, to see whether memory stays flat.
fn soak() -> Vec<Step> {
    let mut steps = vec![
        until(Mode::World), jump(SpotKind::Queue, 1), wait(1.0), shot("soak_start"),
        act(|w| {
            w.resource_mut::<Play>().open = true;
            w.resource_mut::<Time<Virtual>>().set_relative_speed(10.0);
        }),
    ];
    for name in ["soak_1", "soak_2", "soak_3", "soak_4"] {
        steps.extend([wait(12.0), shot(name)]);
    }
    steps
}

fn farm() -> Vec<Step> {
    use KeyCode::*;
    vec![
        until(Mode::World), wait(1.0), act(|w| w.resource_mut::<Play>().pantry = Pantry::default()), jump(SpotKind::Plot, 3), wait(0.4),
        hold(KeyE, 0.45), shot("farm_water"), wait(0.5), check("the third bush was watered", |p| p.plots[3].watered),
        walk(SpotKind::Plot, 4), tap(KeyE), wait(0.6), check("a seed was planted", |p| p.plots[4].bush.is_some()),
        walk(SpotKind::Plot, 1), tap(KeyE), until(Mode::Pick), wait(1.5), shot("farm_pick_start"), pulse(Space, 1.15, 0.2, 5.2), shot("farm_pick"), pulse(Space, 1.0, 0.2, 9.0),
        wait(0.6), shot("farm_pick_done"), tap(KeyE), until(Mode::World), check("cherries are in the bag", |p| p.pantry.count(|f| f == Form::Cherry) >= 8),
        jump(SpotKind::Wash, 0), wait(0.5), tap(KeyE), until(Mode::Wash), hold(Space, 0.85), pulse(Space, 0.3, 0.5, 3.0), shot("farm_wash"), pulse(Space, 0.3, 0.5, 9.0),
        shot("farm_wash_done"), tap(KeyE), until(Mode::World), check("the beans are washed", |p| p.pantry.count(|f| f == Form::Washed) >= 8),
        jump(SpotKind::Bed, 0), wait(0.4), tap(KeyE), wait(0.9), shot("farm_bed"), check("the bed is full", |p| p.beds[0].beans.is_some()),
        act(|w| w.resource_mut::<Play>().pass(1.8)), wait(0.3), tap(KeyE), wait(0.45), shot("farm_rake"), wait(0.4), check("the beans were turned", |p| p.beds[0].still_hours < 0.5),
        act(|w| w.resource_mut::<Play>().beds[0].dryness = 1.0), wait(0.3), tap(KeyE), wait(0.7), check("green beans are in the bag", |p| p.pantry.count(|f| f == Form::Green) >= 8),
        jump(SpotKind::Roast, 0), wait(0.5), tap(KeyE), until(Mode::Roast), hold(Space, 4.2), pulse(Space, 0.4, 0.42, 5.0), shot("farm_roast"), pulse(Space, 0.4, 0.42, 3.5),
        tap(KeyE), wait(0.6), shot("farm_roast_done"), tap(KeyE), until(Mode::World), check("roasted beans are in the bag", |p| p.pantry.count(|f| matches!(f, Form::Roasted(_))) >= 8),
        wait(0.3),
    ]
}

/// Waits for a guest in a phase, optionally steps next to them.
fn meet(phase: fn(Phase) -> bool, offset: Vec2) -> Step {
    Box::new(move |world, _| {
        let mut guests = world.query::<&Guest>();
        let Some(at) = guests.iter(world).find(|g| phase(g.phase)).map(|g| g.at) else { return false };
        put(world, at + offset);
        true
    })
}

/// Pours a tulip.
fn pour() -> Step {
    Box::new(|world, p| {
        let (at, pouring, lifted) = match p {
            p if p < 0.4 => (Vec2::new(0.3, 0.0), false, true),
            p if p < 4.2 => (Vec2::from_angle(p * 3.0) * 0.3, true, true),
            p if p < 4.6 => (Vec2::new(0.0, 0.3), false, false),
            p if p < 5.7 => (Vec2::new(0.0, 0.3), true, false),
            p if p < 6.1 => (Vec2::new(0.0, -0.05), false, false),
            p if p < 7.2 => (Vec2::new(0.0, -0.05), true, false),
            p if p < 7.6 => (Vec2::new(0.0, -0.42), false, false),
            p if p < 8.7 => (Vec2::new(0.0, -0.42), true, false),
            p if p < 9.1 => (Vec2::new(0.0, -0.65), false, true),
            p if p < 10.0 => (Vec2::new(0.0, -0.65 + 1.45 * (p - 9.1) / 0.9), true, true),
            _ => (Vec2::new(0.0, 0.8), false, true),
        };
        let mut hand = world.resource_mut::<Hand>();
        (hand.at, hand.pouring, hand.lifted) = (at, pouring, lifted);
        p > 10.3
    })
}

fn cafe() -> Vec<Step> {
    use KeyCode::*;
    vec![
        until(Mode::World),
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            play.hour = VILLAGERS[0].hour;
            for (variety, roast) in [(Variety::Cloud, RoastLevel::Light), (Variety::Ember, RoastLevel::Dark)] {
                play.pantry.add(Beans { variety, form: Form::Roasted(roast), quality: 0.9, amount: 5 });
            }
        }),
        jump(SpotKind::Sign, 0), wait(0.8), tap(KeyE), wait(0.4), shot("cafe_open"), check("the cafe is open", |p| p.open),
        // Skip the walk across the valley.
        Box::new(|world, _| {
            let queue = world.resource::<Map>().spot(SpotKind::Queue, 0).at();
            let mut guests = world.query::<&mut Guest>();
            let Some(mut guest) = guests.iter_mut(world).next() else { return false };
            guest.at = queue + Vec2::Y * 40.0;
            guest.path = vec![queue];
            true
        }),
        Box::new(|world, t| {
            let speed = if t < 1.6 { 6.0 } else { 1.0 };
            world.resource_mut::<Time<Virtual>>().set_relative_speed(speed);
            t >= 1.6
        }),
        meet(|p| p == Phase::Ordering, Vec2::new(0.0, -62.0)), wait(1.0), shot("cafe_queue"), tap(KeyE), until(Mode::Talk), wait(1.6), shot("cafe_talk"), tap(KeyE), until(Mode::World),
        wait(0.3), walk(SpotKind::Brew, 0), wait(0.2), tap(KeyE), until(Mode::Brew), wait(0.8), shot("cafe_menu"), tap(KeyE), wait(0.3),
        hold(Space, 2.62), wait(0.2), shot("cafe_tamp"), wait(0.35), tap(Space), wait(5.0), shot("cafe_shot"), tap(Space), until(Mode::Pour), pour(), shot("cafe_pour"), tap(KeyE), wait(0.8),
        shot("cafe_latte"), tap(KeyE), until(Mode::World), check("a latte is in your hands", |p| p.cup.is_some()), wait(0.5), hold(KeyD, 0.4), shot("cafe_carry"),
        meet(|p| p == Phase::Waiting, Vec2::new(0.0, 16.0)), wait(1.0), tap(KeyE), wait(0.6), shot("cafe_serve"), check("the guest paid", |p| p.today.cups == 1 && p.coins > 25), wait(0.8),
        jump(SpotKind::Market, 0), wait(0.4), tap(KeyE), until(Mode::Market), wait(0.4), tap(KeyE), wait(0.2), shot("cafe_market"), check("milk was bought", |p| p.milk == 4), tap(Escape),
        until(Mode::World), jump(SpotKind::Home, 0), wait(0.4), tap(KeyE), until(Mode::Night), wait(1.4), shot("cafe_night"), tap(KeyE), until(Mode::World), wait(0.5),
        check("a new day began", |p| p.day == 2 && p.hour < 7.0),
        check("the save holds the new day", |p| crate::save::load().day == 2 && crate::save::load().coins == p.coins),
    ]
}
