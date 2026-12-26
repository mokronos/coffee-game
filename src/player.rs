use bevy::{prelude::*, sprite::Anchor};
use coffee_text::tr;
use coffee_sim::{
    pastimes::Feeling,
    skills::{Perk, Stat},
};

use crate::{
    Eye, Mode, Play, VIEW,
    anim::{Animation, Sheets},
    controls::{Control, Controls},
    fx::{Fading, Fx, Puff, Shake},
    save::Opened,
    settings::Settings,
    together::Party,
    ui::GOLD,
    world::{FLOOR, Map, SpotKind, place},
};

const WALK: f32 = 82.0;
const SPRINT: f32 = 142.0;
const DASH: f32 = 350.0;
const DASH_SECONDS: f32 = 0.17;
const DASH_REST: f32 = 0.45;
const GHOST_SECONDS: f32 = 0.028;
const SWIM: f32 = 46.0;
const SWIM_FAST: f32 = 66.0;
/// Where the water is deeper than this, in pixels from the bank, the ground is out of reach.
const DEEP: f32 = 11.0;
/// How far somebody sinks in before the water carries them.
const LEGS: f32 = 9.0;
const WADING: f32 = 0.62;
/// A strong stroke, and the rest after it.
const STROKE: f32 = 125.0;
const STROKE_REST: f32 = 0.8;
/// Seconds between the waves around somebody in the water.
const WAVES: f32 = 0.42;
/// How far two steps go. The feet move with the ground, however fast it passes.
const WALK_CYCLE: f32 = 50.0;
const RUN_CYCLE: f32 = 72.0;
/// Frames of the walking animations, see STEPS in art/people.py.
const STEPS: usize = 12;
/// Slower than this is standing, faster than this is running.
const STANDING: f32 = 12.0;
const RUNNING: f32 = 105.0;
const HOP_SECONDS: f32 = 0.2;
/// Down the waterfall, and until the pool lets somebody go.
const FALL_SECONDS: f32 = 0.62;
const TUMBLE: f32 = 0.8;
/// How fast time flies on a bench.
const REST: f32 = 4.5;
/// Half the width and the depth of the feet.
pub const BODY: (f32, f32) = (4.0, 3.0);

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Facing {
    #[default]
    Down,
    Up,
    Left,
    Right,
}

impl Facing {
    /// Picks the tag for this direction, given as down, up, left, right.
    pub fn of(self, tags: [&'static str; 4]) -> &'static str {
        tags[self as usize]
    }

    pub fn towards(delta: Vec2) -> Self {
        match (delta.x.abs() >= delta.y.abs() * 0.9, delta.x > 0.0, delta.y > 0.0) {
            (true, true, _) => Self::Right,
            (true, false, _) => Self::Left,
            (_, _, true) => Self::Down,
            _ => Self::Up,
        }
    }

    pub fn vector(self) -> Vec2 {
        [Vec2::Y, Vec2::NEG_Y, Vec2::NEG_X, Vec2::X][self as usize]
    }
}

/// Sitting, leaning or lying somewhere.
#[derive(Clone, Copy, PartialEq)]
pub struct Rest {
    pub pose: &'static str,
    pub height: f32,
    /// Time passes faster.
    pub flies: bool,
}

/// One picture of somebody with a tool, from the sheets of art/labour.py.
#[derive(Clone, Copy)]
pub struct Labour {
    pub sheet: &'static str,
    pub tag: &'static str,
    pub frame: usize,
    /// Nobody walks in the middle of a swing.
    pub binds: bool,
}

#[derive(Component)]
pub struct Player {
    pub at: Vec2,
    pub velocity: Vec2,
    pub facing: Facing,
    dash: Vec2,
    dash_left: f32,
    dash_rest: f32,
    ghost: f32,
    /// Goes from 0 to 1 with every two steps.
    stride: f32,
    /// Seconds left of a work animation.
    pub busy: f32,
    /// The work is down on the ground.
    pub stoops: bool,
    pub cheer: f32,
    /// Axe or pickaxe in both hands, see tools.rs.
    pub labour: Option<Labour>,
    pub rest: Option<Rest>,
    /// Where to stand after getting up.
    pub back: Vec2,
    /// Somewhere between the banks, and not on a bridge.
    pub in_water: bool,
    /// Too deep to stand.
    pub swimming: bool,
    /// Under the planks of a bridge.
    pub hidden: bool,
    /// How deep the legs are in the water, in pixels.
    pub sunk: f32,
    waves: f32,
    /// Seconds until the next refusal to take the coffee for a swim.
    refusal: f32,
    /// Seconds left under water.
    pub under: f32,
    /// Walks this way by itself, through doors.
    pub led: Option<Vec2>,
    /// Moves the picture, with y pointing up.
    pub offset: Vec2,
    /// On the way down the waterfall.
    pub falls: bool,
    /// Where a hop started, how high it goes and how much of it is left.
    hop: (Vec2, f32, f32),
}

impl Player {
    fn new(at: Vec2) -> Self {
        Self {
            at,
            velocity: Vec2::ZERO,
            facing: Facing::Down,
            dash: Vec2::ZERO,
            dash_left: 0.0,
            dash_rest: 0.0,
            ghost: 0.0,
            stride: 0.0,
            busy: 0.0,
            stoops: false,
            cheer: 0.0,
            labour: None,
            rest: None,
            back: at,
            in_water: false,
            swimming: false,
            hidden: false,
            sunk: 0.0,
            waves: 0.0,
            refusal: 0.0,
            under: 0.0,
            falls: false,
            led: None,
            offset: Vec2::ZERO,
            hop: (at, 0.0, 0.0),
        }
    }

    pub fn settle(&mut self, at: Vec2, rest: Rest) {
        self.back = self.at;
        self.hop(at, 5.0);
        self.rest = Some(rest);
        self.velocity = Vec2::ZERO;
        self.facing = Facing::Down;
    }

    pub fn stand_up(&mut self) {
        if let Some(rest) = self.rest.take() {
            self.hop(self.back, 5.0);
            self.hop.0.y -= rest.height;
            self.offset = Vec2::ZERO;
        }
    }

    /// Shuffles over to a better place to work from, as far as there is room.
    pub fn shuffle(&mut self, map: &Map, to: Vec2, far: f32) {
        let step = (to - self.at).clamp_length_max(far);
        for axis in [Vec2::X, Vec2::Y] {
            let to = self.at + step * axis;
            if !map.grid.blocks(to.into(), BODY.0, BODY.1) {
                self.at = to;
            }
        }
    }

    /// Whether there is a wall in the way, or water that is better left alone.
    fn is_stopped(&self, map: &Map, to: Vec2, careful: bool) -> bool {
        let grid = &map.grid;
        // Below the planks there is only the way along the water.
        if self.in_water && grid.is_below_bridge(self.at.into()) && grid.depth(to.into()) == 0.0 {
            return true;
        }
        let dry = careful || !self.in_water && grid.is_below_bridge(self.at.into());
        if !dry {
            return grid.blocks_swimmer(to.into(), BODY.0, BODY.1);
        }
        // Whoever has just climbed out still hangs over the edge.
        if grid.blocks(self.at.into(), BODY.0, BODY.1) { is_wet(map, to) || grid.blocks_swimmer(to.into(), BODY.0, BODY.1) } else { grid.blocks(to.into(), BODY.0, BODY.1) }
    }

    /// Jumps to a place in a small arc.
    pub fn hop(&mut self, to: Vec2, height: f32) {
        self.back = self.at;
        self.hop = (self.at, height, 1.0);
        self.at = to;
    }
}

/// Where the camera looks when it does not follow the player.
#[derive(Resource, Default)]
pub struct Focus {
    /// A point on the map and how much of the usual view is shown around it.
    pub on: Option<(Vec2, f32)>,
    zoom: f32,
    pub at: Vec2,
}

impl Focus {
    /// Moves close to something that is worked on.
    pub fn close_up(&mut self, at: Vec2) {
        self.on = Some((at, CLOSEUP_ZOOM));
    }

    /// Cuts to a view instead of gliding there.
    pub fn jump(&mut self, (at, zoom): (Vec2, f32)) {
        *self = Self { on: Some((at, zoom)), zoom, at };
    }

    /// Goes on from another view at once.
    pub fn cut(&mut self, (at, zoom): (Vec2, f32)) {
        *self = Self { on: None, zoom, at };
    }

    /// Skips the zoom, for scenes that cover the whole screen.
    pub fn reset_zoom(&mut self) {
        self.zoom = 1.0;
    }
}

/// How fast somebody walks through a door.
pub const STEP_IN: f32 = 46.0;
const CLOSEUP_ZOOM: f32 = 0.42;

pub fn plugin(app: &mut App) {
    app.init_resource::<Focus>()
        .add_systems(PostStartup, spawn)
        .add_observer(|_: On<Opened>, map: Res<Map>, mut player: Single<&mut Player>| **player = Player::new(doorstep(&map)))
        .add_systems(Update, (walk.run_if(in_state(Mode::World)), look, follow).chain())
        .add_systems(Update, rest)
        .add_systems(OnExit(Mode::World), |mut player: Single<&mut Player>| player.velocity = Vec2::ZERO);
}

fn spawn(mut commands: Commands, sheets: Res<Sheets>, map: Res<Map>, mut focus: ResMut<Focus>) {
    let at = doorstep(&map);
    *focus = Focus { on: None, zoom: 1.0, at };
    commands.spawn((Player::new(at), sheets.looping("player", "idle"), Transform::from_translation(place(at))));
}

pub fn doorstep(map: &Map) -> Vec2 {
    map.spot(SpotKind::Home, 0).stand() + Vec2::Y * 10.0
}

fn walk(
    controls: Res<Controls>,
    time: Res<Time>,
    map: Res<Map>,
    mut play: ResMut<Play>,
    player: Single<(Entity, &mut Player, &Sprite, &Transform)>,
    mut fx: Fx,
) {
    let (entity, mut player, sprite, transform) = player.into_inner();
    let dt = time.delta_secs();
    player.busy -= dt;
    player.cheer -= dt;
    player.dash_rest -= dt;
    player.under -= dt;
    player.hop.2 -= dt / if player.falls { FALL_SECONDS } else { HOP_SECONDS };
    if player.falls {
        if player.hop.2 <= 0.0 {
            plunge(&mut player, &mut play, &mut fx);
        } else {
            fx.puff(Puff::Water, player.at.lerp(player.hop.0, player.hop.2.powi(2)), 0.0, 1);
        }
        return;
    }
    if let Some(led) = player.led {
        player.velocity = led;
        player.at += led * dt;
        player.stride = (player.stride + led.length() * dt / WALK_CYCLE) % 1.0;
        return;
    }
    let axis = |neg, pos| controls.pressed(pos) as i8 as f32 - controls.pressed(neg) as i8 as f32;
    let input = Vec2::new(axis(Control::Left, Control::Right), axis(Control::Up, Control::Down)).normalize_or_zero();
    let sprinting = controls.pressed(Control::Sprint);
    if player.rest.is_some() {
        player.velocity = Vec2::ZERO;
        (player.in_water, player.swimming, player.hidden, player.sunk) = (false, false, false, 0.0);
        if input != Vec2::ZERO {
            player.stand_up();
        }
        return;
    }
    let working = player.busy > 0.0 || player.labour.is_some_and(|l| l.binds) || player.under > 0.0;

    if input != Vec2::ZERO && !working {
        player.cheer = 0.0;
        // Keep looking sideways on diagonals unless the player turns around.
        let keeps = input.dot(player.facing.vector()) > 0.5;
        if !keeps {
            player.facing = Facing::towards(input);
        }
    }
    if controls.just_pressed(Control::Space) && player.dash_rest <= 0.0 && !working && play.cup.is_none() && !player.in_water && !play.knows_how(Perk::LightFeet) {
        player.dash = if input == Vec2::ZERO { player.facing.vector() } else { input };
        player.dash_left = DASH_SECONDS;
        player.dash_rest = DASH_SECONDS + DASH_REST;
        player.ghost = 0.0;
        fx.puff(Puff::Dust, player.at, 2.0, 12);
        fx.squash(entity);
        fx.sounds.play("dash");
    }

    if controls.just_pressed(Control::Space) && player.swimming && player.dash_rest <= 0.0 && !working {
        let way = if input == Vec2::ZERO { player.facing.vector() } else { input };
        player.velocity += way * STROKE;
        player.dash_rest = STROKE_REST;
        if !player.hidden {
            fx.puff(Puff::Water, player.at, 2.0, 12);
            fx.ring(player.at, "ring");
        }
        fx.sounds.play_at("splash", 0.35, 1.3);
    }

    if player.dash_left > 0.0 {
        player.dash_left -= dt;
        player.velocity = player.dash * DASH * (0.45 + 0.55 * (player.dash_left / DASH_SECONDS).max(0.0));
        player.ghost -= dt;
        if player.ghost <= 0.0 {
            player.ghost = GHOST_SECONDS;
            let mut ghost = sprite.clone();
            ghost.color = Color::srgba(0.55, 0.95, 0.9, 0.55);
            let behind = transform.translation - Vec3::Z * 0.05;
            fx.commands.spawn((ghost, Anchor::BOTTOM_CENTER, Transform::from_translation(behind), Fading(2.4)));
        }
    } else {
        let light = if play.knows_how(Perk::LightFeet) { 0.25 } else { 0.0 };
        let speed = match (player.swimming, sprinting) {
            (false, false) => WALK,
            (false, true) => SPRINT,
            (true, false) => SWIM,
            (true, true) => SWIM_FAST,
        } * (1.0 + light + play.stat(Stat::Walk)) * play.bather.pace() * if player.sunk > 1.0 && !player.swimming { WADING } else { 1.0 };
        let target = if working { Vec2::ZERO } else { input * speed };
        let grip = match (player.swimming, target == Vec2::ZERO) {
            (true, true) => 2.2,
            (true, false) => 4.0,
            (false, true) => 16.0,
            (false, false) => 11.0,
        };
        let velocity = player.velocity;
        player.velocity += (target - velocity) * (1.0 - (-grip * dt).exp());
    }

    let depth = if player.in_water { map.grid.depth(player.at.into()) } else { 0.0 };
    // Whoever still touches the ground is only tugged at.
    let hold = (depth / DEEP).clamp(0.0, 1.0).powi(2);
    let step = (player.velocity + Vec2::from(map.river.flow(player.at.into())) * hold) * dt;
    let parts = (step.length() / 2.0).ceil().max(1.0);
    let careful = play.cup.is_some();
    for _ in 0..parts as usize {
        for axis in [Vec2::X, Vec2::Y] {
            let to = player.at + step * axis / parts;
            if let Some(foot) = map.grid.below_fall(to.into()).filter(|_| player.in_water && step.y > 0.0) {
                player.hop(Vec2::from(foot) + Vec2::Y * 16.0, 9.0);
                player.falls = true;
                player.velocity = Vec2::ZERO;
                player.facing = Facing::Down;
                fx.sounds.play_at("dash", 0.8, 0.7);
                return;
            }
            if !player.is_stopped(&map, to, careful) {
                player.at = to;
                // Whoever wades steps onto a bridge, whoever swims passes below it.
                player.in_water = is_wet(&map, to) || (player.swimming || player.hidden) && map.grid.depth(to.into()) > 0.0;
                continue;
            }
            player.velocity *= Vec2::ONE - axis;
            if player.in_water {
                continue;
            }
            if careful && player.refusal <= 0.0 && input.dot(axis) != 0.0 && !map.grid.blocks_swimmer(to.into(), BODY.0, BODY.1) {
                player.refusal = 4.0;
                fx.text(player.at, tr!("not-with-coffee"), GOLD);
            }
            slide_around_corner(&map, &mut player, input, axis, dt);
        }
    }
    player.refusal -= dt;
    get_wet(&map, &mut player, &mut play, &mut fx, dt);

    let speed = player.velocity.length();
    if speed < STANDING {
        player.stride = 0.1;
        return;
    }
    let before = player.stride;
    player.stride += speed * dt / if speed > RUNNING { RUN_CYCLE } else { WALK_CYCLE };
    // A foot comes down at the start and in the middle.
    if (before * 2.0).floor() != (player.stride * 2.0).floor() {
        if player.sunk > 2.0 {
            fx.sounds.play_at("splash", 0.16, 1.5 + 0.3 * fx.dice.0.unit());
            fx.puff(Puff::Water, player.at, 1.0, 3);
        } else if player.dash_left <= 0.0 {
            fx.sounds.play_at(map.footstep(player.at), 0.5, 0.92 + 0.16 * fx.dice.0.unit());
            if play.bather.is_dripping() {
                fx.sounds.play_at("sink", 0.12, 1.5 + 0.4 * fx.dice.0.unit());
                leave_print(&mut fx, &player, player.stride >= 1.0);
            }
            if speed > RUNNING {
                let heel = player.at - player.velocity.normalize() * 5.0;
                fx.puff(Puff::Dust, heel, 1.0, 2);
            }
        }
        player.stride %= 1.0;
    }
}

/// Arrives in the pool below the waterfall, head first.
fn plunge(player: &mut Player, play: &mut Play, fx: &mut Fx) {
    player.falls = false;
    player.under = TUMBLE;
    fx.shake.0 = fx.shake.0.max(0.5);
    fx.sounds.play("splash");
    fx.sounds.play_at("splash", 0.9, 0.6);
    fx.puff(Puff::Water, player.at, 4.0, 46);
    fx.puff(Puff::Steam, player.at, 2.0, 14);
    for ring in [Vec2::ZERO, Vec2::new(-7.0, 3.0), Vec2::new(7.0, 3.0)] {
        fx.ring(player.at + ring, "ring");
    }
    play.go_over_the_falls();
}

/// In the water, and not on a bridge over it.
fn is_wet(map: &Map, at: Vec2) -> bool {
    map.grid.depth(at.into()) > 0.0 && !map.grid.is_below_bridge(at.into())
}

/// Wading, swimming, and everything that splashes on the way.
fn get_wet(map: &Map, player: &mut Player, play: &mut Play, fx: &mut Fx, dt: f32) {
    let depth = if player.in_water { map.grid.depth(player.at.into()) } else { 0.0 };
    let swims = depth > if player.swimming { DEEP - 3.0 } else { DEEP };
    if swims != player.swimming {
        player.swimming = swims;
        player.under = 0.0;
        fx.sounds.play_at("splash", if swims { 0.6 } else { 0.35 }, 1.2);
        fx.puff(Puff::Water, player.at, 4.0, if swims { 18 } else { 8 });
        if swims && play.is_new_to("Swim") {
            fx.text(player.at, tr!("cold-water"), GOLD);
        }
        if swims {
            play.get_used_to("Swim");
        }
    }
    player.hidden = player.in_water && map.grid.is_below_bridge(player.at.into());
    let sunk = if swims { LEGS } else { LEGS * (depth / DEEP).min(1.0) };
    player.sunk += (sunk - player.sunk) * (1.0 - (-14.0 * dt).exp());
    player.waves -= dt * if player.velocity.length() > STANDING { 1.6 } else { 1.0 };
    if player.sunk > 2.0 && player.waves <= 0.0 && player.under <= 0.0 && !player.hidden {
        player.waves = WAVES;
        fx.ring(player.at - Vec2::Y * 1.0, "ring");
    }
}

/// Wet feet can be seen for a while.
fn leave_print(fx: &mut Fx, player: &Player, left: bool) {
    let way = player.velocity.normalize_or(Vec2::Y);
    let at = player.at + way.perp() * if left { 2.5 } else { -2.5 };
    let size = if way.x.abs() > way.y.abs() { Vec2::new(4.0, 2.0) } else { Vec2::new(2.0, 4.0) };
    let print = Sprite::from_color(Color::srgba(0.12, 0.16, 0.28, 0.34), size);
    fx.commands.spawn((print, Transform::from_xyz(at.x, -at.y, FLOOR + 0.05), Fading(0.05)));
}

/// Walking straight into the edge of something nudges you past it.
fn slide_around_corner(map: &Map, player: &mut Player, input: Vec2, axis: Vec2, dt: f32) {
    let along = Vec2::new(axis.y, axis.x);
    if (input * axis).length() < 0.9 {
        return;
    }
    let free = |at: Vec2| !map.grid.blocks(at.into(), BODY.0, BODY.1);
    let nudge = WALK * dt;
    let way = [3.0, 6.0, 9.0, 12.0].into_iter().flat_map(|reach| [-reach, reach]).find(|reach| {
        let around = player.at + along * *reach;
        free(player.at + along * reach.signum() * nudge) && free(around) && free(around + input * 4.0)
    });
    if let Some(reach) = way {
        player.at += along * reach.signum() * nudge;
    }
}

/// Time flies once everybody rests, and stands still while the line to the host is cut.
fn rest(mode: Res<State<Mode>>, party: Res<Party>, player: Single<&Player>, mut time: ResMut<Time<Virtual>>, mut was: Local<(bool, bool)>) {
    let flies = player.rest.is_some_and(|rest| rest.flies) && **mode == Mode::World && party.all_doze();
    let now = (flies, party.is_cut());
    if *was != now {
        *was = now;
        time.set_relative_speed(if flies { REST } else { 1.0 });
        if now.1 { time.pause() } else { time.unpause() }
    }
}

fn look(time: Res<Time>, clock: Res<Time<Virtual>>, sheets: Res<Sheets>, play: Res<Play>, mode: Res<State<Mode>>, window: Single<&Window>, player: Single<(&Player, &mut Animation, &mut Transform, &mut Sprite)>) {
    let (player, mut animation, mut transform, mut sprite) = player.into_inner();
    let speed = player.velocity.length();
    let facing = player.facing;
    let moves = speed > STANDING && *mode == Mode::World;
    let labour = player.labour.filter(|l| l.binds || !moves && player.busy <= 0.0 && player.cheer <= 0.0 && player.rest.is_none());
    let sheet = labour.map_or("player", |l| l.sheet);
    animation.change(&sheets, sheet, &mut sprite);
    let steps = |animation: &mut Animation, tags| animation.hold(facing.of(tags), (player.stride.fract() * STEPS as f32) as usize);
    match () {
        _ if player.swimming && moves => animation.play(facing.of(["swim_down", "swim_up", "swim_left", "swim_right"])),
        _ if player.swimming => animation.play("float"),
        _ if player.rest.is_some() => animation.play(player.rest.map_or("sit", |rest| rest.pose)),
        _ if player.cheer > 0.0 => animation.play("cheer"),
        _ if labour.is_some() => labour.into_iter().for_each(|l| animation.hold(l.tag, l.frame)),
        _ if player.busy > 0.0 && player.stoops => animation.play(facing.of(["crouch_down", "crouch_up", "crouch_left", "crouch_right"])),
        _ if player.busy > 0.0 => animation.play(facing.of(["work_down", "work_up", "work_left", "work_right"])),
        _ if player.dash_left > 0.0 => animation.play(facing.of(["dash_down", "dash_up", "dash_left", "dash_right"])),
        _ if play.cup.is_some() && moves => steps(&mut animation, ["carry_down", "carry_up", "carry_left", "carry_right"]),
        _ if play.cup.is_some() => animation.play("carry_idle"),
        _ if moves && speed > RUNNING => steps(&mut animation, ["run_down", "run_up", "run_left", "run_right"]),
        _ if moves => steps(&mut animation, ["walk_down", "walk_up", "walk_left", "walk_right"]),
        _ => animation.play(facing.of(["idle", "idle_up", "idle_left", "idle_right"])),
    }
    animation.speed = 1.0 / clock.relative_speed();
    let wet = play.bather.wet;
    let cold = play.bather.feeling() == Feeling::Cold;
    let (blue, seen) = (0.16 * wet + 0.1 * cold as u8 as f32, player.under <= 0.0 && !player.hidden);
    sprite.color = Color::srgba(1.0 - blue, 1.0 - 0.4 * blue, 1.0, seen as u8 as f32);
    // What is under water cannot be seen. Whoever swims has a picture for that.
    let sunk = if player.swimming || player.rest.is_some() { 0.0 } else { player.sunk.round() };
    let whole = sheets.size(sheet);
    let rect = (sunk > 0.0).then(|| Rect::new(0.0, 0.0, whole.x, whole.y - sunk));
    if sprite.rect != rect {
        sprite.rect = rect;
    }
    let left = player.hop.2.clamp(0.0, 1.0);
    let left = if player.falls { 1.0 - (1.0 - left).powi(2) } else { left };
    let (from, height, _) = player.hop;
    let arc = height * 4.0 * left * (1.0 - left);
    let at = player.at.lerp(from, left);
    let shiver = if cold && seen { (time.elapsed_secs() * 74.0).sin() * 0.6 } else { 0.0 };
    let up = player.offset.y + arc + player.rest.map_or(0.0, |rest| rest.height) * (1.0 - left);
    let stands = place(player.at);
    transform.translation = snapped(Vec3::new(at.x + player.offset.x + shiver, up - at.y, stands.z), &window);
}

/// Rounds to whole screen pixels, which keeps pixel art crisp while it moves smoothly.
fn snapped(at: Vec3, window: &Window) -> Vec3 {
    let pixels = (window.physical_width() as f32 / VIEW.x).min(window.physical_height() as f32 / VIEW.y).max(1.0);
    ((at.truncate() * pixels).round() / pixels).extend(at.z)
}

fn follow(
    time: Res<Time>,
    map: Res<Map>,
    window: Single<&Window>,
    player: Single<&Player>,
    mut focus: ResMut<Focus>,
    mut shake: ResMut<Shake>,
    settings: Res<Settings>,
    camera: Single<(&mut Transform, &mut Projection), (With<Eye>, Without<Player>)>,
) {
    let dt = time.delta_secs();
    let (mut transform, mut projection) = camera.into_inner();
    let Projection::Orthographic(projection) = &mut *projection else { return };
    let (target, zoom) = focus.on.unwrap_or_else(|| map.view(&player));
    let old = focus.zoom;
    focus.zoom += (zoom - old) * (1.0 - (-7.0 * dt).exp());
    if (focus.zoom - zoom).abs() < 0.002 {
        focus.zoom = zoom;
    }
    projection.scale = focus.zoom;

    let at = focus.at;
    focus.at += (target - at) * (1.0 - (-6.0 * dt).exp());
    let aspect = window.width() / window.height();
    let half = Vec2::new(VIEW.x.max(VIEW.y * aspect), VIEW.y.max(VIEW.x / aspect)) * focus.zoom / 2.0;
    let edge = half.min(map.size / 2.0);
    let at = if map.is_inside(focus.at) { focus.at } else { focus.at.clamp(edge, map.size - edge) };

    shake.0 = (shake.0 - dt * 2.5).max(0.0);
    let t = time.elapsed_secs() * 60.0;
    let jolt = Vec2::new((t * 1.3).sin(), (t * 1.7).cos()) * shake.0 * shake.0 * 5.0 * settings.shake as u8 as f32;
    transform.translation = snapped(Vec3::new(at.x + jolt.x, -at.y + jolt.y, 0.0), &window);
}
