//! A scripted player for checking the game without a person:
//! `COFFEE_DEMO=<folder> COFFEE_PART=<tour|farm|wild|beans|cafe|bench|pots|boiled|iced|screens|world|craft|gadgets|story|paper|festival|areas|growth|belts|pack|forge|hard|touch|solid|solid_too|fire|water|rain|rough|mild|stash|labour|useful|saves|falls|melt|host|friend|third|old|soak|speed> cargo dev` plays one part with real key presses,
//! saves screenshots, reports text that reaches out of its box, logs frame rate and memory, and quits. Its save lives in the same folder, so use an empty one for each run.

use std::collections::{HashSet, VecDeque};

use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    text::TextLayoutInfo,
    ui::UiGlobalTransform,
    window::PresentMode,
};
use coffee_sim::{
    beans::{Beans, Form, Pantry, RoastLevel, Variety},
    brew::{Cup, Extra, Pot},
    errands::{BOARD, ERRANDS},
    game::{Best, Upgrade},
    gear::{Gear, Metal, Part},
    guests::{Coffee, VILLAGERS},
    latte::Pattern,
    material::Material,
    pack::Packed,
    pastimes::{Feeling, Thing},
    pick::{Grade, Mood},
    pottery::{Body, Glaze, Shape, Vessel},
    recipes::{Drink, RECIPES},
    skills::{Skill, Which},
    story::Wish,
    swing::Side,
};

use crate::{
    Mode, Play,
    controls::{self, Control, Controls},
    games::{Autopilot, Bench, Outcome, Picking, PouringHand, Smithing, Tool},
    guests::{Guest, Phase, face_of},
    interact::{Action, Offer},
    list,
    player::Player,
    settings::Settings,
    skills::Eye,
    talk::{Face, Talk},
    tools::{Job, Tools},
    world::{Map as Valley, SpotKind},
};

mod film;
mod house;
mod labour;
mod party;
mod solid;
mod weather;

/// Runs every frame with the seconds since it started, until it returns true.
type Step = Box<dyn FnMut(&mut World, f32) -> bool + Send + Sync>;

#[derive(Resource)]
struct Script {
    steps: VecDeque<Step>,
    time: f32,
    total: f32,
    /// No step takes longer than this unless something is broken.
    limit: f32,
}

const LIMIT_SECONDS: f32 = 22.0;
/// Players also wait for each other.
const PARTY_LIMIT_SECONDS: f32 = 60.0;

/// What a script must see to play well: how far the hands are off the line, whether the hammer is above the nail, and how many nails are in.
/// At the mill: how far the wheel is off its pace, whether leaves hang in the gate, and how many skins swim. At the roaster: the heat, whether the roast is medium, and the turns per minute.
#[derive(Resource, Default, Clone, Copy)]
pub struct Eyes(pub f32, pub bool, pub usize);

pub fn plugin(app: &mut App) {
    if std::env::var_os("COFFEE_DEMO").is_none() {
        return;
    }
    let part = std::env::var("COFFEE_PART").unwrap_or_default();
    let scene = part.strip_prefix("film_");
    let steps = match part.as_str() {
        _ if scene.is_some() => film::scene(scene.unwrap_or_default()),
        "farm" => farm(),
        "wild" => wild(),
        "beans" => beans(),
        "cafe" => cafe(),
        "bench" => bench(),
        "pots" => pots(),
        "boiled" => boiled(),
        "iced" => iced(),
        "screens" => screens(),
        "trees" => trees(),
        "world" => world_part(),
        "craft" => craft(),
        "gadgets" => gadgets(),
        "story" => story(),
        "paper" => paper(),
        "festival" => festival(),
        "areas" => areas(),
        "light" => light(),
        "growth" => growth(),
        "belts" => belts(),
        "pack" => pack(),
        "forge" => forge(),
        "hard" => hard(),
        "touch" => touch(),
        "solid" => solid::scene(0),
        "solid_too" => solid::scene(1),
        "fire" => fire(),
        "water" => water(),
        "rain" => rain(),
        "rough" => weather::rough(),
        "mild" => weather::mild(),
        "stash" => weather::stash(),
        "labour" => labour::labour(),
        "useful" => labour::useful(),
        "melt" => melt(),
        "saves" => saves(),
        "falls" => falls(),
        "house" => house::house(),
        "looks" => house::looks(),
        "host" => party::host(),
        "friend" => party::friend(),
        "third" => party::third(),
        "old" => old(),
        "soak" => soak(),
        "speed" => speed(),
        _ => tour(),
    };
    app.insert_resource(Script { steps: steps.into(), time: 0.0, total: 0.0, limit: if matches!(part.as_str(), "host" | "friend" | "third") { PARTY_LIMIT_SECONDS } else { LIMIT_SECONDS } })
        .insert_resource(Autopilot)
        .init_resource::<Eyes>()
        .insert_resource(Settings { text_speed: 3, ..default() })
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_systems(PreUpdate, run.after(controls::read).after(crate::typing::write).before(list::steer))
        .add_systems(Last, measure.run_if(not(resource_exists::<Frames>)));
    if scene.is_some() {
        app.add_plugins(film::plugin);
    }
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
        } else if script.time > script.limit {
            error!("demo stuck with {} steps left in {:?}", script.steps.len(), world.resource::<State<Mode>>().get());
            script.steps = vec![shot("stuck"), wait(0.6)].into();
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
        let room = holder.and_then(|e| boxes.get(e).ok()).map_or(whole, |(node, at, image, _)| area(node, at).inflate(if image.is_some() { -8.0 } else { 0.0 }).intersect(whole));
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

/// Through all pages of what somebody says.
fn read() -> Step {
    Box::new(|world, t| {
        let over = *world.resource::<State<Mode>>().get() == Mode::World;
        key(world, Control::Use, !over && t % 0.15 < 0.06);
        over
    })
}

/// Points at a node of the tree on screen.
fn choose(id: u16) -> Step {
    act(move |world| world.resource_mut::<Eye>().choose(id))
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

/// Takes the look that is offered.
fn thats_me() -> Vec<Step> {
    vec![until(Mode::Mirror), wait(0.2), tap(Control::Up), wait(0.05), tap(Control::Use), until(Mode::Story)]
}

/// Nothing has to be explained any more.
fn know_all() -> Step {
    act(|w| {
        let mut play = w.resource_mut::<Play>();
        let finds = Material::ALL.map(Material::id);
        ["cherry", "unripe", "washed", "green", "roasted", "cup", "furniture", "seed", "points", "pack"].into_iter().chain(finds).for_each(|thing| play.learn(thing));
    })
}

/// Skips the intro of a new game, as somebody who knows everything already.
fn begin() -> Vec<Step> {
    let mut steps = thats_me();
    steps.extend([
        know_all(),
        wait(0.3), tap(Control::Back), until(Mode::World), wait(0.2),
    ]);
    steps
}

fn start() -> Vec<Step> {
    [until(Mode::Title), wait(0.4), tap(Control::Use)].into_iter().chain(begin()).collect()
}

fn after_start(steps: Vec<Step>) -> Vec<Step> {
    start().into_iter().chain(steps).collect()
}

/// A place in the falling water.
const FALL: (f32, f32) = (1953.0, 384.0);

/// Its top and its foot.
fn waterfall(world: &World) -> (Vec2, Vec2) {
    let grid = &world.resource::<Valley>().grid;
    let foot = Vec2::from(grid.below_fall(FALL).expect("the waterfall is there"));
    (Vec2::from(FALL), foot)
}

/// Down the waterfall, which nobody gets up again.
fn falls() -> Vec<Step> {
    use Control::*;
    let brink = || act(|w| {
        let (top, _) = waterfall(w);
        put(w, top - Vec2::Y * 34.0);
        w.query::<&mut Player>().single_mut(w).expect("there is a player").in_water = true;
    });
    let below = |what: &'static str| act(move |w| {
        let (_, foot) = waterfall(w);
        let at = player(w, |p| p.at);
        if at.y > foot.y { info!("demo check passed: {what}") } else { error!("demo check FAILED: {what}, {at} is above {foot}") }
    });
    after_start(vec![
        hour(11.0), brink(), wait(0.3), shot("falls_brink"), act(|w| key(w, Down, true)), wait(0.9), shot("falls_over"), wait(0.35), shot("falls_foot"), wait(1.2), act(|w| key(w, Down, false)), below("down the waterfall"), shot("falls_below"),
        hold(Up, 5.0), shot("falls_up"), below("nobody swims up"), hold(Sprint, 0.1), brink(), wait(0.2), carry(&[Material::Wood]), tap(Remove), wait(9.0),
        act(|w| {
            let (_, foot) = waterfall(w);
            let things: Vec<f32> = w.resource::<Play>().loose.iter().map(|l| l.y).collect();
            if things.iter().any(|y| *y > foot.y) { info!("demo check passed: a log goes over") } else { error!("demo check FAILED: a log goes over, {things:?} and {foot}") }
        }), shot("falls_log"),
    ])
}

/// Two games next to each other, and what is on the disk without anybody saving.
fn saves() -> Vec<Step> {
    use Control::*;
    let coins = |amount: u32| act(move |w| w.resource_mut::<Play>().coins = amount);
    let title = || vec![tap(Back), until(Mode::Paused), wait(0.2), tap(Down), tap(Down), tap(Down), tap(Down), tap(Use), until(Mode::Title), wait(0.4)];
    let place = |slot: usize| act(move |w| {
        let current = w.resource::<crate::save::Saves>().current;
        if current == Some(slot) { info!("demo check passed: slot {slot} is played") } else { error!("demo check FAILED: slot {slot} is played, not {current:?}") }
    });
    let mut steps = after_start(vec![wait(1.5), shot("saves_first"), tap(Journal), until(Mode::Notebook), wait(0.4), shot("saves_discoveries"), tap(Back), until(Mode::World), coins(77), wait(16.0), wait(15.0),
        check("it saves itself", |_| crate::save::load(0).is_some_and(|game| game.coins == 77)), coins(88), jump(SpotKind::Forge, 0), wait(0.3)]);
    steps.extend(title());
    steps.extend([tap(Down), tap(Down), tap(Use)]);
    steps.extend(begin());
    steps.extend([wait(0.6), shot("saves_second"), place(1), check("a new game starts from nothing", |p| p.coins < 77), see("a new game starts at home", |p| p.at.distance(Vec2::new(330.0, 660.0)) < 40.0)]);
    steps.extend(title());
    steps.extend([tap(Down), tap(Down), tap(Down), tap(Use), wait(0.3), shot("saves_slots"), tap(Up), wait(0.1), tap(Use), until(Mode::World), wait(0.4), place(0), check("the first game is still there", |p| p.coins == 88), coins(99), wait(0.1)]);
    steps
}

fn story() -> Vec<Step> {
    use Control::*;
    let mut steps = vec![until(Mode::Title), wait(1.5), shot("story_title"), tap(Down), tap(Down), tap(Use), wait(0.4), shot("story_settings"), tap(Back), wait(0.3), tap(Use)];
    steps.extend(thats_me());
    for name in ["story_1", "story_2", "story_3", "story_4", "story_5", "story_6"] {
        steps.extend([wait(1.0), shot(name), tap(Use)]);
    }
    steps.extend([until(Mode::Talk), wait(0.6), shot("story_note"), tap(Use), until(Mode::World), wait(3.0), shot("story_world"), tap(Journal), until(Mode::Notebook), wait(0.4), shot("story_discoveries"), tap(Left), wait(0.3), shot("story_you")]);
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
        tap(Right), wait(0.3), shot("notebook_5"), tap(Right), wait(0.3), shot("notebook_6"), tap(Right), wait(0.3), shot("notebook_7"), tap(Right), wait(0.3), shot("notebook_8"), tap(Right), wait(0.3), shot("notebook_9"), tap(Back), until(Mode::World), wait(0.3), tap(Map), until(Mode::Chart), wait(0.4), shot("story_map"), tap(Map), until(Mode::World), wait(0.3),
        jump(SpotKind::Board, 0), wait(0.8), tap(Use), until(Mode::Board), wait(0.4), shot("story_board"), tap(Use), wait(0.4), check("a favour was done", |p| p.coins > 20), tap(Back), until(Mode::World),
        wait(0.2), tap(Back), until(Mode::Paused), wait(0.4), shot("story_pause"), tap(Use), until(Mode::World),
        jump(SpotKind::WaterBed, 0), wait(0.4), tap(Use), wait(2.0), check("nobody sleeps in the morning", |p| p.day == 1), hold(Down, 0.5),
        jump(SpotKind::Bench, 0), wait(0.4), tap(Use), wait(3.0), shot("story_rest"), check("time flies on a bench", |p| p.hour > 6.35), hold(Down, 0.5), wait(0.3), shot("story_up"),
    ])
}

/// Stands in front of the n-th thing of a kind, or beside it.
fn face(thing: Thing, n: usize, beside: f32) -> Step {
    act(move |world| {
        let at = world.resource::<Valley>().things.iter().filter(|t| t.thing == thing).nth(n).expect("the map has this thing").at;
        put(world, at + Vec2::new(beside, 7.0));
    })
}

/// Uses a thing, looks at it, and gets up again if it was something to rest on.
fn enjoy(thing: Thing, n: usize, beside: f32, before: &'static str, during: &'static str) -> Vec<Step> {
    use Control::*;
    let offered = act(move |world| {
        let action = world.resource::<Offer>().action;
        if matches!(action, Some(Action::Touch(_, near)) if near == thing) {
            info!("demo check passed: {thing:?} can be touched");
        } else {
            error!("demo check FAILED: {thing:?} can be touched, but {action:?}");
        }
    });
    let leave = act(|world| {
        let mut player = world.query::<&mut Player>();
        player.single_mut(world).expect("there is a player").stand_up();
    });
    vec![face(thing, n, beside), wait(0.9), shot(before), offered, tap(Use), wait(1.1), shot(during), leave, wait(0.3)]
}

/// Everything that stands around.
fn touch() -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    for (thing, n, beside, before, during) in [
        (Thing::Stump, 0, 0.0, "stump_a", "stump_b"), (Thing::Log, 1, 6.0, "log_a", "log_b"), (Thing::GiantLog, 0, 10.0, "giant_a", "giant_b"), (Thing::Boulder, 3, 0.0, "boulder_a", "boulder_b"),
        (Thing::Slab, 2, 0.0, "slab_a", "slab_b"), (Thing::Swing, 0, 0.0, "swing_a", "swing_b"), (Thing::Hammock, 0, 0.0, "hammock_a", "hammock_b"), (Thing::Tent, 0, 0.0, "tent_a", "tent_b"),
        (Thing::Tree, 5, 0.0, "tree_a", "tree_b"), (Thing::Tree, 200, 0.0, "tree2_a", "tree2_b"), (Thing::Blossom, 6, 0.0, "blossom_a", "blossom_b"), (Thing::Sign, 2, 0.0, "sign_a", "sign_b"),
        (Thing::Picnic, 0, 0.0, "picnic_a", "picnic_b"), (Thing::Hay, 0, 0.0, "hay_a", "hay_b"), (Thing::Fountain, 0, 0.0, "fountain_a", "fountain_b"), (Thing::Minecart, 0, 0.0, "minecart_a", "minecart_b"),
        (Thing::Cart, 0, 0.0, "cart_a", "cart_b"),
    ] {
        steps.extend(enjoy(thing, n, beside, before, during));
    }
    after_start(steps)
}

fn player<T>(world: &mut World, look: impl Fn(&Player) -> T) -> T {
    look(world.query::<&Player>().single(world).expect("there is a player"))
}

fn see(what: &'static str, holds: impl Fn(&Player) -> bool + Send + Sync + 'static) -> Step {
    act(move |world| {
        if player(world, &holds) {
            info!("demo check passed: {what}");
        } else {
            error!("demo check FAILED: {what}");
        }
    })
}

/// Into the river without any key but the one to walk, along with the current, below a bridge and out again.
fn water() -> Vec<Step> {
    use Control::*;
    let bank = || act(|world| {
        let map = world.resource::<Valley>();
        let start = map.spot(SpotKind::Wash, 0).at();
        let at = (0..400).map(|i| start + Vec2::new(i as f32, 150.0)).find(|p| map.grid.is_water((*p + Vec2::X * 14.0).into(), 7.0)).expect("there is a river");
        put(world, at - Vec2::X * 6.0);
    });
    let bridge = act(|world| {
        let map = world.resource::<Valley>();
        let middle = |i: usize| Vec2::from(map.river.place(i as f32 / 2000.0, 0.0));
        let below = (100..2000).find(|&i| map.grid.is_below_bridge(middle(i).into())).expect("there is a bridge");
        let at = middle(below) - Vec2::from(map.river.flow(middle(below).into())).normalize_or_zero() * 46.0;
        put(world, at);
        world.query::<&mut Player>().single_mut(world).expect("there is a player").in_water = true;
    });
    let drift = |start: bool| act(move |world| {
        let at = player(world, |p| p.at);
        if start {
            world.insert_resource(Mark(at));
        } else {
            let way = at - world.resource::<Mark>().0;
            if way.length() > 25.0 { info!("demo check passed: the river drags by {way:.0}") } else { error!("demo check FAILED: the river drags by {way:.0}") }
        }
    });
    after_start(vec![
        hour(10.0), bank(), wait(1.2), shot("water_bank"), hold(Right, 0.3), wait(0.05), shot("water_wade"), see("wading comes first", |p| p.in_water && !p.swimming), hold(Right, 0.9), shot("water_swim"), see("then swimming", |p| p.swimming),
        check("clothes get wet", |p| p.bather.is_dripping()), hold(Right, 0.5), drift(true), wait(1.5), drift(false), shot("water_drift"), tap(Space), wait(0.2), shot("water_stroke"), hold(Down, 0.5), shot("water_down"), hold(Up, 0.5), shot("water_up"),
        tap(Use), wait(0.7), shot("water_under"), wait(1.2), shot("water_dive"), Box::new(|w, t| { let wet = player(w, |p| p.in_water); key(w, Left, wet); !wet || t > 9.0 }), act(|w| key(w, Left, false)), hold(Left, 0.5), wait(0.3), shot("water_out"), see("back on land", |p| !p.in_water),
        bridge, wait(1.2), shot("water_bridge_1"), Box::new(|w, t| player(w, |p| p.hidden) || t > 6.0), shot("water_bridge_2"), see("below the bridge", |p| p.hidden), wait(2.2), shot("water_bridge_3"), see("and out again", |p| !p.hidden && p.in_water),
        act(|w| w.resource_mut::<Play>().bather.warmth = 0.28), wait(3.5), shot("water_cold"), check("cold water makes cold", |p| p.bather.feeling() == Feeling::Cold),
        // Wood swims, stones wait on the ground.
        bank(), wait(0.4), carry(&[Material::Stone, Material::Wood]), hold(Right, 0.05), tap(Remove), wait(0.2), shot("water_throw"), wait(0.5), tap(Remove), wait(1.4), shot("water_float"),
        check("wood floats and the stone sinks", |p| p.loose.iter().any(|l| l.what == Material::Stone && l.sunk) && p.loose.iter().any(|l| l.what == Material::Wood && !l.sunk && l.wet == 1.0)),
    ])
}

#[derive(Resource)]
struct Mark(Vec2);

/// Puts these into the empty pack.
fn carry(things: &'static [Material]) -> Step {
    act(move |w| w.resource_mut::<Play>().pack = things.iter().enumerate().map(|(i, &what)| Packed { what, x: 0.0, y: -10.0 - 14.0 * i as f32, turn: 0.0 }).collect())
}

/// Wood that burns, coals that stay, clay that turns to brick, and a campfire that goes out.
fn fire() -> Vec<Step> {
    use Control::*;
    after_start(vec![
        hour(19.8), face(Thing::Campfire, 0, 42.0), carry(&[Material::Wood]), hold(Left, 0.06), wait(1.0), shot("fire_camp"), check("it burns", |p| p.fires[0].lit), tap(Remove), wait(0.15), shot("fire_throw"), wait(0.8), shot("fire_fed"), check("the wood fed the fire", |p| p.loose.is_empty() && p.fires[0].wood > 13.0),
        // Beside the fire.
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            let (x, y) = (play.fires[0].x, play.fires[0].y);
            [(Material::Wood, 17.0, 4.0), (Material::Clay, -15.0, 6.0), (Material::Wood, 31.0, 6.0), (Material::Wood, 45.0, 3.0)].into_iter().for_each(|(m, dx, dy)| _ = play.drop_at(m, (x + dx, y + dy)));
        }),
        face(Thing::Campfire, 0, 74.0), wait(5.0), shot("fire_smoke"), Box::new(|w, _| w.resource::<Play>().loose.iter().any(|l| l.burning)), wait(1.0), shot("fire_burns"), check("wood catches fire", |p| p.loose.iter().any(|l| l.burning)),
        Box::new(|w, _| w.resource::<Play>().loose.iter().any(|l| l.burning && l.done > 0.3)), face(Thing::Campfire, 0, 26.0), wait(0.4), shot("fire_stamp"), tap(Use), wait(0.7), shot("fire_coal"), check("a log that is stamped out is charcoal", |p| lies(p, Material::Charcoal) == 1),
        face(Thing::Campfire, 0, 74.0), Box::new(|w, t| lies(w.resource::<Play>(), Material::Brick) > 0 || t > 20.0), shot("fire_brick"), check("clay turned to brick", |p| lies(p, Material::Brick) == 1),
        act(|w| { let mut play = w.resource_mut::<Play>(); play.fires[0].wood = 0.05; play.fires[0].coal = 2.0; }), wait(3.0), shot("fire_out"), check("the campfire is out", |p| !p.fires[0].lit), act(|w| w.resource_mut::<Play>().loose.clear()), face(Thing::Campfire, 0, 24.0), wait(0.9), shot("fire_rake"), tap(Use), wait(0.9), check("there was charcoal in it", |p| lies(p, Material::Charcoal) == 2),
    ])
}

/// A wet day, the walk back to the fire, and a coffee for oneself.
fn rain() -> Vec<Step> {
    use Control::*;
    after_start(vec![
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            let hours = |day| (0..80).map(move |i| 8.0 + i as f32 * 0.1).find(move |&h| coffee_sim::weather::sky(day, h).rain > 0.75);
            let (day, hour) = (3..200).find_map(|day| Some((day, hours(day)?))).expect("it rains on some day");
            (play.day, play.hour) = (day, hour);
            play.cup = Some(Coffee { drink: Drink::Latte, variety: Variety::Valley, roast: RoastLevel::Medium, beans: 0.8, shot: 0.8, art: coffee_sim::latte::Star::Gold, heat: Coffee::fresh() });
        }),
        jump(SpotKind::Queue, 1), wait(2.5), shot("rain_cafe"), check("it rains", |p| p.rain() > 0.4), check("the field is watered", |p| p.plots.iter().all(|p| p.watered)), wait(1.0), tap(Use), wait(0.7), shot("rain_drink"), check("the coffee is gone", |p| p.cup.is_none()),
        jump(SpotKind::Wash, 0), wait(2.0), shot("rain_river"), hold(Left, 0.8), wait(0.1), shot("rain_walk"), wait(3.0), check("rain makes wet", |p| p.bather.wet > 0.05),
    ])
}

/// Far too hot a fire below the old drum, and mending it.
fn melt() -> Vec<Step> {
    use Control::*;
    after_start(vec![
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            play.pantry = Pantry::default();
            play.pantry.add(Beans { variety: Variety::Valley, form: Form::Green, quality: 0.9, amount: 12 });
            [(Material::Moonwood, 6), (Material::Brick, 1)].into_iter().for_each(|(m, n)| play.add_materials(m, n));
        }),
        jump(SpotKind::Roast, 0), wait(0.5), tap(Use), until(Mode::Roast), wait(0.8), tap(Up), wait(0.4), tap(Up), wait(0.4), tap(Up), wait(0.3), shot("melt_laid"), act(|w| key(w, Space, true)), wait(3.5), shot("melt_hot"), wait(2.0), shot("melt_soft"),
        Box::new(|w, t| t > 21.0 || w.resource::<Play>().leaky), act(|w| key(w, Space, false)), wait(1.0), shot("melt_through"), check("the old drum has a hole", |p| p.leaky && p.materials(Material::Charcoal) >= 3), wait(0.5), tap(Use), until(Mode::World), wait(0.8), shot("melt_yard"),
        tap(Use), wait(1.0), shot("melt_mended"), check("a brick closes it", |p| !p.leaky && p.materials(Material::Brick) == 0),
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
        wait(1.3), shot("craft_bank"), tap(Use), wait(0.9), shot("craft_dig"), check("there is clay on the ground", |p| lies(p, Material::Clay) >= 2), act(give),
        jump(SpotKind::Wheel, 0), wait(0.8), shot("craft_pottery"), tap(Use), until(Mode::Potter), wait(0.3), tap(Down), tap(Down), tap(Right), wait(0.3), shot("craft_menu"), tap(Down), tap(Use),
        until(Mode::Throw), wait(0.2), Box::new(|w, t| throw_until(w, t, 6.0)), shot("craft_wheel"), throw(), wait(0.8), shot("craft_cup"), act(|w| { key(w, Left, false); key(w, Right, false); }), tap(Use), until(Mode::World),
        check("a pot waits in the kiln", |p| p.kiln.pots.len() == 1), check("it is a fine pot", |p| p.kiln.pots.first().is_some_and(|v| v.quality > 0.6)),
        jump(SpotKind::Kiln, 0), wait(0.6), tap(Use), wait(0.8), shot("craft_kiln"), check("the kiln burns", |p| p.kiln.is_burning()), act(|w| w.resource_mut::<Play>().pass(4.1)), wait(0.4), tap(Use), wait(0.7), shot("craft_open"),
        check("the cup is on the shelf", |p| p.cupboard.len() == 1),
        jump(SpotKind::Workbench, 0), wait(0.8), shot("craft_yard"), tap(Use), until(Mode::Carpenter), wait(0.4), shot("craft_plans"), tap(Down), tap(Down), tap(Down), tap(Down), tap(Use), until(Mode::Hammer), wait(0.36), tap(Space), wait(0.25), shot("craft_bent"),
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

/// The wild south of the valley, and small scenes between the places.
fn areas() -> Vec<Step> {
    let mut steps = after_start(vec![hour(10.0)]);
    let spots: [(&'static str, SpotKind, usize); 5] =
        [("areas_timber", SpotKind::Tree, 0), ("areas_camp", SpotKind::Tree, 2), ("areas_quarry", SpotKind::Rock, 1), ("areas_pit", SpotKind::Rock, 3), ("areas_moor", SpotKind::Spring, 0)];
    for (name, kind, index) in spots {
        steps.extend([jump(kind, index), wait(1.3), shot(name)]);
    }
    steps.extend([tap(Control::Use), wait(1.2), shot("areas_spring"), hour(21.5), wait(1.2), shot("areas_spring_night"), hour(10.0), tap(Control::Use), wait(0.6)]);
    let scenes = [
        ("areas_brook", 760.0, 2232.0), ("areas_arch", 2212.0, 1800.0), ("areas_oak", 2240.0, 1690.0), ("areas_swing", 480.0, 730.0), ("areas_cart", 790.0, 1310.0), ("areas_meadow", 900.0, 1050.0),
        ("areas_avenue", 2020.0, 806.0), ("areas_easel", 1720.0, 540.0), ("areas_bees", 1040.0, 1080.0), ("areas_pond", 440.0, 1835.0), ("areas_ruins", 2264.0, 1120.0), ("areas_shrine", 700.0, 250.0), ("areas_ring", 1360.0, 2010.0), ("areas_descent", 470.0, 2050.0),
    ];
    for (name, x, y) in scenes {
        steps.extend([act(move |w| put(w, Vec2::new(x, y))), wait(1.2), shot(name)]);
    }
    for (name, x, y) in [("areas_camp_night", 1300.0, 2310.0), ("areas_quarry_night", 2220.0, 2210.0)] {
        steps.extend([hour(21.5), act(move |w| put(w, Vec2::new(x, y))), wait(1.4), shot(name)]);
    }
    steps.extend([tap(Control::Map), until(Mode::Chart), wait(0.8), shot("areas_chart"), wait(0.4)]);
    steps
}

/// The same places in the light of different hours.
fn light() -> Vec<Step> {
    let mut steps = after_start(vec![]);
    let scenes = [
        ("cafe", 1380.0, 850.0), ("river", 1860.0, 830.0), ("birches", 470.0, 950.0), ("village", 2290.0, 830.0), ("timber", 1200.0, 2250.0), ("spring", 440.0, 2220.0), ("quarry", 2220.0, 2230.0), ("orchard", 1000.0, 1640.0),
    ];
    for (time, at) in [("morning", 7.3), ("noon", 11.0), ("evening", 18.2), ("night", 22.0)] {
        for (name, x, y) in scenes {
            let name: &'static str = format!("light_{name}_{time}").leak();
            steps.extend([hour(at), act(move |w| put(w, Vec2::new(x, y))), wait(1.5), shot(name)]);
        }
    }
    steps
}

/// Learns something, grows the great tree at the stones and a small one, and looks at all of them.
fn growth() -> Vec<Step> {
    use Control::*;
    let take = |times: usize, way: Control| (0..times).flat_map(|_| [tap(Use), wait(0.55), tap(way), wait(0.15)]).collect::<Vec<_>>();
    let mut steps = after_start(vec![
        hour(9.0), wait(0.6), check("no points at first", |p| p.skills.points(Which::Great) == 0), jump(SpotKind::Market, 0), wait(1.6), shot("growth_visit"),
        act(|w| _ = w.resource_mut::<Play>().practise(Skill::Picking, 40.0, 60.0, 1.0)), wait(0.35), shot("growth_level"), wait(1.2), shot("growth_level_2"),
        tap(Skills), until(Mode::Skills), wait(0.8), shot("growth_away"), tap(Use), wait(0.2), check("the great tree grows anywhere", |p| p.skills.taken(Which::Great).len() == 1),
        tap(Turn), wait(0.1), tap(Turn), wait(0.5), shot("growth_sapling"), tap(Use), wait(0.25), shot("growth_runs"), wait(0.8), shot("growth_sapling_1"), check("a small tree grows anywhere", |p| p.skills.taken(Which::Of(Skill::Picking)).len() == 1),
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            Skill::ALL.into_iter().for_each(|s| _ = play.practise(s, 900.0, 900.0, 1.0));
            play.add_materials(Material::Crystal, 2);
        }),
        tap(Back), until(Mode::World), jump(SpotKind::Stones, 0), wait(1.0), shot("growth_stones"), tap(Use), until(Mode::Skills), wait(0.7), shot("growth_root"),
    ]);
    steps.extend(take(5, Up));
    steps.extend([wait(0.5), shot("growth_trunk")]);
    steps.extend(take(4, Up));
    steps.extend([wait(0.5), shot("growth_wreath"), tap(Remove), wait(0.3)]);
    // The rest of the tree is grown from the outside in, wherever the lights lead.
    steps.push(act(|w| {
        let mut play = w.resource_mut::<Play>();
        for id in [14, 15, 16, 32, 33, 34, 36, 40, 100, 101, 102, 103, 500, 501, 502, 503, 510, 511, 512, 516, 520, 521] {
            let i = Which::Great.tree().find(id).expect("the node exists");
            for step in Which::Great.tree().way(i, &play.skills.taken(Which::Great).clone()) {
                play.skills.take(Which::Great, step);
            }
        }
    }));
    steps.extend([
        tap(Back), until(Mode::World), wait(0.3), tap(Use), until(Mode::Skills), wait(0.5), shot("growth_close"), tap(Swap), wait(0.8), shot("growth_half"), tap(Swap), wait(0.8), shot("growth_whole"), tap(Down), wait(0.1), tap(Down), wait(0.1), tap(Down), wait(0.1), tap(Down), wait(0.4), shot("growth_way"),
        tap(Color), wait(0.3), shot("growth_totals"), tap(Color), wait(0.2), tap(Swap), wait(0.8), shot("growth_far_node"),
        check("the great tree has grown", |p| p.skills.taken(Which::Great).len() > 20),
    ]);
    for name in ["growth_small_1", "growth_small_2", "growth_small_3"] {
        steps.extend([tap(Turn), wait(0.3)]);
        steps.extend(take(3, Up));
        steps.extend([wait(0.4), shot(name)]);
    }
    steps.extend([tap(Skills), until(Mode::World), wait(0.5), shot("growth_after")]);
    steps
}

/// Rolls belts out along the real paths, lets them carry a harvest, stops one and takes it away.
fn belts() -> Vec<Step> {
    use Control::*;
    let beans = |form| Beans { variety: Variety::Valley, form, quality: 0.8, amount: 40 };
    after_start(vec![
        act(move |w| {
            let mut play = w.resource_mut::<Play>();
            play.upgrades.extend([Upgrade::AutoMill, Upgrade::AutoRoaster]);
            play.beds.resize(3, Default::default());
            play.pantry.add(beans(Form::Cherry));
            play.pantry.add(beans(Form::Washed));
            [Material::Wood, Material::Copper].into_iter().for_each(|m| play.add_materials(m, 40));
        }),
        hour(8.0), jump(SpotKind::Wash, 0), wait(1.0), shot("belts_offer"), tap(Turn), wait(0.2),
        hold(Left, 0.6), hold(Down, 0.5), shot("belts_roll"), hold(Up, 0.45), wait(0.1), shot("belts_back"), tap(Back), wait(0.3), check("a belt can be put away again", |p| p.belts.is_empty() && p.materials(Material::Copper) == 40),
        jump(SpotKind::Wash, 0), wait(0.1), tap(Turn), wait(0.1), walk(SpotKind::Bed, 2), wait(0.3), shot("belts_arrive"), tap(Use), wait(0.5), shot("belts_laid"),
        check("the belt lies and has cost something", |p| p.belts.len() == 1 && p.materials(Material::Copper) < 40), wait(7.0), shot("belts_carry"),
        jump(SpotKind::Well, 0), wait(0.5), tap(Turn), wait(0.1), act(|w| key(w, Sprint, true)), walk(SpotKind::Wash, 0), act(|w| key(w, Sprint, false)), tap(Use), wait(0.6), shot("belts_mill"), jump(SpotKind::Plot, 14), wait(1.2), shot("belts_field"),
        jump(SpotKind::Bed, 1), wait(0.2), tap(Turn), wait(0.1), act(|w| key(w, Sprint, true)), walk(SpotKind::Roast, 0), act(|w| key(w, Sprint, false)),
    ].into_iter().chain([
        tap(Use), wait(1.0), shot("belts_roaster"), check("all three belts lie", |p| p.belts.len() == 3), act(|w| w.resource_mut::<Play>().pass(3.0)), jump(SpotKind::Bed, 1), wait(1.2), shot("belts_patio"),
        check("the beds were filled by the belt", |p| p.beds.iter().any(|b| b.beans.is_some())), jump(SpotKind::Wash, 0), wait(0.3), tap(Turn), wait(0.8), shot("belts_stopped"), check("the lever stops it", |p| p.belts.iter().any(|b| !b.running)),
        tap(Remove), wait(0.5), shot("belts_away"), check("it is rolled up", |p| p.belts.len() == 2),
    ]).collect())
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

/// Frame times in milliseconds since the last report. While it exists, frames are drawn as fast as they can be.
#[derive(Resource, Default)]
struct Frames(Vec<f32>);

fn clocked(name: &'static str) -> Vec<Step> {
    let run = Box::new(|world: &mut World, t: f32| {
        let dt = world.resource::<Time<Real>>().delta_secs() * 1000.0;
        world.resource_mut::<Frames>().0.push(dt);
        for (code, turn) in [(Control::Right, 0), (Control::Down, 1), (Control::Left, 2), (Control::Up, 3)] {
            key(world, code, (t * 1.6) as usize % 4 == turn && t < 5.0);
        }
        t >= 5.0
    });
    let report = act(move |world| {
        let mut frames = std::mem::take(&mut world.resource_mut::<Frames>().0);
        frames.sort_by(f32::total_cmp);
        let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        let size = |key: &str| status.lines().find_map(|l| l.strip_prefix(key)?.trim().strip_suffix(" kB")?.parse::<f32>().ok()).unwrap_or(0.0) / 1024.0;
        let mean = frames.iter().sum::<f32>() / frames.len() as f32;
        info!("demo {name}: {:.0} fps, {mean:.2} ms, slowest hundredth {:.2} ms, {:.0} MB of its own and {:.0} MB of files", 1000.0 / mean, frames[frames.len() * 99 / 100], size("RssAnon:"), size("RssFile:"));
    });
    vec![wait(1.2), run, report]
}

/// How fast frames can be drawn without waiting for the screen. Run it alone, at the size of a real screen.
fn speed() -> Vec<Step> {
    let mut steps = after_start(vec![
        act(|w| {
            w.query::<&mut Window>().single_mut(w).expect("there is a window").present_mode = PresentMode::AutoNoVsync;
            w.init_resource::<Frames>();
            w.resource_mut::<Play>().open = true;
        }),
        hour(10.0), jump(SpotKind::Queue, 1), wait(6.0),
    ]);
    steps.extend(clocked("speed_cafe"));
    for (name, kind, at) in [("speed_timber", SpotKind::Tree, 10.0), ("speed_moor", SpotKind::Spring, 10.0), ("speed_market", SpotKind::Market, 10.0), ("speed_night", SpotKind::Market, 21.5)] {
        steps.extend([hour(at), jump(kind, 0)]);
        steps.extend(clocked(name));
    }
    steps.extend([weather::storm(), jump(SpotKind::Tree, 0)]);
    steps.extend(clocked("speed_storm"));
    steps.extend([
        tap(Control::Skills), until(Mode::Skills),
    ]);
    steps.extend(clocked("speed_growth"));
    steps.extend([tap(Control::Back), until(Mode::World), act(|w| {
        let mut play = w.resource_mut::<Play>();
        play.pantry.add(Beans { variety: Variety::Valley, form: Form::Cherry, quality: 0.8, amount: 40 });
        play.pantry.add(Beans { variety: Variety::Valley, form: Form::Green, quality: 0.8, amount: 40 });
    }), jump(SpotKind::Wash, 0), wait(0.5), tap(Control::Use), until(Mode::Wash)]);
    steps.extend(clocked("speed_washing"));
    steps
}

/// Takes the ripest cherry until the light has moved on so far.
fn pick_until(time: f32) -> Step {
    use Control::*;
    let mut beat = 0;
    Box::new(move |world, _| {
        let game = world.resource::<Picking>();
        let over = game.branch.time > time || game.branch.over;
        let ready = |i: usize| game.branch.cherries[i].hangs() && game.branch.cherries[i].grade() != Grade::Green;
        let goal = (0..game.branch.cherries.len()).filter(|&i| ready(i)).max_by(|&a, &b| game.branch.cherries[a].ripeness.total_cmp(&game.branch.cherries[b].ripeness));
        let from = game.branch.place(game.cursor).0;
        let ahead = goal.map(|i| game.branch.place(i).0 - from);
        let there = goal == Some(game.cursor) || game.branch.held.is_some();
        beat += 1;
        let step = !over && !there && beat % 8 < 4;
        key(world, Left, step && ahead.is_some_and(|a| a < 0.0));
        key(world, Right, step && ahead.is_some_and(|a| a > 0.0));
        key(world, Space, there && !over);
        over
    })
}

/// Swings axe or pickaxe until `done`, letting go on the glint or after a fixed time, and walks to the soft spot if asked to.
fn swing(job: Job, late: Option<f32>, blows: usize) -> Step {
    use Control::*;
    let (mut held, mut struck) = (0.0, 0);
    Box::new(move |world, t| {
        let tools = world.resource::<Tools>();
        let (free, glints, gone) = (tools.is_free(), tools.glints(), tools.block(job).is_none() && t > 0.3);
        if gone || struck == blows && free || t > 18.0 {
            key(world, Use, false);
            return true;
        }
        held = if struck < blows { held + world.resource::<Time>().delta_secs() } else { 0.0 };
        if held > 0.0 && late.map_or(glints, |late| held > late) {
            struck += 1;
            held = -0.33;
        }
        key(world, Use, held > 0.0);
        false
    })
}

/// Walks around to every soft spot.
fn chase(job: Job) -> Step {
    let mut blow = swing(job, None, 1);
    let mut at = Side::Front;
    let mut rest = 0.5;
    Box::new(move |world, t| {
        let Some(soft) = world.resource::<Tools>().block(job).map(|b| b.soft) else { return t > 1.0 };
        rest -= world.resource::<Time>().delta_secs();
        if rest > 0.0 {
            return t > 20.0;
        }
        if soft != at {
            at = soft;
            beside(job, at)(world, 0.0);
            rest = 0.6;
        } else if blow(world, 0.0) {
            blow = swing(job, None, 1);
        }
        t > 20.0
    })
}

/// Stands on one side of a tree or a rock and looks at it.
fn beside(job: Job, side: Side) -> Step {
    act(move |w| {
        let (kind, i, half) = match job {
            Job::Tree(i) => (SpotKind::Tree, i, 17.0),
            Job::Rock(i) => (SpotKind::Rock, i, 28.0),
        };
        let at = w.resource::<Valley>().spot(kind, i).at();
        let off = match side {
            Side::Left => Vec2::new(-half, -3.0),
            Side::Right => Vec2::new(half, -3.0),
            Side::Front => Vec2::new(0.0, 6.0),
            Side::Behind => Vec2::new(0.0, -16.0),
        };
        put(w, at + off);
    })
}

/// Fells trees and breaks rocks, well and badly.
fn wild() -> Vec<Step> {
    use Control::*;
    let falls = || Box::new(|w: &mut World, _: f32| !w.resource::<Tools>().is_busy()) as Step;
    let (tree, rock) = (Job::Tree(2), Job::Rock(1));
    after_start(vec![
        hour(10.0), beside(tree, Side::Front), wait(1.2), shot("wild_tree"), act(|w| key(w, Use, true)), wait(0.35), shot("wild_raise"), Box::new(|w, _| w.resource::<Tools>().glints()), shot("wild_glint"), act(|w| key(w, Use, false)), wait(0.12), shot("wild_hit"), wait(0.6),
        beside(tree, Side::Left), wait(0.4), swing(tree, None, 1), shot("wild_left"), beside(tree, Side::Right), wait(0.4), act(|w| key(w, Use, true)), wait(0.4), shot("wild_right_raise"), wait(0.02), act(|w| key(w, Use, false)), wait(0.6), swing(tree, None, 9), wait(0.75), shot("wild_fall"), wait(0.5), shot("wild_fall_2"), wait(0.35), shot("wild_down"), falls(),
        check("there is wood on the ground", |p| lies(p, Material::Wood) >= 3 && !p.can_fell(2)), wait(0.6), tap(Use), wait(0.5), tap(Use), wait(0.5), shot("wild_stump"),
        beside(Job::Tree(4), Side::Left), wait(0.8), swing(Job::Tree(4), Some(0.06), 12), wait(0.3), shot("wild_tapping"), check("tapping takes ages", |p| p.can_fell(4)),
        beside(rock, Side::Front), wait(1.2), shot("wild_rock"), swing(rock, None, 1), shot("wild_rock_1"), beside(rock, Side::Right), wait(0.4), swing(rock, None, 1), shot("wild_rock_2"), beside(rock, Side::Left), wait(0.4), swing(rock, None, 9), wait(0.35), shot("wild_rubble"), falls(),
        check("the rock gave stone and copper", |p| lies(p, Material::Stone) >= 2 && lies(p, Material::Copper) >= 1 && !p.can_open(1)), wait(0.4), shot("wild_copper"),
    ])
}

fn lies(play: &Play, material: Material) -> usize {
    play.loose.iter().filter(|l| l.what == material).count()
}

fn fit(part: Part, metal: Metal) -> Step {
    act(move |w| _ = w.resource_mut::<Play>().fit(part, Gear { metal, quality: 0.8 }))
}

/// Strews things around the player.
fn strew(things: &'static [(Material, u32)]) -> Step {
    act(move |w| {
        let at = w.query::<&Player>().single(w).expect("there is a player").at;
        let mut play = w.resource_mut::<Play>();
        for &(material, amount) in things {
            play.find(material, amount, at.into());
        }
    })
}

/// Filling the pack on the way, throwing things out, and what better frames change.
fn pack() -> Vec<Step> {
    use Control::*;
    const LOAD: &[(Material, u32)] = &[(Material::Wood, 5), (Material::Stone, 3), (Material::Copper, 3), (Material::Clay, 2), (Material::Berry, 2)];
    after_start(vec![
        hour(10.0), jump(SpotKind::Tree, 3), wait(0.3), strew(LOAD), wait(1.0), shot("pack_ground"), check("berries go to the pockets", |p| p.pockets.len() == 2),
        act(|w| key(w, Use, true)), wait(0.3), shot("pack_first"), wait(0.5), shot("pack_second"), wait(1.6), shot("pack_full"), wait(1.6), act(|w| key(w, Use, false)), shot("pack_over"), wait(3.4), shot("pack_after"),
        check("things are in the pack", |p| p.pack.len() >= 6), check("nothing got lost", |p| p.pack.len() + p.loose.len() == 13),
        hold(Right, 0.3), tap(Remove), wait(0.14), shot("pack_throw"), wait(0.5), check("something was thrown", |p| p.pack.len() + p.loose.len() == 13), tap(Pack), wait(0.7), shot("pack_open"), hold(Left, 0.5), shot("pack_walk"), tap(Pack), wait(0.6), shot("pack_shut"),
        fit(Part::Frame, Metal::Iron), strew(&[(Material::Ironbark, 3)]), wait(0.3), hold(Use, 3.0), wait(0.3), shot("pack_iron"), check("a better frame holds more", |p| p.pack.len() >= 12),
        jump(SpotKind::Store, 1), wait(1.0), shot("pack_chest"), tap(Use), wait(0.8), shot("pack_unloaded"), check("the chest took it", |p| (3..=5).contains(&p.stored(Material::Wood)) && p.pack.is_empty() && p.pockets.is_empty()),
        fit(Part::Frame, Metal::Star), strew(LOAD), wait(2.4), shot("pack_star"), check("the best frame picks things up", |p| p.pack.len() >= 12), act(|w| w.resource_mut::<Play>().loose.clear()), wait(0.2), tap(Remove), wait(1.2), check("what was thrown stays away", |p| p.loose.len() == 1),
    ])
}

/// Heats the bar whenever it gets too stiff and strikes where there is most to move.
fn smith(blows: u32) -> Step {
    use Control::*;
    let mut heating = true;
    Box::new(move |world, t| {
        let mut work = world.resource_mut::<Smithing>();
        let forge = &mut work.forge;
        let (soft, burn) = forge.metal.glow();
        let enough = (soft + 0.18).min(burn - 0.05).min(forge.fire - 0.06);
        if forge.warmth() < soft + 0.07 {
            heating = true;
        } else if forge.warmth() > enough {
            heating = false;
        }
        if forge.raised == 0.0 {
            let over = |i: i32| (-2..=2).map(|d| forge.excess(((i + d) as f32 + 0.5) / 64.0)).sum::<f32>();
            let most = (1..63).max_by(|&a, &b| over(a).total_cmp(&over(b))).unwrap_or(32);
            forge.at = (most as f32 + 0.5) / 64.0;
        }
        let far = if forge.excess(forge.at) > 0.25 { 0.95 } else { 0.45 };
        let (raised, done) = (forge.raised, forge.blows >= blows || forge.likeness() > 0.94 || t > 20.0);
        key(world, Up, heating && !done);
        key(world, Space, !heating && !done && raised < far);
        done
    })
}

/// Which row of the forge's menu makes this.
fn plan(part: Part, metal: Metal) -> Vec<Step> {
    let row = metal as usize * Part::ALL.len() + part as usize;
    let mut steps = vec![jump(SpotKind::Forge, 0), wait(0.4), tap(Control::Use), until(Mode::Smithy), wait(0.2)];
    steps.extend((0..row).flat_map(|_| [tap(Control::Down), wait(0.07)]));
    steps
}

/// Copper over a wood fire, iron over the wrong one, and iron over the right one.
fn forge() -> Vec<Step> {
    use Control::*;
    let mut steps = after_start(vec![hour(10.0), act(|w| {
        let mut play = w.resource_mut::<Play>();
        [(Material::Wood, 9), (Material::Copper, 9), (Material::Iron, 9), (Material::Skystone, 3)].into_iter().for_each(|(m, n)| play.add_materials(m, n));
    }), jump(SpotKind::Forge, 0), wait(1.2), shot("forge_yard")]);
    let mut also = |more: Vec<Step>| steps.extend(more);
    also(plan(Part::Axe, Metal::Copper));
    also(vec![shot("forge_menu"), tap(Use), until(Mode::Forge), wait(0.3), smith(1), shot("forge_first"), smith(9), shot("forge_middle"), smith(60), shot("forge_shape"), act(|w| [Up, Space].into_iter().for_each(|k| key(w, k, false))), wait(0.3), tap(Use), wait(1.5), shot("forge_done"), tap(Use), until(Mode::World)]);
    also(vec![check("a good copper axe", |p| p.gear(Part::Axe).is_some_and(|g| g.metal == Metal::Copper && g.quality > 0.7)), wait(0.6), shot("forge_lit")]);
    also(plan(Part::Pick, Metal::Iron));
    also(vec![act(|w| w.resource_mut::<Play>().add_materials(Material::Ironbark, 1)), tap(Use), until(Mode::Forge), hold(Up, 9.0), shot("forge_dull"), hold(Space, 0.6), wait(0.2), shot("forge_stiff"), hold(Space, 0.6), wait(0.5), tap(Use), wait(1.2), shot("forge_bad"), tap(Use), until(Mode::World)]);
    also(vec![check("a wood fire makes no pickaxe", |p| p.gear(Part::Pick).is_some_and(|g| g.quality < 0.45)), act(|w| w.resource_mut::<Play>().add_materials(Material::Ironbark, 9))]);
    also(plan(Part::Frame, Metal::Iron));
    also(vec![tap(Use), until(Mode::Forge), wait(0.3), smith(8), shot("forge_iron"), smith(60), act(|w| [Up, Space].into_iter().for_each(|k| key(w, k, false))), wait(0.3), tap(Use), wait(1.2), shot("forge_iron_done"), tap(Use), until(Mode::World)]);
    also(vec![check("ironbark makes a good frame", |p| p.gear(Part::Frame).is_some_and(|g| g.metal == Metal::Iron && g.quality > 0.7))]);
    steps
}

/// Trees and rocks that the old tools cannot open, however well they are swung.
fn hard() -> Vec<Step> {
    let falls = || Box::new(|w: &mut World, _: f32| !w.resource::<Tools>().is_busy()) as Step;
    let (bark, moon, iron, sky) = (Job::Tree(15), Job::Tree(20), Job::Rock(12), Job::Rock(17));
    after_start(vec![
        hour(10.0), beside(bark, Side::Front), wait(1.3), shot("hard_ironbark"), swing(bark, None, 6), shot("hard_bounce"), check("the old axe bounces off", |p| p.can_fell(15)),
        fit(Part::Axe, Metal::Copper), beside(bark, Side::Left), wait(0.4), swing(bark, None, 30), wait(1.3), shot("hard_down"), falls(), check("the copper axe gets through", |p| lies(p, Material::Ironbark) >= 2),
        beside(moon, Side::Front), wait(1.3), shot("hard_moonwood"), swing(moon, None, 3), check("moonwood shrugs", |p| p.can_fell(20)),
        beside(iron, Side::Front), wait(1.3), shot("hard_iron"), beside(sky, Side::Front), wait(1.3), shot("hard_sky"), fit(Part::Pick, Metal::Iron), chase(sky), wait(0.4), shot("hard_sky_open"), falls(), check("the iron pickaxe opens skystone", |p| lies(p, Material::Skystone) >= 1),
    ])
}

fn farm() -> Vec<Step> {
    use Control::*;
    after_start(vec![
        act(|w| w.resource_mut::<Play>().pantry = Pantry::default()), jump(SpotKind::Plot, 3), wait(0.4),
        hold(Use, 0.45), shot("farm_water"), wait(0.5), check("the third bush was watered", |p| p.plots[3].watered),
        walk(SpotKind::Plot, 4), tap(Use), wait(0.6), check("a seed was planted", |p| p.plots[4].bush.is_some()),
        walk(SpotKind::Plot, 1), tap(Use), until(Mode::Pick), wait(0.6), shot("farm_pick_start"), Box::new(|w, _| matches!(w.resource::<Picking>().branch.bird.mood, Mood::Pecking(_, t) if t > 0.9)), shot("farm_bird"), pick_until(7.5), shot("farm_pick"), pick_until(10.0), shot("farm_pick_late"), pick_until(30.0),
        wait(1.5), shot("farm_pick_done"), tap(Use), until(Mode::World), check("cherries are in the bag", |p| p.pantry.count(|f| f == Form::Cherry) >= 8),
    ])
}

/// Keeps the wheel at its pace, tears leaves loose and skims off the skins.
fn mill(seconds: f32) -> Step {
    use Control::*;
    let mut trend = (0.0, 0.0);
    Box::new(move |world, t| {
        let over = t >= seconds || world.query::<&Outcome>().iter(world).next().is_some();
        let Eyes(off, leaves, skins) = *world.resource::<Eyes>();
        let dt = world.resource::<Time>().delta_secs().max(0.001);
        trend = (trend.0 + ((off - trend.1) / dt - trend.0) * 0.1, off);
        // Where the wheel is heading counts more than where it is.
        let soon = off + trend.0 * 0.9;
        key(world, Up, !over && (leaves || soon < -0.02 && t % 0.3 < 0.12));
        key(world, Down, !over && !leaves && (soon > 0.1 || soon > 0.02 && t % 0.3 < 0.12));
        key(world, Space, !over && skins >= 4 && t % 2.6 < 1.05);
        over
    })
}

/// Works the bellows and the crank until the time is over or the beans are nearly medium.
fn roaster(seconds: f32) -> Step {
    use Control::*;
    Box::new(move |world, t| {
        let Eyes(heat, ready, turns) = *world.resource::<Eyes>();
        let over = t >= seconds || ready;
        key(world, Space, !over && heat < 232.0);
        key(world, Right, !over && turns < 15);
        key(world, Left, !over && turns > 18);
        over
    })
}

fn beans() -> Vec<Step> {
    use Control::*;
    after_start(vec![
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            play.pantry = Pantry::default();
            play.pantry.add(Beans { variety: Variety::Valley, form: Form::Cherry, quality: 0.9, amount: 10 });
            play.add_materials(Material::Wood, 9);
        }),
        jump(SpotKind::Wash, 0), wait(0.5), tap(Use), until(Mode::Wash), wait(1.0), shot("beans_wash_open"), mill(9.0), shot("beans_wash"),
        mill(8.0), shot("beans_wash_later"), mill(8.0), shot("beans_wash_late"), mill(LIMIT_SECONDS - 1.0), mill(LIMIT_SECONDS - 1.0),
        wait(1.5), shot("beans_wash_done"), tap(Use), until(Mode::World), check("the beans are washed", |p| p.pantry.count(|f| f == Form::Washed) >= 8),
        jump(SpotKind::Bed, 0), wait(0.4), tap(Use), wait(0.9), shot("beans_bed"), check("the bed is full", |p| p.beds[0].beans.is_some()),
        act(|w| w.resource_mut::<Play>().pass(1.8)), wait(0.3), tap(Use), wait(0.45), shot("beans_rake"), wait(0.4), check("the beans were turned", |p| p.beds[0].still_hours < 0.5),
        act(|w| w.resource_mut::<Play>().beds[0].dryness = 1.0), wait(0.3), tap(Use), wait(0.7), check("green beans are in the bag", |p| p.pantry.count(|f| f == Form::Green) >= 8),
        jump(SpotKind::Roast, 0), wait(0.5), tap(Use), until(Mode::Roast), wait(1.0), tap(Up), wait(0.4), tap(Up), wait(0.3), shot("beans_roast_lay"), roaster(5.0), shot("beans_roast_green"), tap(Up), roaster(9.0), shot("beans_roast"), tap(Up),
        roaster(LIMIT_SECONDS - 1.0), tap(Use), wait(1.1), shot("beans_roast_drop"), play_out(Space, 1.0, 0.0), wait(1.5), shot("beans_roast_done"), tap(Use), until(Mode::World), check("roasted beans are in the bag", |p| p.pantry.count(|f| matches!(f, Form::Roasted(_))) >= 8),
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
    play.fit(Part::Burrs, Gear { metal: Metal::Iron, quality: 0.8 });
    play.pantry = Pantry::default();
    play.pantry.add(Beans { variety: Variety::Valley, form: Form::Roasted(RoastLevel::Medium), quality: 0.9, amount: 30 });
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
    also(vec![tap(Journal), until(Mode::Notebook), wait(0.4), tap(Right), wait(0.3), shot("bench_notebook"), tap(Down), tap(Down), tap(Down), tap(Down), tap(Down), tap(Down), wait(0.3), shot("bench_notebook_2"), tap(Back), until(Mode::World)]);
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
    let asked = || std::env::var("COFFEE_LANGUAGE").expect("demo.sh sets it");
    let mut steps = vec![until(Mode::Title), wait(0.6), act(move |_| assert_eq!(coffee_text::spoken(), asked())), tap(Down), tap(Use), wait(0.3), shot("screens_together"), tap(Up), wait(0.05), tap(Up), wait(0.05), tap(Up), wait(0.05), tap(Use), wait(0.2), shot("screens_code"), party::letters(|| "abc".into()), wait(0.1), party::enter(), wait(0.2), shot("screens_no_code"), tap(Use), wait(0.1), party::letters(|| coffee_net::Code::generate().to_string()), wait(0.1), party::enter(), wait(0.4), shot("screens_way"), tap(Back), wait(0.2), tap(Back), wait(0.2), tap(Down), tap(Down), tap(Use), wait(0.2), shot("screens_settings"), tap(Down), wait(0.2), tap(Down), wait(0.2), tap(Down), wait(0.2), tap(Down), wait(0.2), tap(Right), wait(0.2), shot("screens_other_language"), act(move |_| assert_ne!(coffee_text::spoken(), asked())), tap(Left), wait(0.1), tap(Back), wait(0.1), tap(Down), tap(Down), tap(Down), tap(Use), wait(0.2), shot("screens_keys"), tap(Back), wait(0.2)];
    steps.extend(start());
    let mut also = |more: Vec<Step>| steps.extend(more);
    let down = |times: usize| (0..times).flat_map(|_| [tap(Down), wait(0.07)]).collect::<Vec<_>>();
    also(vec![
        tap(Back), until(Mode::Paused), wait(0.2), tap(Down), tap(Down), tap(Down), tap(Use), wait(0.2), shot("screens_pause_keys"), tap(Back), wait(0.1), tap(Down), tap(Down), tap(Use), wait(0.2), shot("screens_pause_settings"), tap(Back), wait(0.1),
        tap(Down), tap(Use), wait(0.2), shot("screens_invite"), tap(Use), wait(0.2), shot("screens_invite_open"), tap(Use), wait(0.2), tap(Back), wait(0.1),
        tap(Down), tap(Down), tap(Down), tap(Down), tap(Use), until(Mode::Title), wait(0.3), tap(Down), tap(Down), tap(Down), tap(Use), wait(0.2), shot("screens_slots"), tap(Remove), wait(0.2), shot("screens_put_away"), tap(Back), wait(0.1), tap(Back), wait(0.2), tap(Use), until(Mode::World),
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
    also(vec![tap(Back), until(Mode::World), jump(SpotKind::Forge, 0), wait(0.3), tap(Use), until(Mode::Smithy), wait(0.2)]);
    also(down(17));
    also(vec![shot("screens_forge")]);
    also(vec![tap(Back), until(Mode::World), act(stock), act(|w| {
        let mut play = w.resource_mut::<Play>();
        let mut cup = Cup::default();
        for extra in Extra::ALL {
            (0..3).for_each(|_| _ = cup.add(extra));
        }
        RECIPES.iter().for_each(|r| _ = play.made.insert(r.drink, Best { score: 0.7, cup }));
        w.resource_mut::<Bench>().cup = cup;
    }), tap(Journal), until(Mode::Notebook), wait(0.2), shot("screens_discoveries")]);
    also((0..12).flat_map(|_| [tap(Down), wait(0.15)]).collect());
    also(vec![shot("screens_discoveries_2"), tap(Right), wait(0.2)]);
    also(down(5));
    also(vec![shot("screens_recipes")]);
    also(down(RECIPES.len() - 5));
    also(vec![tap(Back), until(Mode::World)]);
    also(to_bench());
    also(vec![at_tool(Tool::Cup), wait(0.3), shot("screens_cup"), at_tool(Tool::Board), wait(0.2)]);
    also((0..RECIPES.len()).flat_map(|_| [tap(Swap), wait(0.1)]).collect());
    also(vec![shot("screens_page"), tap(Back), until(Mode::World)]);
    steps
}

/// Every node of every tree, the longest list of bonuses, and what comes with each recipe.
fn trees() -> Vec<Step> {
    use Control::*;
    let mut steps = start();
    let mut also = |more: Vec<Step>| steps.extend(more);
    also(vec![jump(SpotKind::Stones, 0), wait(0.3), act(|w| {
        let mut play = w.resource_mut::<Play>();
        Skill::ALL.into_iter().for_each(|s| _ = play.practise(s, 4000.0, 4000.0, 1.0));
        play.skills.live(400_000.0);
        for which in Which::all().skip(1) {
            (0..which.tree().nodes.len()).cycle().take(40).for_each(|i| _ = play.skills.take(which, i));
        }
    }), wait(1.0), tap(Skills), until(Mode::Skills), wait(0.4)]);
    for (branch, name) in [(0, "trees_tree_1"), (1, "trees_tree_2"), (2, "trees_tree_3"), (3, "trees_tree_4"), (4, "trees_tree_5"), (5, "trees_tree_6")] {
        for slot in [16, 26, 36, 40, 50, 70].into_iter().chain((branch == 3).then_some(80)) {
            also(vec![choose(branch * 100 + slot), wait(0.12)]);
        }
        also(vec![choose(branch * 100 + 40), wait(0.5), shot(name)]);
    }
    also(vec![act(|w| {
        let mut play = w.resource_mut::<Play>();
        let nodes = Which::Great.tree().nodes.len();
        (0..nodes).cycle().take(nodes * 12).for_each(|i| _ = play.skills.take(Which::Great, i));
    }), tap(Back), until(Mode::World), tap(Skills), until(Mode::Skills), wait(0.2), tap(Swap), wait(0.4), shot("trees_tree_half"), tap(Swap), wait(0.4), shot("trees_tree_full"), tap(Color), wait(0.3), shot("trees_bonuses"), tap(Color)]);
    also(Skill::ALL.into_iter().flat_map(|_| [tap(Turn), wait(0.15)]).collect());
    also(vec![shot("trees_sapling"), tap(Back), until(Mode::World)]);
    for (i, recipe) in RECIPES.iter().filter(|r| matches!(r.source, coffee_sim::recipes::Source::Friend(..) | coffee_sim::recipes::Source::Traveller)).enumerate() {
        let villager = &VILLAGERS[i % VILLAGERS.len()];
        also(vec![
            act(move |w| {
                w.insert_resource(Talk { face: Face::Person(face_of(villager.id)), name: villager.name().into(), role: villager.role().into(), hearts: Some(3), page: Some((recipe, 1)), text: recipe.told().into() });
                w.resource_mut::<NextState<Mode>>().set(Mode::Talk);
            }),
            until(Mode::Talk), wait(0.25),
        ]);
        if i == 6 {
            also(vec![shot("trees_told")]);
        }
        also(vec![read()]);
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
        act(|w| w.resource_mut::<Play>().cup = Some(Coffee { drink: Drink::Latte, variety: Variety::Cloud, roast: RoastLevel::Light, beans: 0.9, shot: 0.9, art: coffee_sim::latte::Star::Gold, heat: Coffee::fresh() })),
        wait(0.5), hold(Right, 0.4), shot("cafe_carry"),
        meet(|p| p == Phase::Waiting, Vec2::new(0.0, 16.0)), wait(1.0), tap(Use), wait(0.6), shot("cafe_serve"), check("the guest paid", |p| p.today.cups == 1 && p.coins > 25), wait(0.8),
        jump(SpotKind::Market, 0), wait(0.4), tap(Use), until(Mode::Market), wait(0.4), tap(Use), wait(0.2), shot("cafe_market"), check("milk was bought", |p| p.milk == 5), tap(Back),
        until(Mode::World), hour(19.5), jump(SpotKind::WaterBed, 0), wait(0.4), tap(Use), until(Mode::Night), wait(6.6), shot("cafe_night"), tap(Use), until(Mode::World), wait(0.5),
        check("a new day began", |p| p.day == 2 && p.hour < 7.0),
        check("the save holds the new day", |p| crate::save::load(0).is_some_and(|saved| saved.day == 2 && saved.coins == p.coins)),
    ])
}
