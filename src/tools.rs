//! Axe and pickaxe in the valley: hold to swing back, let go on the glint, walk to the soft spot.

use bevy::{platform::collections::HashMap, prelude::*, sprite::Anchor};
use coffee_text::{self as text, tr};
use coffee_sim::{
    boons::Boon,
    gear::{Part, edge, needed},
    material::Material,
    skills::{Perk, Stat},
    swing::{Arm, Block, Blow, Grain, Hit, Side, has_crystal},
};
use serde::{Deserialize, Serialize};

use crate::{
    bag::Backpack,
    Mode, Play,
    anim::Sheets,
    controls::{Control, Controls},
    fx::{Fading, Fx, Puff, Scenery},
    interact::{Action, Offer},
    player::{Facing, Labour, Player},
    save::Opened,
    together::{Happened, Happening, Party, is_alive},
    world::{BUBBLE_LAYER, Map, Shows, Spot, SpotKind, nearness, place},
};

const GOLD: Color = Color::srgb(1.0, 0.9, 0.54);
/// Seconds from the shoulder into the wood, how long the blade stays there, and the way back.
const DOWN: f32 = 0.09;
const STAY: f32 = 0.08;
const REBOUND: f32 = 0.1;
const RECOVER: f32 = 0.2;
const RECOIL: f32 = 0.36;
/// Frames of the tags in art/labour.py.
const RAISE: f32 = 7.0;
const STRIKE: f32 = 3.0;
const BACK: f32 = 4.0;
const WIPE: f32 = 12.0;
/// How much warmer every blow makes, how fast that passes, and from when on it shows.
const TOGETHER: f32 = 5.0;
const TOIL: f32 = 0.11;
const COOL: f32 = 0.05;
const SWEATY: f32 = 0.3;
/// Pixels per second on the way to a good stance.
const SHUFFLE: f32 = 55.0;
/// How high above the ground a trunk is cut.
const CUT: f32 = 23.0;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Job {
    Tree(usize),
    Rock(usize),
}

impl Job {
    fn of(action: Action) -> Option<Self> {
        match action {
            Action::Fell(i) => Some(Self::Tree(i)),
            Action::OpenRock(i) => Some(Self::Rock(i)),
            _ => None,
        }
    }

    fn spot(self, map: &Map) -> &Spot {
        match self {
            Self::Tree(i) => map.spot(SpotKind::Tree, i),
            Self::Rock(i) => map.spot(SpotKind::Rock, i),
        }
    }

    fn at(self, map: &Map) -> Vec2 {
        self.spot(map).at()
    }

    /// What it is made of.
    fn material(self, map: &Map) -> Material {
        self.spot(map).item.expect("the map says what trees and rocks are made of")
    }

    fn tool(self) -> Part {
        match self {
            Self::Tree(_) => Part::Axe,
            Self::Rock(_) => Part::Pick,
        }
    }

    fn shows(self) -> Shows {
        match self {
            Self::Tree(i) => Shows::Timber(i),
            Self::Rock(i) => Shows::Ore(i),
        }
    }

    /// Where a blow from this side lands, seen from the foot, with up being up.
    fn point(self, map: &Map, side: Side) -> Vec2 {
        let (half, height) = match self {
            Self::Tree(_) => (8.0, CUT),
            Self::Rock(i) if map.spot(SpotKind::Rock, i).item == Some(Material::Crystal) => (12.0, 18.0),
            Self::Rock(_) => (19.0, 20.0),
        };
        match side {
            Side::Left => Vec2::new(-half - 1.0, height),
            Side::Right => Vec2::new(half - 1.0, height),
            Side::Front | Side::Behind => Vec2::new(-1.0, height),
        }
    }

    /// Where to stand so that the blade ends where the blow lands.
    fn stance(self, map: &Map, side: Side, now: Vec2) -> Vec2 {
        let (reach, across) = match self {
            Self::Tree(_) => (18.0, 3.0),
            Self::Rock(_) => (17.0, 0.0),
        };
        let foot = self.at(map);
        let edge = self.point(map, Side::Right).x + 1.0;
        match side {
            Side::Left => foot + Vec2::new(-edge - reach, 2.0),
            Side::Right => foot + Vec2::new(edge + reach, 2.0),
            Side::Front => foot + Vec2::new(across, 9.0),
            Side::Behind => now.with_x(foot.x),
        }
    }

    fn grain(self, map: &Map) -> Grain {
        Grain::of(self.material(map))
    }

    fn sheet(self, play: &Play) -> &'static str {
        let tier = play.gear(self.tool()).map_or(0, |g| g.metal as usize + 1);
        match self {
            Self::Tree(_) => ["axe_old_work", "axe_copper_work", "axe_iron_work", "axe_star_work"][tier],
            Self::Rock(_) => ["pick_old_work", "pick_copper_work", "pick_iron_work", "pick_star_work"][tier],
        }
    }
}

/// The tool it takes for something that only laughs at the one at hand.
pub fn wanted(play: &Play, what: Material, tool: Part) -> Option<String> {
    let grain = Grain::of(what);
    if grain.yields_to(edge(play.gear(tool)) * (1.0 + play.stat(Stat::Strength))) {
        return None;
    }
    needed(grain).map(|metal| tr!("too-hard", tool = text::inside(&tr!("forged", metal = metal.name(), part = text::inside(tool.name())))))
}

#[derive(Default)]
enum Phase {
    #[default]
    Rest,
    Raise(Job, Arm),
    /// Coming down, once or twice.
    Strike { job: Job, arm: Arm, time: f32, blows: u32, landed: bool, bounced: bool },
}

#[derive(Resource, Default)]
pub struct Tools {
    phase: Phase,
    blocks: HashMap<Job, Block>,
    day: u32,
    /// The button was let go since the last blow.
    fresh: bool,
    /// Seconds until the dust has settled.
    settling: f32,
    /// How warm the work has made somebody, from 0 to 1.
    warm: f32,
    /// Seconds since the last tree or rock gave in, until the forehead is dry again.
    wiping: Option<f32>,
    sweat: f32,
    /// What a friend has just struck, and when.
    helped: Option<(Job, f32)>,
    /// The pictures of the tool that was used last.
    last: Option<&'static str>,
}

impl Tools {
    pub fn is_busy(&self) -> bool {
        self.settling > 0.0 || !matches!(self.phase, Phase::Rest)
    }

    #[cfg(feature = "dev")]
    pub fn glints(&self) -> bool {
        matches!(&self.phase, Phase::Raise(_, arm) if arm.glints())
    }

    #[cfg(feature = "dev")]
    pub fn is_free(&self) -> bool {
        matches!(self.phase, Phase::Rest)
    }

    pub fn block(&self, job: Job) -> Option<&Block> {
        self.blocks.get(&job)
    }

    /// The picture of a rock that is not broken yet.
    pub fn cracks(&self, rock: usize) -> usize {
        match self.block(Job::Rock(rock)).map_or(0.0, Block::damage) {
            d if d < 0.3 => 0,
            d if d < 0.65 => 2,
            _ => 3,
        }
    }
}

#[derive(Component)]
struct SoftSpot;

#[derive(Component)]
struct Notch(usize, Side);

/// Shivers after a blow.
#[derive(Component)]
struct Wobble {
    age: f32,
    lean: f32,
}

#[derive(Component)]
struct Falling {
    at: Vec2,
    way: f32,
    angle: f32,
    speed: f32,
    down: f32,
    haul: Vec<(Material, u32)>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Tools>()
        .add_observer(|_: On<Opened>, mut commands: Commands, mut tools: ResMut<Tools>, traces: Query<Entity, Or<(With<Notch>, With<Falling>)>>| {
            *tools = default();
            traces.iter().for_each(|entity| commands.entity(entity).despawn());
        })
        .add_systems(PostStartup, |mut commands: Commands, sheets: Res<Sheets>| {
            commands.spawn((SoftSpot, sheets.looping("soft_spot", "pulse"), Transform::default(), Visibility::Hidden)).insert(Anchor::CENTER);
        })
        .add_systems(Update, work.run_if(in_state(Mode::World)))
        .add_systems(Update, (watch, wobble, fall, sparkle.run_if(is_alive), mark))
        .add_systems(OnExit(Mode::World), |mut tools: ResMut<Tools>, mut player: Single<&mut Player>| {
            tools.phase = Phase::Rest;
            tools.wiping = None;
            player.labour = None;
        });
}

/// The tag of a step for whichever way somebody faces.
fn tag(step: &str, facing: Facing) -> &'static str {
    let tags = match step {
        "raise" => ["raise_down", "raise_up", "raise_left", "raise_right"],
        "glint" => ["glint_down", "glint_up", "glint_left", "glint_right"],
        "strain" => ["strain_down", "strain_up", "strain_left", "strain_right"],
        "strike" => ["strike_down", "strike_up", "strike_left", "strike_right"],
        "hit" => ["hit_down", "hit_up", "hit_left", "hit_right"],
        "back" => ["back_down", "back_up", "back_left", "back_right"],
        "bounce" => ["bounce_down", "bounce_up", "bounce_left", "bounce_right"],
        _ => ["ready_down", "ready_up", "ready_left", "ready_right"],
    };
    facing.of(tags)
}

/// Where the blade is while the tool is all the way back, and how high.
fn gleam(job: Job, facing: Facing) -> (Vec2, f32) {
    let (x, height) = match (job, facing) {
        (Job::Tree(_), Facing::Up) => (20.0, 6.0),
        (Job::Tree(_), Facing::Down) => (-24.0, 15.0),
        (Job::Tree(_), _) => (-19.0, 6.0),
        (Job::Rock(_), Facing::Up) => (0.0, 17.0),
        (Job::Rock(_), Facing::Down) => (0.0, 45.0),
        (Job::Rock(_), _) => (-24.0, 25.0),
    };
    (Vec2::X * if facing == Facing::Left { -x } else { x }, height)
}

fn side(facing: Facing) -> Side {
    match facing {
        Facing::Up => Side::Front,
        Facing::Down => Side::Behind,
        Facing::Right => Side::Left,
        Facing::Left => Side::Right,
    }
}

fn work(
    time: Res<Time>,
    controls: Res<Controls>,
    mouse: Res<ButtonInput<MouseButton>>,
    offer: Res<Offer>,
    map: Res<Map>,
    things: Query<(Entity, &Shows)>,
    notches: Query<(Entity, &Notch)>,
    mut tools: ResMut<Tools>,
    mut play: ResMut<Play>,
    pack: Res<Backpack>,
    mut player: Single<&mut Player>,
    mut party: ResMut<Party>,
    mut fx: Fx,
) {
    let dt = time.delta_secs();
    let tools = &mut *tools;
    tools.settling -= dt;
    if tools.day != play.day {
        tools.day = play.day;
        tools.blocks.clear();
        notches.iter().for_each(|(entity, _)| fx.commands.entity(entity).despawn());
    }
    let near = offer.action.and_then(Job::of);
    if let Some(job) = near {
        let day = tools.day;
        tools.blocks.entry(job).or_insert_with(|| Block::new((fx.dice.0.unit() * 1e6) as u64, job.grain(&map), matches!(job, Job::Rock(i) if has_crystal(i, day))));
    }
    tools.blocks.values_mut().for_each(|block| block.rest(dt));
    let healed = |n: &Notch| tools.blocks.get(&Job::Tree(n.0)).is_some_and(|block| block.damage() == 0.0);
    notches.iter().filter(|(_, n)| healed(n)).for_each(|(entity, _)| fx.commands.entity(entity).despawn());
    let held = controls.pressed(Control::Use) || mouse.pressed(MouseButton::Left) && !pack.under_mouse;
    // Somebody who still holds the button from picking things up does not start to chop.
    tools.fresh = !held || tools.fresh && near.is_some();
    tools.warm = (tools.warm - COOL * dt).max(0.0);
    let seconds = time.elapsed_secs();
    let beat = |fps: f32, frames: usize| (seconds * fps) as usize % frames;
    let sheet = |job: Job, play: &Play| job.sheet(play);
    player.labour = None;
    match &mut tools.phase {
        Phase::Rest => {
            if let Some(job) = near {
                player.labour = Some(Labour { sheet: sheet(job, &play), tag: tag("ready", player.facing), frame: beat(4.0, 4), binds: false });
            }
            if let Some(job) = near.filter(|_| held && tools.fresh) {
                let streak = tools.blocks[&job].streak;
                tools.fresh = false;
                tools.wiping = None;
                player.facing = Facing::towards(job.at(&map) - Vec2::Y * 4.0 - player.at);
                tools.phase = Phase::Raise(job, Arm::new(streak, play.knows_how(Perk::CleanAxe)));
            }
        }
        Phase::Raise(job, arm) => {
            let before = arm.glints();
            arm.raise(dt);
            let to = job.stance(&map, side(player.facing), player.at);
            player.shuffle(&map, to, SHUFFLE * dt);
            if arm.glints() && !before {
                let (at, height) = gleam(*job, player.facing);
                fx.sounds.play("glint");
                fx.puff(Puff::Spark, player.at + at, height, 7);
            }
            let (step, frame) = match () {
                _ if arm.glints() => ("glint", beat(20.0, 3)),
                _ if arm.drawn() >= 1.0 => ("strain", beat(14.0, 4) + if arm.tired() > 0.5 { 4 } else { 0 }),
                _ => ("raise", ((1.0 - (1.0 - arm.drawn()).powf(1.6)) * RAISE) as usize),
            };
            player.labour = Some(Labour { sheet: sheet(*job, &play), tag: tag(step, player.facing), frame, binds: true });
            tools.sweat -= dt * if arm.tired() > 0.0 { 2.0 } else { 1.0 };
            if tools.warm + arm.tired() > SWEATY && tools.sweat < 0.0 {
                tools.sweat = 0.42 - 0.24 * tools.warm;
                fx.puff(Puff::Sweat, player.at, 24.0, 1);
            }
            if !held {
                tools.phase = Phase::Strike { job: *job, arm: *arm, time: 0.0, blows: if arm.blow() == Blow::Double { 2 } else { 1 }, landed: false, bounced: false };
            }
        }
        Phase::Strike { job, arm, time, blows, landed, bounced } => {
            *time += dt;
            let job = *job;
            let mut show = |step, share: f32, frames: f32| {
                player.labour = Some(Labour { sheet: sheet(job, &play), tag: tag(step, player.facing), frame: (share.clamp(0.0, 0.99) * frames) as usize, binds: true });
            };
            if !*landed {
                show("strike", *time / DOWN, STRIKE);
                if *time >= DOWN {
                    *landed = true;
                    *time = 0.0;
                    *blows -= 1;
                    show("hit", 0.0, 4.0);
                    tools.warm = (tools.warm + TOIL).min(1.0);
                    let from = side(player.facing);
                    let Some(block) = tools.blocks.get_mut(&job) else {
                        tools.phase = Phase::Rest;
                        return;
                    };
                    // The second blow is already counted in the first one.
                    let double = arm.blow() == Blow::Double;
                    let mut soft = false;
                    if !double || *blows == 1 {
                        let hit = block.strike(arm, from, edge(play.gear(job.tool())) * (1.0 + play.stat(Stat::Strength)));
                        (*bounced, soft) = (hit.bounced, hit.soft);
                    }
                    let last = *blows == 0;
                    let (streak, done) = (block.streak, block.is_done());
                    land(&mut fx, &map, job, from, double, Hit { soft, bounced: *bounced });
                    if tools.warm > SWEATY {
                        fx.puff(Puff::Sweat, player.at, 24.0, 3);
                    }
                    if *bounced {
                        let words = wanted(&play, job.material(&map), job.tool()).unwrap_or_else(|| tr!("clean-blow").into());
                        fx.text(player.at, words, GOLD);
                    }
                    leave_mark(&mut fx, &map, &things, &notches, job, block, from, *bounced || done && last);
                    if !*bounced && tools.helped.is_some_and(|(what, when)| what == job && seconds - when < TOGETHER) {
                        if !play.boons().iter().any(|(boon, _)| *boon == Boon::Team) {
                            fx.text(player.at, tr!("team-work"), GOLD);
                            fx.sounds.play("star2");
                        }
                        play.enjoy(Boon::Team);
                    }
                    party.tell(Happening::Struck { job, block: block.clone(), from, bounced: *bounced });
                    if double && last && !done && !*bounced {
                        fx.text(player.at, if streak > 1 { format!("x{streak}") } else { tr!("double").into() }, GOLD);
                    }
                    if done && last {
                        finish(&mut fx, &mut play, &mut party, tools, &map, job, from, &notches);
                    }
                }
            } else if *bounced {
                show("bounce", *time / RECOIL, 4.0);
                if *time > RECOIL {
                    tools.phase = Phase::Rest;
                }
            } else if *blows > 0 {
                let up = (*time - 0.5 * STAY) / REBOUND;
                if up < 0.0 { show("hit", *time / STAY, 4.0) } else { show("strike", 1.0 - up, STRIKE) }
                if up > 1.0 {
                    (*time, *landed) = (0.0, false);
                }
            } else if *time < STAY {
                show("hit", *time / STAY, 4.0);
            } else {
                show("back", (*time - STAY) / RECOVER, BACK);
                if *time > STAY + RECOVER || held && tools.fresh {
                    tools.phase = Phase::Rest;
                }
            }
        }
    }
    if let Some(wiped) = &mut tools.wiping {
        *wiped += dt;
        let frame = (*wiped - 0.5) * 6.0;
        if player.velocity.length() > 12.0 || frame > WIPE {
            tools.wiping = None;
        } else if frame >= 0.0
            && let Some(sheet) = tools.last
        {
            player.facing = Facing::Down;
            player.labour = Some(Labour { sheet, tag: "wipe", frame: frame as usize, binds: false });
        }
    }
}

fn land(fx: &mut Fx, map: &Map, job: Job, from: Side, double: bool, hit: Hit) {
    let at = job.at(map);
    let sings = job.material(map) == Material::Crystal;
    if sings {
        fx.sounds.play_at("star1", 0.7, if hit.bounced { 1.6 } else { 1.2 });
    }
    let point = job.point(map, from);
    let chips = at + Vec2::X * point.x + Vec2::Y;
    if hit.bounced {
        fx.sounds.play("bounce");
        fx.puff(Puff::Spark, chips, point.y, 5);
        fx.shake.0 = fx.shake.0.max(0.4);
        return;
    }
    let (sound, puff) = match job {
        Job::Tree(_) => ("axe_hit", Puff::Chip),
        Job::Rock(_) => ("pick_hit", if sings { Puff::Gem } else { Puff::Shard }),
    };
    fx.sounds.play(sound);
    fx.puff(puff, chips, point.y, if double { 11 } else { 6 });
    if let Job::Tree(_) = job {
        fx.puff(Puff::Leaf, at, 90.0, if double { 7 } else { 3 });
    }
    if hit.soft {
        fx.puff(Puff::Spark, chips, point.y, 12);
    }
    fx.shake.0 = fx.shake.0.max(if double { 0.36 } else { 0.2 });
}

/// The tree or rock shivers, and a cut stays in the bark.
fn leave_mark<const MINE: bool>(fx: &mut Fx<MINE>, map: &Map, things: &Query<(Entity, &Shows)>, notches: &Query<(Entity, &Notch)>, job: Job, block: &Block, from: Side, whole: bool) {
    let Some((entity, _)) = things.iter().find(|(_, s)| **s == job.shows()) else { return };
    let lean = match from { Side::Left => -1.0, Side::Right => 1.0, _ => 0.5 };
    fx.commands.entity(entity).insert(Wobble { age: 0.0, lean });
    if let Job::Tree(i) = job && from != Side::Behind && !whole {
        notches.iter().filter(|(_, n)| n.0 == i && n.1 == from).for_each(|(old, _)| fx.commands.entity(old).despawn());
        notch(fx, i, job.at(map), from, block.cuts[from as usize] > 2);
    }
}

/// What others do with their tools.
fn watch(time: Res<Time>, mut happened: MessageReader<Happened>, map: Res<Map>, things: Query<(Entity, &Shows)>, notches: Query<(Entity, &Notch)>, mut tools: ResMut<Tools>, mut fx: Scenery) {
    for Happened(_, happening) in happened.read() {
        match happening {
            Happening::Struck { job, block, from, bounced } => {
                leave_mark(&mut fx, &map, &things, &notches, *job, block, *from, *bounced || block.is_done());
                tools.blocks.insert(*job, block.clone());
                tools.helped = Some((*job, time.elapsed_secs()));
            }
            Happening::Felled { tree, way } => {
                tools.blocks.remove(&Job::Tree(*tree));
                topple(&mut fx, &map, *tree, *way, Vec::new(), &notches);
            }
            _ => {}
        }
    }
}

/// The trunk comes down, and with it whatever was in it.
fn topple<const MINE: bool>(fx: &mut Fx<MINE>, map: &Map, tree: usize, way: f32, haul: Vec<(Material, u32)>, notches: &Query<(Entity, &Notch)>) {
    let job = Job::Tree(tree);
    let (at, material) = (job.at(map), job.material(map));
    notches.iter().filter(|(_, n)| n.0 == tree).for_each(|(entity, _)| fx.commands.entity(entity).try_despawn());
    let crown = fx.sheets.still(if material == Material::Wood { "timber" } else { material.id() }, 2);
    let pivot = Anchor(Vec2::new(45.5 / 92.0 - 0.5, CUT / 150.0 - 0.5));
    let transform = Transform::from_translation(place(at) + Vec3::new(-0.5, CUT, 0.06));
    fx.commands.spawn((Falling { at, way, angle: 0.03, speed: 0.0, down: 0.0, haul }, crown, pivot, transform));
}

fn notch<const MINE: bool>(fx: &mut Fx<MINE>, tree: usize, at: Vec2, from: Side, deep: bool) {
    let mut sprite = fx.sheets.still("notches", (from == Side::Front) as usize * 2 + deep as usize);
    sprite.flip_x = from == Side::Right;
    let (anchor, x) = match from {
        Side::Left => (Anchor::CENTER_LEFT, -9.0),
        Side::Right => (Anchor::CENTER_RIGHT, 8.0),
        _ => (Anchor::CENTER, -0.5),
    };
    fx.commands.spawn((Notch(tree, from), sprite, anchor, Transform::from_translation(place(at) + Vec3::new(x, CUT, 0.03))));
}

fn finish(fx: &mut Fx, play: &mut Play, party: &mut Party, tools: &mut Tools, map: &Map, job: Job, from: Side, notches: &Query<(Entity, &Notch)>) {
    let Some(block) = tools.blocks.remove(&job) else { return };
    play.get_used_to(match job {
        Job::Tree(_) => "Fell",
        Job::Rock(_) => "OpenRock",
    });
    let at = job.at(map);
    (tools.wiping, tools.last) = (Some(0.0), Some(job.sheet(play)));
    match job {
        Job::Tree(i) => {
            let material = job.material(map);
            let haul = play.fell(i, material, block.score());
            let way = match from {
                Side::Left => 1.0,
                Side::Right => -1.0,
                _ if fx.dice.0.unit() < 0.5 => 1.0,
                _ => -1.0,
            };
            topple(fx, map, i, way, haul, notches);
            party.tell(Happening::Felled { tree: i, way });
            fx.sounds.play("tree_creak");
            tools.settling = 2.6;
        }
        Job::Rock(i) => {
            let ore = block.ore(play.knows_how(Perk::SoftStrike));
            let haul = play.open_rock(i, job.material(map), ore, block.score());
            fx.sounds.play("rock_break");
            fx.puff(Puff::Shard, at, 14.0, 34);
            fx.puff(Puff::Dust, at, 6.0, 16);
            fx.shake.0 = 0.55;
            if block.crystal && haul.iter().all(|h| h.0 != Material::Crystal) {
                fx.text(at - Vec2::Y * 14.0, tr!("crystal-broke"), Color::srgb_u8(0xd9, 0xc8, 0xff));
            }
            give(fx, play, at, &haul, |n| n as f32 * 44.0 - 22.0);
            tools.settling = 1.1;
        }
    }
}

fn give<const MINE: bool>(fx: &mut Fx<MINE>, play: &mut Play, at: Vec2, haul: &[(Material, u32)], x: impl Fn(usize) -> f32) {
    if !haul.is_empty() {
        fx.sounds.play("pickup");
    }
    for (n, (material, amount)) in haul.iter().enumerate() {
        let at = at + Vec2::new(x(n), 0.0);
        play.find(*material, *amount, at.into());
        fx.gain(at + Vec2::Y * 12.0, material.id(), amount);
    }
}

fn wobble(mut commands: Commands, time: Res<Time>, mut shaken: Query<(Entity, &mut Wobble, &mut Transform)>) {
    for (entity, mut wobble, mut transform) in &mut shaken {
        wobble.age += time.delta_secs();
        let swing = 0.035 * wobble.lean * (-wobble.age * 9.0).exp() * (wobble.age * 42.0).cos();
        transform.rotation = Quat::from_rotation_z(if wobble.age > 0.6 { 0.0 } else { swing });
        if wobble.age > 0.6 {
            commands.entity(entity).remove::<Wobble>();
        }
    }
}

fn fall(time: Res<Time>, mut play: ResMut<Play>, player: Single<&Player>, mut trees: Query<(Entity, &mut Falling, &mut Transform)>, mut fx: Scenery) {
    let dt = time.delta_secs();
    for (entity, mut tree, mut transform) in &mut trees {
        if tree.down > 0.0 {
            tree.down += dt;
            if tree.down > 0.7 {
                fx.commands.entity(entity).insert(Fading(1.6)).remove::<Falling>();
            }
            continue;
        }
        tree.speed += (0.25 + 5.0 * tree.angle.sin()) * dt;
        tree.angle += tree.speed * dt;
        if tree.angle > 1.5 {
            tree.angle = 1.5;
            tree.down = dt;
            let near = nearness(tree.at, player.at, 420.0).sqrt();
            fx.sounds.play_at("tree_fall", near, 1.0);
            fx.shake.0 = fx.shake.0.max(0.8 * near);
            for step in 2..7 {
                let at = tree.at + Vec2::new(tree.way * step as f32 * 19.0, -8.0);
                fx.puff(Puff::Leaf, at, 12.0, 9);
                fx.puff(Puff::Dust, at, 2.0, 5);
            }
            let way = tree.way;
            give(&mut fx, &mut play, tree.at, &tree.haul, |n| way * (40.0 + 44.0 * n as f32));
        }
        transform.rotation = Quat::from_rotation_z(-tree.way * tree.angle);
    }
}

/// Rocks with a crystal inside give themselves away once they crack, or to somebody who can hear it.
fn sparkle(time: Res<Time>, play: Res<Play>, tools: Res<Tools>, map: Res<Map>, player: Single<&Player>, mut next: Local<f32>, mut fx: Scenery) {
    *next -= time.delta_secs();
    if *next > 0.0 {
        return;
    }
    *next = 0.45;
    let keen = play.knows_how(Perk::TrueEar);
    for spot in map.spots.iter().filter(|s| s.kind == SpotKind::Rock && s.at().distance(player.at) < 300.0) {
        let cracked = tools.block(Job::Rock(spot.index)).is_some_and(|b| b.damage() > 0.4);
        if play.can_open(spot.index) && (spot.item == Some(Material::Crystal) || has_crystal(spot.index, play.day) && (keen || cracked)) {
            let at = spot.at() + Vec2::new(fx.dice.0.range(-14.0, 14.0), 1.0);
            let height = fx.dice.0.range(10.0, 32.0);
            fx.puff(Puff::Gem, at, height, 2);
        }
    }
}

fn mark(mode: Res<State<Mode>>, offer: Res<Offer>, tools: Res<Tools>, map: Res<Map>, spot: Single<(&mut Transform, &mut Visibility), With<SoftSpot>>) {
    let (mut transform, mut visibility) = spot.into_inner();
    let job = match &tools.phase {
        Phase::Rest => offer.action.and_then(Job::of),
        Phase::Raise(job, _) | Phase::Strike { job, .. } => Some(*job),
    };
    let block = job.and_then(|job| Some((job, tools.block(job)?))).filter(|_| *mode == Mode::World);
    visibility.set_if_neq(if block.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    if let Some((job, block)) = block {
        transform.translation = place(job.at(&map)) + job.point(&map, block.soft).extend(BUBBLE_LAYER);
    }
}
