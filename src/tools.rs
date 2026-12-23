//! Axe and pickaxe in the valley: hold to swing back, let go on the glint, walk to the soft spot.

use bevy::{platform::collections::HashMap, prelude::*, sprite::Anchor};
use coffee_sim::{
    gear::{Part, edge},
    material::Material,
    skills::{Perk, Stat},
    swing::{Arm, Block, Blow, Grain, Hit, Side, has_crystal},
};

use crate::{
    bag::Backpack,
    Mode, Play,
    anim::Sheets,
    controls::{Control, Controls},
    fx::{Fading, Fx, Puff},
    interact::{Action, Offer},
    player::{Facing, Player},
    world::{BUBBLE_LAYER, Map, Shows, Spot, SpotKind, place},
};

const GOLD: Color = Color::srgb(1.0, 0.9, 0.54);
/// Seconds from the shoulder into the wood, and back out of it.
const DOWN: f32 = 0.08;
const REBOUND: f32 = 0.09;
const RECOVER: f32 = 0.13;
/// Where the tool rests, how far back it goes and how far it comes down, in degrees.
const SHOULDER: f32 = 35.0;
const BACK: f32 = 135.0;
const LANDED: f32 = -80.0;
/// How high above the ground a trunk is cut.
const CUT: f32 = 23.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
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
    fn point(self, side: Side) -> Vec2 {
        let (half, height) = match self {
            Self::Tree(_) => (8.0, CUT),
            Self::Rock(_) => (19.0, 20.0),
        };
        match side {
            Side::Left => Vec2::new(-half - 1.0, height),
            Side::Right => Vec2::new(half - 1.0, height),
            Side::Front | Side::Behind => Vec2::new(-1.0, height),
        }
    }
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
    angle: f32,
    /// Where the blade is, seen from the player's feet, with up being up.
    blade: Vec2,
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

/// Axe or pickaxe in the player's hands.
#[derive(Component)]
struct InHand;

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
        .add_systems(PostStartup, |mut commands: Commands, sheets: Res<Sheets>| {
            let grip = Anchor(Vec2::new(-0.02, 0.5 - 23.0 / 26.0));
            commands.spawn((InHand, sheets.still("hand_tools", 0), grip, Transform::default(), Visibility::Hidden));
            commands.spawn((SoftSpot, sheets.looping("soft_spot", "pulse"), Transform::default(), Visibility::Hidden)).insert(Anchor::CENTER);
        })
        .add_systems(Update, work.run_if(in_state(Mode::World)))
        .add_systems(Update, (wobble, fall, sparkle, mark))
        .add_systems(PostUpdate, hold.before(TransformSystems::Propagate))
        .add_systems(OnExit(Mode::World), |mut tools: ResMut<Tools>, mut player: Single<&mut Player>| {
            tools.phase = Phase::Rest;
            player.pose = None;
        });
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
        tools.blocks.entry(job).or_insert_with(|| Block::new((fx.dice.0.unit() * 1e6) as u64, Grain::of(job.material(&map)), matches!(job, Job::Rock(i) if has_crystal(i, day))));
    }
    tools.blocks.values_mut().for_each(|block| block.rest(dt));
    let healed = |n: &Notch| tools.blocks.get(&Job::Tree(n.0)).is_some_and(|block| block.damage() == 0.0);
    notches.iter().filter(|(_, n)| healed(n)).for_each(|(entity, _)| fx.commands.entity(entity).despawn());
    let held = controls.pressed(Control::Use) || mouse.pressed(MouseButton::Left) && !pack.under_mouse;
    // Somebody who still holds the button from picking things up does not start to chop.
    tools.fresh = !held || tools.fresh && near.is_some();
    player.pose = None;
    match &mut tools.phase {
        Phase::Rest => {
            tools.angle = SHOULDER;
            if let Some(job) = near.filter(|_| held && tools.fresh) {
                let streak = tools.blocks[&job].streak;
                tools.fresh = false;
                player.facing = Facing::towards(job.at(&map) - Vec2::Y * 4.0 - player.at);
                tools.phase = Phase::Raise(job, Arm::new(streak, play.knows_how(Perk::CleanAxe)));
            }
        }
        Phase::Raise(job, arm) => {
            let before = arm.glints();
            arm.raise(dt);
            if arm.glints() && !before {
                fx.sounds.play("glint");
                fx.puff(Puff::Spark, player.at + Vec2::X * tools.blade.x, tools.blade.y, 7);
            }
            let shiver = (time.elapsed_secs() * 50.0).sin() * 3.0 * arm.tired();
            tools.angle = SHOULDER + (BACK - SHOULDER) * (1.0 - (1.0 - arm.drawn()).powi(2)) - 45.0 * arm.tired() + shiver;
            player.pose = Some(0);
            if !held {
                tools.phase = Phase::Strike { job: *job, arm: *arm, time: 0.0, blows: if arm.blow() == Blow::Double { 2 } else { 1 }, landed: false, bounced: false };
            }
        }
        Phase::Strike { job, arm, time, blows, landed, bounced } => {
            *time += dt;
            let job = *job;
            player.pose = Some(if *landed { 2 } else { 1 });
            if !*landed {
                tools.angle += (LANDED - tools.angle) * (dt / (DOWN - *time + dt).max(dt)).min(1.0);
                if *time >= DOWN {
                    *landed = true;
                    *time = 0.0;
                    *blows -= 1;
                    tools.angle = LANDED;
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
                    land(&mut fx, job, job.at(&map), from, double, Hit { soft, bounced: *bounced });
                    let entity = things.iter().find(|(_, s)| **s == job.shows()).map(|(entity, _)| entity);
                    if let Some(entity) = entity {
                        let lean = match from { Side::Left => -1.0, Side::Right => 1.0, _ => 0.5 };
                        fx.commands.entity(entity).insert(Wobble { age: 0.0, lean });
                        if let Job::Tree(i) = job && from != Side::Behind && !*bounced && !(done && last) {
                            notches.iter().filter(|(_, n)| n.0 == i && n.1 == from).for_each(|(old, _)| fx.commands.entity(old).despawn());
                            notch(&mut fx, i, job.at(&map), from, block.cuts[from as usize] > 2);
                        }
                    }
                    if double && last && !done && !*bounced {
                        fx.text(player.at, if streak > 1 { format!("x{streak}") } else { "Double!".into() }, GOLD);
                    }
                    if done && last {
                        finish(&mut fx, &mut play, tools, &map, job, from, &notches);
                    }
                }
            } else if *blows > 0 {
                tools.angle = LANDED + (60.0 - LANDED) * (*time / REBOUND).min(1.0);
                if *time > REBOUND {
                    (*time, *landed) = (0.0, false);
                }
            } else {
                let (up, seconds) = if *bounced { (BACK, 2.6 * RECOVER) } else { (SHOULDER, RECOVER) };
                tools.angle = LANDED + (up - LANDED) * (1.0 - (1.0 - (*time / seconds).min(1.0)).powi(2));
                if *time > seconds {
                    tools.phase = Phase::Rest;
                }
            }
        }
    }
}

fn land(fx: &mut Fx, job: Job, at: Vec2, from: Side, double: bool, hit: Hit) {
    let point = job.point(from);
    let chips = at + Vec2::X * point.x + Vec2::Y;
    if hit.bounced {
        fx.sounds.play("bounce");
        fx.puff(Puff::Spark, chips, point.y, 5);
        fx.shake.0 = fx.shake.0.max(0.4);
        return;
    }
    let (sound, puff) = match job {
        Job::Tree(_) => ("axe_hit", Puff::Chip),
        Job::Rock(_) => ("pick_hit", Puff::Shard),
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

fn notch(fx: &mut Fx, tree: usize, at: Vec2, from: Side, deep: bool) {
    let mut sprite = fx.sheets.still("notches", (from == Side::Front) as usize * 2 + deep as usize);
    sprite.flip_x = from == Side::Right;
    let (anchor, x) = match from {
        Side::Left => (Anchor::CENTER_LEFT, -9.0),
        Side::Right => (Anchor::CENTER_RIGHT, 8.0),
        _ => (Anchor::CENTER, -0.5),
    };
    fx.commands.spawn((Notch(tree, from), sprite, anchor, Transform::from_translation(place(at) + Vec3::new(x, CUT, 0.03))));
}

fn finish(fx: &mut Fx, play: &mut Play, tools: &mut Tools, map: &Map, job: Job, from: Side, notches: &Query<(Entity, &Notch)>) {
    let Some(block) = tools.blocks.remove(&job) else { return };
    play.get_used_to(match job {
        Job::Tree(_) => "Fell",
        Job::Rock(_) => "OpenRock",
    });
    let at = job.at(map);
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
            notches.iter().filter(|(_, n)| n.0 == i).for_each(|(entity, _)| fx.commands.entity(entity).try_despawn());
            let crown = fx.sheets.still(if material == Material::Wood { "timber" } else { material.id() }, 2);
            let pivot = Anchor(Vec2::new(45.5 / 92.0 - 0.5, CUT / 150.0 - 0.5));
            let transform = Transform::from_translation(place(at) + Vec3::new(-0.5, CUT, 0.06));
            fx.commands.spawn((Falling { at, way, angle: 0.03, speed: 0.0, down: 0.0, haul }, crown, pivot, transform));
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
                fx.text(at - Vec2::Y * 14.0, "The crystal broke", Color::srgb_u8(0xd9, 0xc8, 0xff));
            }
            give(fx, play, at, &haul, |n| n as f32 * 44.0 - 22.0);
            tools.settling = 1.1;
        }
    }
}

fn give(fx: &mut Fx, play: &mut Play, at: Vec2, haul: &[(Material, u32)], x: impl Fn(usize) -> f32) {
    fx.sounds.play("pickup");
    for (n, (material, amount)) in haul.iter().enumerate() {
        let at = at + Vec2::new(x(n), 0.0);
        play.find(*material, *amount, at.into());
        fx.text(at + Vec2::Y * 12.0, format!("+{amount} {}", material.name().to_lowercase()), GOLD);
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

fn fall(time: Res<Time>, mut play: ResMut<Play>, mut trees: Query<(Entity, &mut Falling, &mut Transform)>, mut fx: Fx) {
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
            fx.sounds.play("tree_fall");
            fx.shake.0 = 0.8;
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
fn sparkle(time: Res<Time>, play: Res<Play>, tools: Res<Tools>, map: Res<Map>, player: Single<&Player>, mut next: Local<f32>, mut fx: Fx) {
    *next -= time.delta_secs();
    if *next > 0.0 {
        return;
    }
    *next = 0.45;
    let keen = play.knows_how(Perk::TrueEar);
    for spot in map.spots.iter().filter(|s| s.kind == SpotKind::Rock && s.at().distance(player.at) < 300.0) {
        let cracked = tools.block(Job::Rock(spot.index)).is_some_and(|b| b.damage() > 0.4);
        if play.can_open(spot.index) && has_crystal(spot.index, play.day) && (keen || cracked) {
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
        transform.translation = place(job.at(&map)) + job.point(block.soft).extend(BUBBLE_LAYER);
    }
}

fn hold(
    time: Res<Time>,
    mode: Res<State<Mode>>,
    play: Res<Play>,
    offer: Res<Offer>,
    mut tools: ResMut<Tools>,
    sheets: Res<Sheets>,
    player: Single<(&Player, &Transform), Without<InHand>>,
    tool: Single<(&mut Sprite, &mut Transform, &mut Visibility), With<InHand>>,
    mut shown: Local<f32>,
) {
    let (player, stands) = player.into_inner();
    let (mut sprite, mut transform, mut visibility) = tool.into_inner();
    let job = match &tools.phase {
        Phase::Rest => offer.action.and_then(Job::of),
        Phase::Raise(job, _) | Phase::Strike { job, .. } => Some(*job),
    };
    let Some(job) = job.filter(|_| *mode == Mode::World) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    let left = player.facing == Facing::Left;
    let glints = matches!(&tools.phase, Phase::Raise(_, arm) if arm.glints());
    let tier = play.gear(job.tool()).map_or(0, |g| g.metal as usize + 1);
    *sprite = sheets.still("hand_tools", 2 * tier + matches!(job, Job::Rock(_)) as usize);
    sprite.flip_x = left;
    sprite.color = if glints { Color::srgb(2.6, 2.4, 1.8) } else { Color::WHITE };
    let way = if left { -1.0 } else { 1.0 };
    let resting = matches!(tools.phase, Phase::Rest);
    let back = ((tools.angle - LANDED) / (BACK - LANDED)).clamp(0.0, 1.0);
    let between = |landed: (f32, Vec2), raised: (f32, Vec2)| (landed.0 + (raised.0 - landed.0) * back, landed.1.lerp(raised.1, back));
    let (angle, hand) = match player.facing {
        Facing::Left | Facing::Right => between((LANDED, Vec2::new(6.0, 9.0)), (BACK, Vec2::new(-1.0, 14.0))),
        Facing::Up | Facing::Down if resting => (-28.0, Vec2::new(8.0, 9.0)),
        Facing::Up => between((-8.0, Vec2::new(3.0, 17.0)), (-150.0, Vec2::new(9.0, 16.0))),
        Facing::Down => between((-165.0, Vec2::new(5.0, 9.0)), (15.0, Vec2::new(7.0, 18.0))),
    };
    *shown += (angle - *shown) * (1.0 - (-45.0 * time.delta_secs()).exp());
    let turn = Rot2::degrees(*shown * way);
    let hand = Vec2::new(hand.x * way, hand.y);
    let depth = if resting { -0.02 } else { 0.02 };
    transform.translation = stands.translation + hand.extend(depth);
    transform.rotation = Quat::from_rotation_z(turn.as_radians());
    tools.blade = hand + turn * Vec2::Y * 17.0;
}
