use bevy::{prelude::*, sprite::Anchor};

use crate::{
    Mode, Play, VIEW,
    anim::{Animation, Sheets},
    fx::{Fading, Fx, Puff, Shake},
    world::{Map, SpotKind, place},
};

const WALK: f32 = 82.0;
const SPRINT: f32 = 142.0;
const DASH: f32 = 350.0;
const DASH_SECONDS: f32 = 0.17;
const DASH_REST: f32 = 0.45;
const GHOST_SECONDS: f32 = 0.028;
const BODY: (f32, f32) = (5.0, 4.0);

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

#[derive(Component)]
pub struct Player {
    pub at: Vec2,
    pub velocity: Vec2,
    pub facing: Facing,
    dash: Vec2,
    dash_left: f32,
    dash_rest: f32,
    ghost: f32,
    stride: f32,
    /// Seconds left of a work animation.
    pub busy: f32,
    pub cheer: f32,
}

/// Where the camera looks when it does not follow the player.
#[derive(Resource, Default)]
pub struct Focus {
    pub closeup: Option<Vec2>,
    zoom: f32,
    at: Vec2,
}

impl Focus {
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
        .add_systems(OnExit(Mode::World), |mut player: Single<&mut Player>| player.velocity = Vec2::ZERO);
}

fn spawn(mut commands: Commands, sheets: Res<Sheets>, map: Res<Map>, mut focus: ResMut<Focus>) {
    let at = map.spot(SpotKind::Home, 0).stand() + Vec2::Y * 10.0;
    *focus = Focus { closeup: None, zoom: 1.0, at };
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
            cheer: 0.0,
        },
        sheets.looping("player", "idle"),
        Transform::from_translation(place(at)),
    ));
}

fn walk(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    map: Res<Map>,
    play: Res<Play>,
    player: Single<(Entity, &mut Player, &Sprite, &Transform)>,
    mut fx: Fx,
) {
    let (entity, mut player, sprite, transform) = player.into_inner();
    let dt = time.delta_secs();
    player.busy -= dt;
    player.cheer -= dt;
    player.dash_rest -= dt;
    let axis = |neg: [KeyCode; 2], pos: [KeyCode; 2]| keys.any_pressed(pos) as i8 as f32 - keys.any_pressed(neg) as i8 as f32;
    let input = Vec2::new(
        axis([KeyCode::KeyA, KeyCode::ArrowLeft], [KeyCode::KeyD, KeyCode::ArrowRight]),
        axis([KeyCode::KeyW, KeyCode::ArrowUp], [KeyCode::KeyS, KeyCode::ArrowDown]),
    )
    .normalize_or_zero();
    let sprinting = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let working = player.busy > 0.0;

    if input != Vec2::ZERO && !working {
        player.cheer = 0.0;
        // Keep looking sideways on diagonals unless the player turns around.
        let keeps = input.dot(player.facing.vector()) > 0.5;
        if !keeps {
            player.facing = Facing::towards(input);
        }
    }
    if keys.just_pressed(KeyCode::Space) && player.dash_rest <= 0.0 && !working && play.cup.is_none() {
        player.dash = if input == Vec2::ZERO { player.facing.vector() } else { input };
        player.dash_left = DASH_SECONDS;
        player.dash_rest = DASH_SECONDS + DASH_REST;
        player.ghost = 0.0;
        fx.puff(Puff::Dust, player.at, 2.0, 12);
        fx.squash(entity);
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
        let speed = if sprinting { SPRINT } else { WALK };
        let target = if working { Vec2::ZERO } else { input * speed };
        let grip = if target == Vec2::ZERO { 16.0 } else { 11.0 };
        let velocity = player.velocity;
        player.velocity += (target - velocity) * (1.0 - (-grip * dt).exp());
    }

    let step = player.velocity * dt;
    let parts = (step.length() / 2.0).ceil().max(1.0);
    for _ in 0..parts as usize {
        for axis in [Vec2::X, Vec2::Y] {
            let to = player.at + step * axis / parts;
            if !map.grid.blocks(to.into(), BODY.0, BODY.1) {
                player.at = to;
            } else {
                player.velocity *= Vec2::ONE - axis;
                slide_around_corner(&map, &mut player, input, axis, dt);
            }
        }
    }

    if player.velocity.length() > 105.0 && player.dash_left <= 0.0 {
        player.stride += player.velocity.length() * dt;
        if player.stride > 24.0 {
            player.stride = 0.0;
            let heel = player.at - player.velocity.normalize() * 5.0;
            fx.puff(Puff::Dust, heel, 1.0, 2);
        }
    }
}

/// Walking straight into the edge of something nudges you past it.
fn slide_around_corner(map: &Map, player: &mut Player, input: Vec2, axis: Vec2, dt: f32) {
    let along = Vec2::new(axis.y, axis.x);
    if (input * axis).length() < 0.9 {
        return;
    }
    for side in [-1.0, 1.0] {
        let around = player.at + along * side * 7.0;
        let ahead = around + input * 4.0;
        if !map.grid.blocks(around.into(), BODY.0, BODY.1) && !map.grid.blocks(ahead.into(), BODY.0, BODY.1) {
            player.at += along * side * WALK * 0.6 * dt;
            return;
        }
    }
}

fn look(play: Res<Play>, mode: Res<State<Mode>>, window: Single<&Window>, player: Single<(&Player, &mut Animation, &mut Transform)>) {
    let (player, mut animation, mut transform) = player.into_inner();
    let speed = player.velocity.length();
    let facing = player.facing;
    let tag = match () {
        _ if player.cheer > 0.0 => "cheer",
        _ if player.busy > 0.0 => facing.of(["work_down", "work_up", "work_left", "work_right"]),
        _ if player.dash_left > 0.0 => facing.of(["dash_down", "dash_up", "dash_left", "dash_right"]),
        _ if play.cup.is_some() && speed > 12.0 => facing.of(["carry_down", "carry_up", "carry_left", "carry_right"]),
        _ if play.cup.is_some() => "carry_idle",
        _ if speed > 105.0 => facing.of(["run_down", "run_up", "run_left", "run_right"]),
        _ if speed > 12.0 => facing.of(["walk_down", "walk_up", "walk_left", "walk_right"]),
        _ => facing.of(["idle", "idle_up", "idle_left", "idle_right"]),
    };
    animation.play(tag);
    animation.speed = if speed > 12.0 && *mode == Mode::World { (speed / WALK).clamp(0.7, 1.35) } else { 1.0 };
    transform.translation = snapped(place(player.at), &window);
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
    camera: Single<(&mut Transform, &mut Projection), (With<Camera2d>, Without<Player>)>,
) {
    let dt = time.delta_secs();
    let (mut transform, mut projection) = camera.into_inner();
    let Projection::Orthographic(projection) = &mut *projection else { return };
    let zoom = if focus.closeup.is_some() { CLOSEUP_ZOOM } else { 1.0 };
    let old = focus.zoom;
    focus.zoom += (zoom - old) * (1.0 - (-7.0 * dt).exp());
    if (focus.zoom - zoom).abs() < 0.002 {
        focus.zoom = zoom;
    }
    projection.scale = focus.zoom;

    let target = focus.closeup.unwrap_or(player.at + player.velocity * 0.22 - Vec2::Y * 14.0);
    let at = focus.at;
    focus.at += (target - at) * (1.0 - (-6.0 * dt).exp());
    let aspect = window.width() / window.height();
    let half = Vec2::new(VIEW.x.max(VIEW.y * aspect), VIEW.y.max(VIEW.x / aspect)) * focus.zoom / 2.0;
    let edge = half.min(map.size / 2.0);
    let at = focus.at.clamp(edge, map.size - edge);

    shake.0 = (shake.0 - dt * 2.5).max(0.0);
    let t = time.elapsed_secs() * 60.0;
    let jolt = Vec2::new((t * 1.3).sin(), (t * 1.7).cos()) * shake.0 * shake.0 * 5.0;
    transform.translation = snapped(Vec3::new(at.x + jolt.x, -at.y + jolt.y, 0.0), &window);
}
