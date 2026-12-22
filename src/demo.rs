//! A scripted player for checking the game without a person:
//! `COFFEE_DEMO=<folder> COFFEE_PART=<tour|farm|beans|cafe|craft|gadgets|story|paper|festival|soak> cargo dev` plays one part with real key presses,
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
    material::Material,
    story::Wish,
};

use crate::{
    Mode, Play,
    controls::{self, Control, Controls},
    games::{Outcome, pour::{Autopilot, Hand}},
    guests::{Guest, Phase},
    list,
    player::Player,
    settings::Settings,
    world::{Map as Valley, SpotKind},
};

/// Runs every frame with the seconds since it started, until it returns true.
type Step = Box<dyn FnMut(&mut World, f32) -> bool + Send + Sync>;

#[derive(Resource)]
struct Script {
    steps: VecDeque<Step>,
    time: f32,
    total: f32,
}

/// No step takes longer than this unless something is broken.
const LIMIT_SECONDS: f32 = 22.0;

/// What a script must see to play well: how far the hands are off the line, whether the hammer is above the nail, and how many nails are in.
#[derive(Resource, Default)]
pub struct Eyes(pub f32, pub bool, pub usize);

pub fn plugin(app: &mut App) {
    if std::env::var_os("COFFEE_DEMO").is_none() {
        return;
    }
    let steps = match std::env::var("COFFEE_PART").as_deref() {
        Ok("farm") => farm(),
        Ok("beans") => beans(),
        Ok("cafe") => cafe(),
        Ok("craft") => craft(),
        Ok("gadgets") => gadgets(),
        Ok("story") => story(),
        Ok("paper") => paper(),
        Ok("festival") => festival(),
        Ok("soak") => soak(),
        _ => tour(),
    };
    app.insert_resource(Script { steps: steps.into(), time: 0.0, total: 0.0 })
        .insert_resource(Autopilot)
        .init_resource::<Eyes>()
        .insert_resource(Settings { text_speed: 3, ..default() })
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_systems(PreUpdate, run.after(controls::read).before(list::steer));
}

fn run(world: &mut World) {
    let dt = world.resource::<Time<Real>>().delta_secs();
    world.resource_scope(|world, mut script: Mut<Script>| {
        script.time += dt;
        script.total += dt;
        let time = script.time;
        let Some(step) = script.steps.front_mut() else {
            // The last screenshot still has to reach the disk.
            if time > 0.6 {
                info!("demo finished after {:.0} s", script.total);
                world.write_message(AppExit::Success);
            }
            return;
        };
        if step(world, time) {
            script.steps.pop_front();
            script.time = 0.0;
        } else if script.time > LIMIT_SECONDS {
            error!("demo stuck with {} steps left in {:?}", script.steps.len(), world.resource::<State<Mode>>().get());
            world.write_message(AppExit::error());
        }
    });
}

fn key(world: &mut World, key: Control, down: bool) {
    let mut keys = world.resource_mut::<Controls>();
    if down { keys.press(key) } else { keys.release(key) }
}

fn wait(seconds: f32) -> Step {
    Box::new(move |_, t| t >= seconds)
}

/// Even in a very long frame the press comes first and the release later.
fn hold(code: Control, seconds: f32) -> Step {
    let mut pressed = false;
    Box::new(move |world, t| {
        let over = pressed && t >= seconds;
        pressed = true;
        key(world, code, !over);
        over
    })
}

fn tap(code: Control) -> Step {
    hold(code, 0.06)
}

/// Presses a key for part of every beat, as a careful player would.
fn pulse(code: Control, beat: f32, share: f32, seconds: f32) -> Step {
    Box::new(move |world, t| {
        key(world, code, t < seconds && t % beat < beat * share);
        t >= seconds
    })
}

/// Presses a key for part of every beat until the game shows its result, then reads it.
fn play_out(code: Control, beat: f32, share: f32) -> Step {
    Box::new(move |world, t| {
        let over = !world.query::<&Outcome>().iter(world).next().is_none();
        key(world, code, !over && t % beat < beat * share);
        over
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
        let at = world.resource::<Valley>().spot(kind, index).stand();
        put(world, at);
    })
}

/// Walks with the arrow keys along the path a guest would take.
fn walk(kind: SpotKind, index: usize) -> Step {
    use Control::*;
    let mut path: Option<Vec<Vec2>> = None;
    Box::new(move |world, _| {
        let mut player = world.query::<&Player>();
        let at = player.single(world).expect("there is a player").at;
        let map = world.resource::<Valley>();
        let path = path.get_or_insert_with(|| map.path(at, map.spot(kind, index).stand()));
        while path.first().is_some_and(|p| p.distance(at) < 5.0) {
            path.remove(0);
        }
        let delta = path.first().map_or(Vec2::ZERO, |p| *p - at);
        for (code, down) in [(Right, delta.x > 2.5), (Left, delta.x < -2.5), (Down, delta.y > 2.5), (Up, delta.y < -2.5)] {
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

/// From the title through the skipped intro, as somebody who knows everything already.
fn start() -> Vec<Step> {
    vec![
        until(Mode::Title),
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            let finds = Material::ALL.map(Material::id);
            ["cherry", "washed", "green", "roasted", "cup", "furniture", "seed"].into_iter().chain(finds).for_each(|thing| play.learn(thing));
        }),
        wait(0.4), tap(Control::Use), until(Mode::Story), wait(0.3), tap(Control::Back), until(Mode::World), wait(0.2),
    ]
}

fn after_start(steps: Vec<Step>) -> Vec<Step> {
    start().into_iter().chain(steps).collect()
}

fn story() -> Vec<Step> {
    use Control::*;
    let mut steps = vec![until(Mode::Title), wait(1.5), shot("story_title"), tap(Down), tap(Use), wait(0.4), shot("story_settings"), tap(Back), wait(0.3), tap(Use), until(Mode::Story)];
    for name in ["story_1", "story_2", "story_3", "story_4", "story_5", "story_6"] {
        steps.extend([wait(1.0), shot(name), tap(Use)]);
    }
    steps.extend([until(Mode::Talk), wait(0.6), shot("story_note"), tap(Use), until(Mode::World), wait(3.0), shot("story_world")]);
    steps
}

fn paper() -> Vec<Step> {
    use Control::*;
    after_start(vec![
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            Material::ALL.into_iter().for_each(|m| play.add_materials(m, 4));
            VILLAGERS.iter().for_each(|v| play.befriend(v.id, 90));
        }),
        tap(Journal), until(Mode::Notebook), wait(0.4), shot("notebook_1"), tap(Right), wait(0.3), shot("notebook_2"), tap(Right), wait(0.3), shot("notebook_3"), tap(Right), wait(0.3), shot("notebook_4"),
        tap(Right), wait(0.3), shot("notebook_5"), tap(Back), until(Mode::World), wait(0.3), tap(Map), until(Mode::Chart), wait(0.4), shot("story_map"), tap(Map), until(Mode::World), wait(0.3),
        jump(SpotKind::Board, 0), wait(0.8), tap(Use), until(Mode::Board), wait(0.4), shot("story_board"), tap(Use), wait(0.4), check("a favour was done", |p| p.coins > 20), tap(Back), until(Mode::World),
        wait(0.2), tap(Back), until(Mode::Paused), wait(0.4), shot("story_pause"), tap(Use), until(Mode::World),
        jump(SpotKind::Home, 0), wait(0.4), tap(Use), until(Mode::Talk), check("nobody sleeps in the morning", |p| p.day == 1), wait(0.5), tap(Use), until(Mode::World),
        jump(SpotKind::Bench, 0), wait(0.4), tap(Use), wait(3.0), shot("story_rest"), check("time flies on a bench", |p| p.hour > 6.35), hold(Down, 0.5), wait(0.3), shot("story_up"),
    ])
}

/// Turns with the hands along the outline of the cup.
fn throw() -> Step {
    use Control::*;
    Box::new(|world, t| {
        let off = world.resource::<Eyes>().0;
        key(world, Right, off < -0.015);
        key(world, Left, off > 0.015);
        t > 14.6
    })
}

/// Strikes whenever the hammer is above the nail.
fn strike() -> Step {
    Box::new(|world, t| {
        let above = world.resource::<Eyes>().1;
        key(world, Control::Space, above);
        t > 14.0 || world.resource::<Eyes>().2 >= coffee_sim::craft::NAILS
    })
}

fn craft() -> Vec<Step> {
    use Control::*;
    let give = |w: &mut World| {
        let mut play = w.resource_mut::<Play>();
        Material::ALL.into_iter().for_each(|m| play.add_materials(m, 6));
    };
    after_start(vec![
        hour(8.0),
        // Somewhere there is always clay.
        act(|w| {
            let at = w.resource::<Valley>().spots.iter().find(|s| s.item == Some(Material::Clay)).expect("the bank has clay").stand();
            put(w, at);
        }),
        wait(1.3), shot("craft_bank"), tap(Use), wait(0.9), shot("craft_dig"), check("there is clay in the bag", |p| p.materials(Material::Clay) >= 2), act(give),
        jump(SpotKind::Wheel, 0), wait(0.8), shot("craft_pottery"), tap(Use), until(Mode::Potter), wait(0.3), tap(Down), tap(Down), tap(Right), wait(0.3), shot("craft_menu"), tap(Down), tap(Use),
        until(Mode::Throw), wait(0.2), Box::new(|w, t| throw_until(w, t, 6.0)), shot("craft_wheel"), throw(), wait(0.8), shot("craft_cup"), act(|w| { key(w, Left, false); key(w, Right, false); }), tap(Use), until(Mode::World),
        check("a pot waits in the kiln", |p| p.kiln.pots.len() == 1), check("it is a fine pot", |p| p.kiln.pots.first().is_some_and(|v| v.quality > 0.6)),
        jump(SpotKind::Kiln, 0), wait(0.6), tap(Use), wait(0.8), shot("craft_kiln"), check("the kiln burns", |p| p.kiln.is_burning()), act(|w| w.resource_mut::<Play>().pass(4.1)), wait(0.4), tap(Use), wait(0.7), shot("craft_open"),
        check("the cup is on the shelf", |p| p.cupboard.len() == 1),
        jump(SpotKind::Workbench, 0), wait(0.8), shot("craft_yard"), tap(Use), until(Mode::Carpenter), wait(0.4), shot("craft_plans"), tap(Down), tap(Down), tap(Down), tap(Down), tap(Use), until(Mode::Hammer), wait(0.3),
        Box::new(|w, t| { let above = w.resource::<Eyes>().1; key(w, Control::Space, above); t > 2.6 }), shot("craft_hammer"), strike(), wait(1.2), shot("craft_table"), act(|w| key(w, Space, false)), tap(Use), until(Mode::World),
        check("the table is in the store room", |p| p.storage.len() == 1),
        jump(SpotKind::Queue, 1), wait(0.8), tap(Build), until(Mode::Decorate), wait(0.4), shot("craft_decorate"), tap(Swap), wait(0.2), tap(Color), wait(0.2), hold(Down, 0.9), wait(0.3), shot("craft_place"),
        // Look for a free place.
        Box::new(|world, t| {
            key(world, Use, t % 0.24 < 0.06);
            key(world, Down, t % 0.24 > 0.12 && t % 0.24 < 0.18);
            world.resource::<Play>().storage.is_empty() && world.resource::<Play>().decor.len() > coffee_sim::decor::starting().len() || t > 6.0
        }),
        act(|w| { key(w, Use, false); key(w, Down, false); }), wait(0.3), shot("craft_placed"), check("the table stands in the cafe", |p| p.decor.len() == coffee_sim::decor::starting().len() + 1), tap(Back), until(Mode::World),
    ])
}

fn gadgets() -> Vec<Step> {
    after_start(vec![
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            play.upgrades.extend(coffee_sim::game::Upgrade::ALL);
            play.plots.resize(15, Default::default());
            play.beds.resize(3, Default::default());
        }),
        jump(SpotKind::Well, 0), hour(6.5), wait(1.2), shot("gadget_pump"), hour(10.0), jump(SpotKind::Wash, 0), wait(1.2), shot("gadget_mill"), jump(SpotKind::Bed, 1), wait(1.2), shot("gadget_beds"),
        jump(SpotKind::Roast, 0), wait(1.2), shot("gadget_roaster"), jump(SpotKind::Brew, 0), wait(1.2), shot("gadget_cafe"),
    ])
}

fn throw_until(world: &mut World, t: f32, end: f32) -> bool {
    let off = world.resource::<Eyes>().0;
    key(world, Control::Right, off < -0.015);
    key(world, Control::Left, off > 0.015);
    t > end
}

fn festival() -> Vec<Step> {
    use Control::*;
    let mut steps = after_start(vec![
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            play.granted.extend(Wish::ALL);
            play.hour = 20.5;
        }),
        jump(SpotKind::Stones, 0), wait(1.5), shot("festival_stones"), tap(Use), until(Mode::Story),
    ]);
    for name in ["festival_1", "festival_2", "festival_3", "festival_4", "festival_5", "festival_6"] {
        steps.extend([wait(2.4), shot(name), tap(Use)]);
    }
    steps.extend([until(Mode::World), wait(0.6), shot("festival_after"), check("the festival has been seen", |p| p.festival_seen)]);
    steps
}

fn tour() -> Vec<Step> {
    use Control::*;
    let mut steps = after_start(vec![
        hour(9.0), wait(2.0), shot("tour_home"), hold(Down, 0.7), act(|w| key(w, Sprint, true)), act(|w| key(w, Right, true)), wait(0.8), shot("tour_sprint"),
        tap(Space), wait(0.03), shot("tour_dash"), wait(0.6), act(|w| key(w, Sprint, false)), act(|w| key(w, Right, false)),
    ]);
    let places: [(&'static str, SpotKind, usize); 11] = [
        ("tour_cafe", SpotKind::Queue, 1), ("tour_terrace", SpotKind::Cat, 0), ("tour_field", SpotKind::Plot, 2), ("tour_mill", SpotKind::Wash, 0), ("tour_patio", SpotKind::Bed, 0),
        ("tour_forest", SpotKind::Wild, 1), ("tour_market", SpotKind::Market, 0), ("tour_stones", SpotKind::Stones, 0), ("tour_carpenter", SpotKind::Workbench, 0),
        ("tour_ruins", SpotKind::Bench, 6), ("tour_pond", SpotKind::Bench, 4),
    ];
    for (name, kind, index) in places {
        steps.extend([jump(kind, index), wait(1.3), shot(name)]);
    }
    steps.extend([jump(SpotKind::Cat, 0), hour(18.7), wait(1.4), shot("tour_evening"), hour(21.5), wait(1.0), shot("tour_night"), wait(0.5)]);
    steps
}

/// A busy day at ten times the speed, to see whether memory stays flat.
fn soak() -> Vec<Step> {
    let mut steps = after_start(vec![
        jump(SpotKind::Queue, 1), wait(1.0), shot("soak_start"),
        act(|w| {
            w.resource_mut::<Play>().open = true;
            w.resource_mut::<Time<Virtual>>().set_relative_speed(10.0);
        }),
    ]);
    for name in ["soak_1", "soak_2", "soak_3", "soak_4"] {
        steps.extend([wait(12.0), shot(name)]);
    }
    steps
}

fn farm() -> Vec<Step> {
    use Control::*;
    after_start(vec![
        act(|w| w.resource_mut::<Play>().pantry = Pantry::default()), jump(SpotKind::Plot, 3), wait(0.4),
        hold(Use, 0.45), shot("farm_water"), wait(0.5), check("the third bush was watered", |p| p.plots[3].watered),
        walk(SpotKind::Plot, 4), tap(Use), wait(0.6), check("a seed was planted", |p| p.plots[4].bush.is_some()),
        walk(SpotKind::Plot, 1), tap(Use), until(Mode::Pick), wait(1.5), shot("farm_pick_start"), pulse(Space, 1.15, 0.2, 5.2), shot("farm_pick"), play_out(Space, 1.0, 0.2),
        wait(1.5), shot("farm_pick_done"), tap(Use), until(Mode::World), check("cherries are in the bag", |p| p.pantry.count(|f| f == Form::Cherry) >= 8),
    ])
}

fn beans() -> Vec<Step> {
    use Control::*;
    after_start(vec![
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            play.pantry = Pantry::default();
            play.pantry.add(Beans { variety: Variety::Valley, form: Form::Cherry, quality: 0.9, amount: 10 });
        }),
        jump(SpotKind::Wash, 0), wait(0.5), tap(Use), until(Mode::Wash), hold(Space, 0.85), pulse(Space, 0.3, 0.5, 3.0), shot("beans_wash"), play_out(Space, 0.3, 0.5),
        wait(1.5), shot("beans_wash_done"), tap(Use), until(Mode::World), check("the beans are washed", |p| p.pantry.count(|f| f == Form::Washed) >= 8),
        jump(SpotKind::Bed, 0), wait(0.4), tap(Use), wait(0.9), shot("beans_bed"), check("the bed is full", |p| p.beds[0].beans.is_some()),
        act(|w| w.resource_mut::<Play>().pass(1.8)), wait(0.3), tap(Use), wait(0.45), shot("beans_rake"), wait(0.4), check("the beans were turned", |p| p.beds[0].still_hours < 0.5),
        act(|w| w.resource_mut::<Play>().beds[0].dryness = 1.0), wait(0.3), tap(Use), wait(0.7), check("green beans are in the bag", |p| p.pantry.count(|f| f == Form::Green) >= 8),
        jump(SpotKind::Roast, 0), wait(0.5), tap(Use), until(Mode::Roast), hold(Space, 4.2), pulse(Space, 0.4, 0.42, 5.0), shot("beans_roast"), pulse(Space, 0.4, 0.42, 3.5),
        tap(Use), wait(1.5), shot("beans_roast_done"), tap(Use), until(Mode::World), check("roasted beans are in the bag", |p| p.pantry.count(|f| matches!(f, Form::Roasted(_))) >= 8),
    ])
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
    use Control::*;
    after_start(vec![
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            play.hour = VILLAGERS[0].hour;
            for (variety, roast) in [(Variety::Cloud, RoastLevel::Light), (Variety::Ember, RoastLevel::Dark)] {
                play.pantry.add(Beans { variety, form: Form::Roasted(roast), quality: 0.9, amount: 5 });
            }
        }),
        jump(SpotKind::Sign, 0), wait(0.8), tap(Use), wait(0.4), shot("cafe_open"), check("the cafe is open", |p| p.open),
        // Skip the walk across the valley.
        Box::new(|world, _| {
            let queue = world.resource::<Valley>().spot(SpotKind::Queue, 0).at();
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
        meet(|p| p == Phase::Ordering, Vec2::new(0.0, -62.0)), wait(1.0), shot("cafe_queue"), tap(Use), until(Mode::Talk), wait(0.5), shot("cafe_talk"), tap(Use), until(Mode::World),
        wait(0.3), walk(SpotKind::Brew, 0), wait(0.2), tap(Use), until(Mode::Brew), wait(0.8), shot("cafe_menu"), tap(Use), wait(0.3),
        hold(Space, 2.62), wait(0.2), shot("cafe_tamp"), wait(0.35), tap(Space), wait(5.0), shot("cafe_shot"), tap(Space), until(Mode::Pour), pour(), shot("cafe_pour"), tap(Use), wait(1.5),
        shot("cafe_latte"), tap(Use), until(Mode::World), check("a latte is in your hands", |p| p.cup.is_some()), wait(0.5), hold(Right, 0.4), shot("cafe_carry"),
        meet(|p| p == Phase::Waiting, Vec2::new(0.0, 16.0)), wait(1.0), tap(Use), wait(0.6), shot("cafe_serve"), check("the guest paid", |p| p.today.cups == 1 && p.coins > 25), wait(0.8),
        jump(SpotKind::Market, 0), wait(0.4), tap(Use), until(Mode::Market), wait(0.4), tap(Use), wait(0.2), shot("cafe_market"), check("milk was bought", |p| p.milk == 4), tap(Back),
        until(Mode::World), hour(19.5), jump(SpotKind::Home, 0), wait(0.4), tap(Use), until(Mode::Night), wait(1.4), shot("cafe_night"), tap(Use), until(Mode::World), wait(0.5),
        check("a new day began", |p| p.day == 2 && p.hour < 7.0),
        check("the save holds the new day", |p| crate::save::load().day == 2 && crate::save::load().coins == p.coins),
    ])
}
