//! A scripted player for checking the game without a person:
//! `COFFEE_DEMO=<folder> COFFEE_PART=<tour|farm|beans|cafe|bench|pots|boiled|iced|screens|world|craft|gadgets|story|paper|festival|old|soak> cargo dev` plays one part with real key presses,
//! saves screenshots, reports text that reaches out of its box, logs frame rate and memory, and quits. Its save lives in the same folder, so use an empty one for each run.

use std::collections::{HashSet, VecDeque};

use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    text::TextLayoutInfo,
    ui::UiGlobalTransform,
};
use coffee_sim::{
    beans::{Beans, Form, Pantry, RoastLevel, Variety},
    brew::{Cup, Extra, Pot},
    errands::{BOARD, ERRANDS},
    game::{Best, Upgrade},
    guests::VILLAGERS,
    latte::Pattern,
    material::Material,
    pottery::{Body, Glaze, Shape, Vessel},
    recipes::{Drink, RECIPES},
    story::Wish,
};

use crate::{
    Mode, Play,
    controls::{self, Control, Controls},
    games::{Autopilot, Bench, Outcome, PouringHand, Tool},
    guests::{Guest, Phase, face_of},
    list,
    player::Player,
    settings::Settings,
    talk::{Face, Talk},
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
        Ok("bench") => bench(),
        Ok("pots") => pots(),
        Ok("boiled") => boiled(),
        Ok("iced") => iced(),
        Ok("screens") => screens(),
        Ok("world") => world_part(),
        Ok("craft") => craft(),
        Ok("gadgets") => gadgets(),
        Ok("story") => story(),
        Ok("paper") => paper(),
        Ok("festival") => festival(),
        Ok("old") => old(),
        Ok("soak") => soak(),
        _ => tour(),
    };
    app.insert_resource(Script { steps: steps.into(), time: 0.0, total: 0.0 })
        .insert_resource(Autopilot)
        .init_resource::<Eyes>()
        .insert_resource(Settings { text_speed: 3, ..default() })
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_systems(PreUpdate, run.after(controls::read).before(list::steer))
        .add_systems(Last, measure);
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

/// Finds words that reach out of the panel or paper they belong to, out of the window, or into other words.
fn measure(
    window: Single<&Window>,
    words: Query<(Entity, &Text, &TextLayoutInfo, &ComputedNode, &UiGlobalTransform, &InheritedVisibility)>,
    parents: Query<&ChildOf>,
    boxes: Query<(&ComputedNode, &UiGlobalTransform, Option<&ImageNode>, Option<&BackgroundColor>)>,
    mut told: Local<HashSet<String>>,
) {
    let area = |node: &ComputedNode, at: &UiGlobalTransform| Rect::from_center_size(at.translation, node.size());
    let short = |text: &str| text.chars().take(60).collect::<String>();
    let mut placed: Vec<(Option<Entity>, Rect, &str)> = Vec::new();
    for (entity, text, layout, node, at, visible) in &words {
        if text.0.is_empty() || !visible.get() || node.size() == Vec2::ZERO {
            continue;
        }
        let mut words = area(node, at);
        words.max = words.max.max(words.min + layout.size);
        let holder = parents.iter_ancestors(entity).find(|&e| boxes.get(e).is_ok_and(|(.., image, color)| image.is_some() || color.is_some_and(|c| c.0.alpha() > 0.3)));
        let whole = Rect::from_corners(Vec2::ZERO, window.physical_size().as_vec2());
        let room = holder.and_then(|e| boxes.get(e).ok()).map_or(whole, |(node, at, image, _)| area(node, at).inflate(if image.is_some() { -8.0 } else { 0.0 }));
        let out = (room.min - words.min).max(words.max - room.max).max_element();
        if out > 2.0 && told.insert(text.0.clone()) {
            error!("demo text out of its box by {out:.0}: {:?}", short(&text.0));
        }
        let group = holder.or_else(|| parents.iter_ancestors(entity).last());
        for (_, other, theirs) in placed.iter().filter(|(g, ..)| *g == group) {
            let shared = words.intersect(*other).size();
            if shared.min_element() > 6.0 && told.insert(format!("{}{theirs}", text.0)) {
                error!("demo words on top of each other by {:.0}: {:?} and {:?}", shared.min_element(), short(&text.0), short(theirs));
            }
        }
        placed.push((group, words, &text.0));
    }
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
            ["cherry", "unripe", "washed", "green", "roasted", "cup", "furniture", "seed"].into_iter().chain(finds).for_each(|thing| play.learn(thing));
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
        tap(Right), wait(0.3), shot("notebook_5"), tap(Right), wait(0.3), shot("notebook_6"), tap(Back), until(Mode::World), wait(0.3), tap(Map), until(Mode::Chart), wait(0.4), shot("story_map"), tap(Map), until(Mode::World), wait(0.3),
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

/// Goes on with a save that already lies in the folder.
fn old() -> Vec<Step> {
    vec![until(Mode::Title), wait(1.0), shot("old_title"), tap(Control::Use), until(Mode::World), wait(1.5), shot("old_world"), check("the game went on", |p| p.intro_seen && p.pieces(Drink::Latte) == 1)]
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

/// Mixes the milk in, then follows the sketchbook.
fn pour(pattern: Pattern) -> Step {
    Box::new(move |world, t| {
        const MIX: f32 = 2.7;
        let mut hand = world.resource_mut::<PouringHand>();
        let drawn = pattern.hand((t - MIX - 0.3).max(0.0));
        (hand.at, hand.pouring, hand.lifted) = match drawn {
            _ if t < MIX => (Vec2::from_angle(t * 3.0) * 0.3, true, true),
            Some(jug) => (Vec2::new(jug.x, jug.y), jug.flow > 0.0 && t > MIX + 0.3, jug.height > 0.5),
            None => (Vec2::ZERO, false, false),
        };
        drawn.is_none()
    })
}

fn at_tool(tool: Tool) -> Step {
    act(move |world| world.resource_mut::<Bench>().on = tool)
}

/// Turns to a tool and presses E.
fn with(tool: Tool) -> Vec<Step> {
    vec![wait(0.15), at_tool(tool), wait(0.1), tap(Control::Use), wait(0.1)]
}

fn add(extra: Extra, into: Tool, count: usize) -> Vec<Step> {
    (0..count).flat_map(|_| with(Tool::Jar(extra)).into_iter().chain(with(into))).collect()
}

/// Turns the dial and cranks until there is enough in the glass.
fn grind(notch: usize, spoons: f32) -> Vec<Step> {
    let mut steps = with(Tool::Grinder);
    steps.extend([until(Mode::Grind), wait(0.2)]);
    steps.extend((0..8).flat_map(|_| [tap(Control::Left), wait(0.05)]));
    steps.extend((0..notch).flat_map(|_| [tap(Control::Right), wait(0.05)]));
    steps.push(Box::new(move |world, _| {
        let done = world.resource::<Bench>().jar.is_some_and(|jar| jar.spoons >= spoons);
        key(world, Control::Space, !done);
        done
    }));
    steps.push(wait(0.3));
    steps
}

fn take() -> Vec<Step> {
    vec![tap(Control::Use), until(Mode::Bench), wait(0.2)]
}

/// Tamps straight and keeps the needle in the green.
fn pull(ml: f32) -> Step {
    let mut was_pressed = false;
    Box::new(move |world, _| {
        let lever = world.resource::<Bench>().lever.as_ref().map(|l| (l.tamped.is_some(), l.tilt, l.bar, l.ml));
        let Some((tamped, tilt, bar, now)) = lever else { return true };
        let press = if tamped { bar < 9.0 && now < ml } else { tilt.abs() < 0.12 && !was_pressed };
        was_pressed = press;
        key(world, Control::Space, press);
        now >= ml
    })
}

fn steam(air: f32) -> Step {
    Box::new(move |world, t| {
        let heat = world.resource::<Bench>().milk.map_or(99.0, |m| m.heat);
        let done = heat > 61.0;
        key(world, Control::Space, !done && t > 0.6);
        // First down with the jug until the wand only sips, then up again.
        let foam = world.resource::<Bench>().milk.map_or(0.0, |m| m.foam);
        let depth = world.resource::<Eyes>().0;
        let sip = foam < air;
        key(world, Control::Down, !done && sip && depth > 5.0);
        key(world, Control::Up, !done && (if sip { depth < 2.0 } else { depth < 16.0 }));
        done
    })
}

fn finish(drink: Drink, name: &'static str) -> Vec<Step> {
    let mut steps = with(Tool::Cup);
    steps.extend([wait(1.4), shot(name)]);
    steps.push(act(move |world| match world.resource::<Play>().made.get(&drink) {
        Some(best) if best.score > 0.75 => info!("demo check passed: {} with {:.2}", drink.name(), best.score),
        Some(best) => error!("demo check FAILED: {} only with {:.2}, {:?}", drink.name(), best.score, best.cup),
        None => error!("demo check FAILED: no {}, but {:?}", drink.name(), world.resource::<Play>().cup),
    }));
    steps.extend([tap(Control::Use), until(Mode::World), act(|w| w.resource_mut::<Play>().cup = None), wait(0.4)]);
    steps
}

fn to_bench() -> Vec<Step> {
    vec![jump(SpotKind::Brew, 0), wait(0.4), tap(Control::Use), until(Mode::Bench), wait(0.4)]
}

/// Everything a coffee can need, and every page.
fn stock(world: &mut World) {
    let mut play = world.resource_mut::<Play>();
    play.upgrades.extend([Upgrade::Pot, Upgrade::Filter, Upgrade::Jugs, Upgrade::PreciseGrinder]);
    play.pantry.add(Beans { variety: Variety::Cloud, form: Form::Unripe, quality: 0.9, amount: 5 });
    play.pantry.add(Beans { variety: Variety::Ember, form: Form::Roasted(RoastLevel::Dark), quality: 0.9, amount: 9 });
    play.milk = 9;
    play.hour = 9.0;
    RECIPES.iter().for_each(|r| play.add_page(r.drink));
    Material::ALL.into_iter().for_each(|m| play.add_materials(m, 4));
}

/// Two coffees with lever and milk.
fn bench() -> Vec<Step> {
    use Control::*;
    let mut steps = after_start(vec![act(stock)]);
    let mut also = |more: Vec<Step>| steps.extend(more);
    also(to_bench());
    also(vec![shot("bench_1"), at_tool(Tool::Board), wait(0.3), shot("bench_page")]);
    also(grind(2, 2.5));
    also(vec![shot("bench_grind")]);
    also(take());
    also(vec![shot("bench_held")]);
    also(with(Tool::Machine));
    also(vec![until(Mode::Lever), wait(0.5), shot("bench_tamp"), pull(24.0), shot("bench_lever"), pull(37.0)]);
    also(take());
    also(with(Tool::Cup));
    also(with(Tool::Jug));
    also(vec![until(Mode::Steam), steam(0.27), shot("bench_steam"), act(|w| [Space, Up, Down].into_iter().for_each(|k| key(w, k, false)))]);
    also(take());
    also(with(Tool::Cup));
    also(vec![until(Mode::Pour), pour(Pattern::Heart), wait(0.3), tap(Use), wait(0.6), shot("bench_pour"), tap(Use), until(Mode::Bench), wait(0.3)]);
    also(finish(Drink::Latte, "bench_latte"));
    steps
}

/// Two coffees without the machine.
fn pots() -> Vec<Step> {
    use Control::*;
    let mut steps = after_start(vec![act(stock)]);
    let mut also = |more: Vec<Step>| steps.extend(more);
    // Dust, water and sand.
    also(to_bench());
    also(grind(0, 1.0));
    also(take());
    also(with(Tool::Pot));
    also(vec![until(Mode::Sand), hold(Up, 1.55), wait(0.2)]);
    also(vec![sand(1), shot("bench_sand"), sand(3), act(|w| key(w, Space, false))]);
    also(take());
    also(with(Tool::Cup));
    also(finish(Drink::SandCoffee, "bench_sand_coffee"));
    // Cloth, sweet milk and two jugs.
    also(to_bench());
    also(grind(7, 4.0));
    also(take());
    also(with(Tool::Filter));
    also(vec![until(Mode::Drip), hold(Space, 3.2), shot("bench_drip"), hold(Space, 1.4), wait(1.0)]);
    also(take());
    also(with(Tool::Cup));
    also(add(Extra::SweetMilk, Tool::Cup, 1));
    also(with(Tool::Tins));
    also(vec![until(Mode::Toss), hold(Space, 2.0), shot("bench_toss"), hold(Space, 2.0), wait(0.8), hold(Space, 4.0), wait(0.8), hold(Space, 4.0), wait(0.8), hold(Space, 4.0), wait(0.8)]);
    also(take());
    also(finish(Drink::PulledCoffee, "bench_pulled"));
    also(vec![tap(Journal), until(Mode::Notebook), wait(0.4), shot("bench_notebook"), tap(Down), tap(Down), tap(Down), tap(Down), tap(Down), tap(Down), wait(0.3), shot("bench_notebook_2"), tap(Back), until(Mode::World)]);
    steps
}

/// Keeps the pot below a heat until it is done.
fn cook(below: f32, done: fn(&Pot) -> bool) -> Step {
    Box::new(move |world, _| {
        let pot = &world.resource::<Bench>().pot;
        let (cold, done) = (pot.heat < below, done(pot));
        key(world, Control::Space, cold && !done);
        done
    })
}

/// Two coffees from a full pot, one of them without beans.
fn boiled() -> Vec<Step> {
    use Control::*;
    let mut steps = after_start(vec![act(stock)]);
    let mut also = |more: Vec<Step>| steps.extend(more);
    also(to_bench());
    also(add(Extra::Cinnamon, Tool::Pot, 1));
    also(add(Extra::Sugar, Tool::Pot, 2));
    also(grind(7, 2.4));
    also(take());
    also(with(Tool::Pot));
    also(vec![until(Mode::Sand), hold(Up, 3.6), cook(101.0, |p| p.heat > 90.0), cook(101.0, |p| p.boiled > 4.0), shot("bench_olla")]);
    also(take());
    also(with(Tool::Cup));
    also(finish(Drink::CafeDeOlla, "bench_olla_cup"));
    also(to_bench());
    also(add(Extra::Flower, Tool::Pot, 1));
    also(vec![act(|w| {
        let mut play = w.resource_mut::<Play>();
        play.pantry = Pantry::default();
        play.pantry.add(Beans { variety: Variety::Cloud, form: Form::Unripe, quality: 0.9, amount: 5 });
    })]);
    also(with(Tool::Grinder));
    also(vec![until(Mode::Grind), wait(0.3)]);
    also(take());
    also(with(Tool::Pot));
    also(vec![until(Mode::Sand), hold(Up, 3.6), cook(88.0, |p| p.steeped > 9.0), shot("bench_green")]);
    also(take());
    also(with(Tool::Cup));
    also(finish(Drink::GreenLantern, "bench_green_cup"));
    steps
}

/// A plain filter coffee, and an espresso thrown with ice.
fn iced() -> Vec<Step> {
    use Control::*;
    let mut steps = after_start(vec![act(stock)]);
    let mut also = |more: Vec<Step>| steps.extend(more);
    also(to_bench());
    also(grind(4, 2.3));
    also(take());
    also(with(Tool::Filter));
    also(vec![until(Mode::Drip), hold(Space, 6.8), shot("bench_hand_drip"), wait(0.5)]);
    also(take());
    also(with(Tool::Cup));
    also(finish(Drink::HandDrip, "bench_hand_drip_cup"));
    also(to_bench());
    also(grind(2, 2.5));
    also(take());
    also(with(Tool::Machine));
    also(vec![until(Mode::Lever), wait(0.5), pull(37.0)]);
    also(take());
    also(with(Tool::Cup));
    also(add(Extra::Sugar, Tool::Cup, 1));
    also(add(Extra::Ice, Tool::Cup, 3));
    also(with(Tool::Tins));
    also(vec![until(Mode::Toss)]);
    also((0..4).flat_map(|_| [hold(Space, 4.0), wait(0.8)]).collect());
    also(take());
    also(finish(Drink::Shakerato, "bench_shakerato"));
    steps
}

/// Every menu and page with as much in it as there can be.
fn screens() -> Vec<Step> {
    use Control::*;
    let mut steps = vec![until(Mode::Title), wait(0.6), tap(Down), tap(Use), wait(0.2), shot("screens_settings"), tap(Back), wait(0.1), tap(Down), tap(Down), tap(Use), wait(0.2), shot("screens_keys"), tap(Back), wait(0.2)];
    steps.extend(start());
    let mut also = |more: Vec<Step>| steps.extend(more);
    let down = |times: usize| (0..times).flat_map(|_| [tap(Down), wait(0.07)]).collect::<Vec<_>>();
    also(vec![
        tap(Back), until(Mode::Paused), wait(0.2), tap(Down), tap(Down), tap(Use), wait(0.2), shot("screens_pause_keys"), tap(Back), wait(0.1), tap(Down), tap(Use), wait(0.2), shot("screens_pause_settings"), tap(Back), wait(0.1),
        tap(Down), tap(Down), tap(Down), tap(Use), until(Mode::Title), wait(0.3), tap(Down), tap(Use), wait(0.2), shot("screens_start_over"), tap(Back), wait(0.2), tap(Use), until(Mode::World),
        // The market while there is still everything to buy.
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            play.coins = 12345;
            for (glaze, shape) in [(Glaze::Natural, Shape::Tulip), (Glaze::Rose, Shape::Mug), (Glaze::Sky, Shape::Bowl), (Glaze::Sun, Shape::Mug)] {
                play.cupboard.push(Vessel { shape, body: Body::Porcelain, glaze, quality: 0.6 });
            }
        }),
        jump(SpotKind::Market, 0), wait(0.3), tap(Use), until(Mode::Market), wait(0.2), shot("screens_market"),
    ]);
    also(down(12));
    also(vec![shot("screens_market_2")]);
    also(down(14));
    also(vec![shot("screens_market_3")]);
    also((0..22).flat_map(|_| [tap(Use), wait(0.05), tap(Down), wait(0.05)]).collect());
    also(vec![tap(Back), until(Mode::World), jump(SpotKind::Board, 0), wait(0.3), tap(Use), until(Mode::Board)]);
    for first in (0..ERRANDS.len()).step_by(BOARD) {
        also(vec![act(move |w| w.resource_mut::<Play>().board = (first..ERRANDS.len().min(first + BOARD)).collect()), wait(0.15)]);
    }
    also(vec![shot("screens_board"), tap(Back), until(Mode::World), jump(SpotKind::Workbench, 0), wait(0.3), tap(Use), until(Mode::Carpenter)]);
    also(down(coffee_sim::decor::Kind::ALL.len()));
    also(vec![tap(Back), until(Mode::World), act(stock), act(|w| {
        let mut play = w.resource_mut::<Play>();
        let mut cup = Cup::default();
        for extra in Extra::ALL {
            (0..3).for_each(|_| _ = cup.add(extra));
        }
        RECIPES.iter().for_each(|r| _ = play.made.insert(r.drink, Best { score: 0.7, cup }));
        w.resource_mut::<Bench>().cup = cup;
    }), tap(Journal), until(Mode::Notebook), wait(0.2)]);
    also(down(5));
    also(vec![shot("screens_recipes")]);
    also(down(RECIPES.len() - 5));
    also(vec![tap(Back), until(Mode::World)]);
    also(to_bench());
    also(vec![at_tool(Tool::Cup), wait(0.3), shot("screens_cup"), at_tool(Tool::Board), wait(0.2)]);
    also((0..RECIPES.len()).flat_map(|_| [tap(Swap), wait(0.1)]).collect());
    also(vec![shot("screens_page"), tap(Back), until(Mode::World)]);
    for (i, recipe) in RECIPES.iter().enumerate() {
        let villager = &VILLAGERS[i % VILLAGERS.len()];
        also(vec![
            act(move |w| {
                w.insert_resource(Talk { face: Face::Person(face_of(villager.id)), name: villager.name.into(), role: villager.role.into(), hearts: Some(3), page: Some((recipe, 1)), text: recipe.told.into() });
                w.resource_mut::<NextState<Mode>>().set(Mode::Talk);
            }),
            until(Mode::Talk), wait(0.25),
        ]);
        if i == 6 {
            also(vec![shot("screens_told")]);
        }
        also(vec![tap(Use), until(Mode::World)]);
    }
    steps
}

/// Lifts the pot whenever the foam nears the brim.
fn sand(rises: u8) -> Step {
    let mut low = true;
    Box::new(move |world, _| {
        let pot = &world.resource::<Bench>().pot;
        low = if low { pot.foam < 0.85 } else { pot.foam < 0.3 };
        let done = pot.rises >= rises;
        key(world, Control::Space, low && !done);
        done
    })
}

/// Hidden pages, neighbours who tell, and the way around the drying beds.
fn world_part() -> Vec<Step> {
    use Control::*;
    let mut steps = after_start(vec![hour(9.0)]);
    for (i, name) in ["world_ruins", "world_orchard", "world_forest", "world_pond", "world_stones", "world_clearing"].into_iter().enumerate() {
        steps.extend([jump(SpotKind::Page, i), wait(1.2), shot(name), tap(Use), until(Mode::Talk), wait(0.6)]);
        if i % 2 == 0 {
            steps.push(shot(["world_page_1", "", "world_page_3", "", "world_page_5"][i]));
        }
        steps.extend([tap(Use), until(Mode::World), wait(0.2)]);
    }
    steps.extend([
        check("all torn pieces were found", |p| p.pieces(Drink::LanternCoffee) == 3),
        jump(SpotKind::Bed, 1),
        act(|w| {
            let at = w.resource::<Valley>().spot(SpotKind::Bed, 1).at();
            put(w, at + Vec2::Y * 34.0);
        }),
        wait(0.3), hold(Up, 1.6), shot("world_beds"),
        act(|w| {
            let bed = w.resource::<Valley>().spot(SpotKind::Bed, 1).at();
            let at = w.query::<&Player>().single(w).expect("there is a player").at;
            if at.y < bed.y - 20.0 { info!("demo check passed: nothing stands where the second bed is not built yet") } else { error!("demo check FAILED: stuck at {at} below {bed}") }
        }),
    ]);
    steps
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
        wait(0.3), walk(SpotKind::Brew, 0), wait(0.2), tap(Use), until(Mode::Bench), wait(0.8), shot("cafe_bench"), tap(Back), until(Mode::World),
        act(|w| w.resource_mut::<Play>().cup = Some(coffee_sim::guests::Coffee { drink: Drink::Latte, variety: Variety::Cloud, roast: RoastLevel::Light, beans: 0.9, shot: 0.9, art: coffee_sim::latte::Star::Gold })),
        wait(0.5), hold(Right, 0.4), shot("cafe_carry"),
        meet(|p| p == Phase::Waiting, Vec2::new(0.0, 16.0)), wait(1.0), tap(Use), wait(0.6), shot("cafe_serve"), check("the guest paid", |p| p.today.cups == 1 && p.coins > 25), wait(0.8),
        jump(SpotKind::Market, 0), wait(0.4), tap(Use), until(Mode::Market), wait(0.4), tap(Use), wait(0.2), shot("cafe_market"), check("milk was bought", |p| p.milk == 5), tap(Back),
        until(Mode::World), hour(19.5), jump(SpotKind::Home, 0), wait(0.4), tap(Use), until(Mode::Night), wait(1.4), shot("cafe_night"), tap(Use), until(Mode::World), wait(0.5),
        check("a new day began", |p| p.day == 2 && p.hour < 7.0),
        check("the save holds the new day", |p| crate::save::load().day == 2 && crate::save::load().coins == p.coins),
    ])
}
