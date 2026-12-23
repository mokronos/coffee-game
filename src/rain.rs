//! Rain that can be seen: streaks in the air and splashes wherever they land.

use bevy::{prelude::*, sprite::Anchor};

use crate::{Mode, Play, VIEW, fx::Fx, world::{GLOW_LAYER, Map}};

const DROPS: usize = 130;
/// Pixels per second, with y pointing up.
const FALL: Vec2 = Vec2::new(-46.0, -390.0);
/// Splashes per second in sight.
const SPLASHES: f32 = 42.0;
const MARGIN: f32 = 24.0;

/// One streak, by its place in a tile that is a little larger than the view and repeats forever.
#[derive(Component)]
struct Drop {
    at: Vec2,
    share: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(PostStartup, spawn).add_systems(Update, (fall, splash.run_if(in_state(Mode::World))));
}

fn spawn(mut commands: Commands, mut fx: Fx) {
    for i in 0..DROPS {
        let share = i as f32 / DROPS as f32;
        let at = Vec2::new(fx.dice.0.range(0.0, 1000.0), fx.dice.0.range(0.0, 1000.0));
        let sprite = Sprite::from_color(Color::srgba(0.8, 0.9, 1.0, 0.42), Vec2::new(1.0, 7.0 + 5.0 * (share * 7.0).fract()));
        let lean = Quat::from_rotation_z((FALL.x / FALL.y).atan() * -1.0);
        commands.spawn((Drop { at, share }, sprite, Anchor::BOTTOM_CENTER, Transform::from_xyz(0.0, 0.0, GLOW_LAYER - 30.0).with_rotation(lean), Visibility::Hidden));
    }
}

fn fall(time: Res<Time>, map: Res<Map>, mode: Res<State<Mode>>, play: Res<Play>, camera: Single<&Transform, (With<Camera2d>, Without<Drop>)>, mut drops: Query<(&mut Drop, &mut Transform, &mut Visibility, &mut Sprite)>) {
    let rain = if matches!(**mode, Mode::Title | Mode::Story | Mode::Loading) { 0.0 } else { play.rain() };
    let tile = VIEW + 2.0 * MARGIN;
    let corner = camera.translation.truncate() - tile / 2.0;
    for (mut drop, mut transform, mut visibility, mut sprite) in &mut drops {
        let seen = drop.share < rain;
        visibility.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
        if !seen {
            continue;
        }
        let speed = 0.85 + 0.3 * drop.share;
        drop.at += FALL * speed * time.delta_secs();
        let at = corner + (drop.at - corner).rem_euclid(tile);
        transform.translation = at.extend(transform.translation.z);
        sprite.color.set_alpha(if map.is_dry(Vec2::new(at.x, -at.y)) { 0.0 } else { 0.42 });
    }
}

fn splash(time: Res<Time>, map: Res<Map>, play: Res<Play>, camera: Single<&Transform, With<Camera2d>>, mut owed: Local<f32>, mut fx: Fx) {
    *owed += play.rain() * SPLASHES * time.delta_secs();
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
