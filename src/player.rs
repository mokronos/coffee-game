use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::skills::{Perk, Stat};

use crate::{
    Mode, Play, VIEW,
    anim::{Animation, Sheets},
    controls::{Control, Controls},
    fx::{Fading, Fx, Puff, Shake},
    settings::Settings,
    world::{Map, SpotKind, place},
};

const WALK: f32 = 82.0;
const SPRINT: f32 = 142.0;
const DASH: f32 = 350.0;
const DASH_SECONDS: f32 = 0.17;
const DASH_REST: f32 = 0.45;
const GHOST_SECONDS: f32 = 0.028;
const SWIM: f32 = 46.0;
const SWIM_FAST: f32 = 66.0;
/// How far two steps go. The feet move with the ground, however fast it passes.
const WALK_CYCLE: f32 = 50.0;
const RUN_CYCLE: f32 = 72.0;
/// Frames of the walking animations, see STEPS in art/people.py.
const STEPS: usize = 12;
/// Slower than this is standing, faster than this is running.
const STANDING: f32 = 12.0;
const RUNNING: f32 = 105.0;
const HOP_SECONDS: f32 = 0.2;
/// How fast time flies on a bench.
const REST: f32 = 4.5;
const BODY: (f32, f32) = (4.0, 3.0);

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

    fn vector(self) -> Vec2 {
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
    /// A frame of the work animation, for swings that follow the button.
    pub pose: Option<usize>,
    pub rest: Option<Rest>,
    /// Where to stand after getting up, and where the last swim began.
    pub back: Vec2,
    pub swimming: bool,
    /// Seconds left under water.
    pub under: f32,
    /// Moves the picture, with y pointing up.
    pub offset: Vec2,
    /// Where a hop started, how high it goes and how much of it is left.
    hop: (Vec2, f32, f32),
}

impl Player {
    pub fn settle(&mut self, at: Vec2, rest: Rest) {
        self.back = self.at;
        self.hop(at, 5.0);
        self.rest = Some(rest);
        self.velocity = Vec2::ZERO;
        self.facing = Facing::Down;
    }

    pub fn stand_up(&mut self) {
        if self.rest.take().is_some() {
            self.hop(self.back, 5.0);
        }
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

    /// Skips the zoom, for scenes that cover the whole screen.
    pub fn reset_zoom(&mut self) {
        self.zoom = 1.0;
    }
}

const CLOSEUP_ZOOM: f32 = 0.42;

pub fn plugin(app: &mut App) {
    app.init_resource::<Focus>()
        .add_systems(PostStartup, spawn)
        .add_systems(Update, (walk.run_if(in_state(Mode::World)), look, follow).chain())
        .add_systems(Update, rest)
        .add_systems(OnExit(Mode::World), |mut player: Single<&mut Player>| player.velocity = Vec2::ZERO);
}

fn spawn(mut commands: Commands, sheets: Res<Sheets>, map: Res<Map>, mut focus: ResMut<Focus>) {
    let at = map.spot(SpotKind::Home, 0).stand() + Vec2::Y * 10.0;
    *focus = Focus { on: None, zoom: 1.0, at };
    commands.spawn((
        Player {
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
            pose: None,
            rest: None,
            back: at,
            swimming: false,
            under: 0.0,
            offset: Vec2::ZERO,
            hop: (at, 0.0, 0.0),
        },
        sheets.looping("player", "idle"),
        Transform::from_translation(place(at)),
    ));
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
    player.hop.2 -= dt / HOP_SECONDS;
    let axis = |neg, pos| controls.pressed(pos) as i8 as f32 - controls.pressed(neg) as i8 as f32;
    let input = Vec2::new(axis(Control::Left, Control::Right), axis(Control::Up, Control::Down)).normalize_or_zero();
    let sprinting = controls.pressed(Control::Sprint);
    if player.rest.is_some() {
        player.velocity = Vec2::ZERO;
        if input != Vec2::ZERO {
            player.stand_up();
        }
        return;
    }
    let working = player.busy > 0.0 || player.pose.is_some() || player.under > 0.0;

    if input != Vec2::ZERO && !working {
        player.cheer = 0.0;
        // Keep looking sideways on diagonals unless the player turns around.
        let keeps = input.dot(player.facing.vector()) > 0.5;
        if !keeps {
            player.facing = Facing::towards(input);
        }
    }
    if controls.just_pressed(Control::Space) && player.dash_rest <= 0.0 && !working && play.cup.is_none() && !player.swimming && !play.knows_how(Perk::LightFeet) {
        player.dash = if input == Vec2::ZERO { player.facing.vector() } else { input };
        player.dash_left = DASH_SECONDS;
        player.dash_rest = DASH_SECONDS + DASH_REST;
        player.ghost = 0.0;
        fx.puff(Puff::Dust, player.at, 2.0, 12);
        fx.squash(entity);
        fx.sounds.play("dash");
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
        } * (1.0 + light + play.stat(Stat::Walk));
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

    let step = player.velocity * dt;
    let parts = (step.length() / 2.0).ceil().max(1.0);
    for _ in 0..parts as usize {
        for axis in [Vec2::X, Vec2::Y] {
            let to = player.at + step * axis / parts;
            let blocked = if player.swimming { map.grid.blocks_swimmer(to.into(), BODY.0) } else { map.grid.blocks(to.into(), BODY.0, BODY.1) };
            if !blocked {
                player.at = to;
            } else {
                player.velocity *= Vec2::ONE - axis;
                if !player.swimming {
                    slide_around_corner(&map, &mut player, input, axis, dt);
                }
            }
        }
    }

    if player.swimming && !map.grid.blocks(player.at.into(), BODY.0, BODY.1) {
        player.swimming = false;
        player.under = 0.0;
        play.get_used_to("Swim");
        fx.sounds.play_at("splash", 0.5, 1.2);
        fx.puff(Puff::Water, player.at, 6.0, 14);
        fx.squash(entity);
    }
    let speed = player.velocity.length();
    if speed < STANDING {
        player.stride = 0.1;
        return;
    }
    let before = player.stride;
    player.stride += speed * dt / if speed > RUNNING { RUN_CYCLE } else { WALK_CYCLE };
    // A foot comes down at the start and in the middle.
    if (before * 2.0).floor() != (player.stride * 2.0).floor() {
        if player.swimming {
            fx.sounds.play_at("splash", 0.16, 1.5 + 0.3 * fx.dice.0.unit());
            fx.puff(Puff::Water, player.at, 1.0, 3);
        } else if player.dash_left <= 0.0 {
            fx.sounds.play_at(map.footstep(player.at), 0.5, 0.92 + 0.16 * fx.dice.0.unit());
            if play.bather.is_dripping() {
                fx.sounds.play_at("sink", 0.12, 1.5 + 0.4 * fx.dice.0.unit());
            }
            if speed > RUNNING {
                let heel = player.at - player.velocity.normalize() * 5.0;
                fx.puff(Puff::Dust, heel, 1.0, 2);
            }
        }
        player.stride %= 1.0;
    }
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

fn rest(mode: Res<State<Mode>>, player: Single<&Player>, mut time: ResMut<Time<Virtual>>, mut was: Local<bool>) {
    let resting = player.rest.is_some_and(|rest| rest.flies) && **mode == Mode::World;
    if *was != resting {
        *was = resting;
        time.set_relative_speed(if resting { REST } else { 1.0 });
    }
}

fn look(play: Res<Play>, mode: Res<State<Mode>>, window: Single<&Window>, player: Single<(&Player, &mut Animation, &mut Transform, &mut Sprite)>) {
    let (player, mut animation, mut transform, mut sprite) = player.into_inner();
    let speed = player.velocity.length();
    let facing = player.facing;
    let moves = speed > STANDING && *mode == Mode::World;
    let steps = |animation: &mut Animation, tags| animation.hold(facing.of(tags), (player.stride.fract() * STEPS as f32) as usize);
    match () {
        _ if player.swimming && moves => animation.play(facing.of(["swim_down", "swim_up", "swim_left", "swim_right"])),
        _ if player.swimming => animation.play("float"),
        _ if player.rest.is_some() => animation.play(player.rest.map_or("sit", |rest| rest.pose)),
        _ if player.cheer > 0.0 => animation.play("cheer"),
        _ if player.pose.is_some() => animation.hold(facing.of(["work_down", "work_up", "work_left", "work_right"]), player.pose.unwrap_or(0)),
        _ if player.busy > 0.0 && player.stoops => animation.play(facing.of(["crouch_down", "crouch_up", "crouch_left", "crouch_right"])),
        _ if player.busy > 0.0 => animation.play(facing.of(["work_down", "work_up", "work_left", "work_right"])),
        _ if player.dash_left > 0.0 => animation.play(facing.of(["dash_down", "dash_up", "dash_left", "dash_right"])),
        _ if play.cup.is_some() && moves => steps(&mut animation, ["carry_down", "carry_up", "carry_left", "carry_right"]),
        _ if play.cup.is_some() => animation.play("carry_idle"),
        _ if moves && speed > RUNNING => steps(&mut animation, ["run_down", "run_up", "run_left", "run_right"]),
        _ if moves => steps(&mut animation, ["walk_down", "walk_up", "walk_left", "walk_right"]),
        _ => animation.play(facing.of(["idle", "idle_up", "idle_left", "idle_right"])),
    }
    animation.speed = if player.rest.is_some_and(|rest| rest.flies) { 1.0 / REST } else { 1.0 };
    let wet = play.bather.wet;
    sprite.color = Color::srgba(1.0 - 0.16 * wet, 1.0 - 0.06 * wet, 1.0, if player.under > 0.0 { 0.0 } else { 1.0 });
    let left = player.hop.2.clamp(0.0, 1.0);
    let (from, height, _) = player.hop;
    let arc = height * 4.0 * left * (1.0 - left);
    let at = player.at.lerp(from, left);
    let up = player.offset.y + arc + player.rest.map_or(0.0, |rest| rest.height) * (1.0 - left);
    let stands = place(player.at);
    transform.translation = snapped(Vec3::new(at.x + player.offset.x, up - at.y, stands.z), &window);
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
    camera: Single<(&mut Transform, &mut Projection), (With<Camera2d>, Without<Player>)>,
) {
    let dt = time.delta_secs();
    let (mut transform, mut projection) = camera.into_inner();
    let Projection::Orthographic(projection) = &mut *projection else { return };
    let zoom = focus.on.map_or(1.0, |(_, zoom)| zoom);
    let old = focus.zoom;
    focus.zoom += (zoom - old) * (1.0 - (-7.0 * dt).exp());
    if (focus.zoom - zoom).abs() < 0.002 {
        focus.zoom = zoom;
    }
    projection.scale = focus.zoom;

    let target = focus.on.map(|(at, _)| at).unwrap_or(player.at + player.velocity * 0.22 - Vec2::Y * 14.0);
    let at = focus.at;
    focus.at += (target - at) * (1.0 - (-6.0 * dt).exp());
    let aspect = window.width() / window.height();
    let half = Vec2::new(VIEW.x.max(VIEW.y * aspect), VIEW.y.max(VIEW.x / aspect)) * focus.zoom / 2.0;
    let edge = half.min(map.size / 2.0);
    let at = focus.at.clamp(edge, map.size - edge);

    shake.0 = (shake.0 - dt * 2.5).max(0.0);
    let t = time.elapsed_secs() * 60.0;
    let jolt = Vec2::new((t * 1.3).sin(), (t * 1.7).cos()) * shake.0 * shake.0 * 5.0 * settings.shake as u8 as f32;
    transform.translation = snapped(Vec3::new(at.x + jolt.x, -at.y + jolt.y, 0.0), &window);
}
