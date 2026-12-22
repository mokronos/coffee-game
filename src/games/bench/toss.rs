//! Pulling: coffee thrown from one tin jug into the other, as far apart as you dare.

use bevy::prelude::*;

use super::Bench;
use crate::{
    Mode,
    controls::Control,
    fx::{Fx, Puff},
    games::{
        open_overlay,
        scene::{Hands, at, fit, footer, rect, stage, turned},
    },
    sound::Loops,
    ui::Ui,
};

const REACH: f32 = 165.0;
const BELOW: f32 = 192.0;
const PIECES: usize = 26;

#[derive(Component)]
struct Upper;
#[derive(Component)]
struct Lower;
#[derive(Component)]
struct Head;
#[derive(Component)]
struct Piece(usize);

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Toss), enter).add_systems(Update, throw.run_if(in_state(Mode::Toss)));
}

fn enter(mut commands: Commands, ui: Ui, camera: Single<Entity, With<Camera2d>>) {
    open_overlay(&mut commands, *camera, Mode::Toss).with_children(|scene| {
        scene.spawn((ui.sheets.still("pull_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        for i in 0..PIECES {
            scene.spawn((Piece(i), Sprite::from_color(Color::srgb_u8(0xb0, 0x74, 0x42), Vec2::splat(5.0)), at(0.0, 0.0, 2.0), Visibility::Hidden));
        }
        scene.spawn((Head, rect(Color::srgb_u8(0xf0, 0xd4, 0xa4), 0.0, 0.0, 0.0, 0.0, 2.5)));
        scene.spawn((Lower, ui.sheets.still("jug_big", 0), at(240.0, BELOW, 3.0)));
        scene.spawn((Upper, ui.sheets.still("jug_big", 0), at(240.0, 120.0, 4.0)));
    });
    stage(&mut commands, Mode::Toss).with_children(|stage| footer(stage, &ui, "Hold Space or mouse: raise and pour    A/D or mouse: move the lower jug    Let go: next throw    E: back into the cup    Esc: back"));
}

fn throw(
    time: Res<Time>,
    hands: Hands,
    #[cfg(feature = "dev")] pilot: Option<Res<super::Autopilot>>,
    mut bench: ResMut<Bench>,
    mut next: ResMut<NextState<Mode>>,
    mut upper: Single<&mut Transform, (With<Upper>, Without<Lower>, Without<Piece>, Without<Head>)>,
    mut lower: Single<&mut Transform, (With<Lower>, Without<Piece>, Without<Head>)>,
    head: Single<(&mut Transform, &mut Sprite), (With<Head>, Without<Piece>)>,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility)>,
    mut loops: ResMut<Loops>,
    mut fx: Fx,
) {
    let bench = &mut *bench;
    let (mut head, mut froth) = head.into_inner();
    let Some(pull) = &mut bench.pull else {
        next.set(Mode::Bench);
        return;
    };
    if hands.keys.any_just_pressed([Control::Use, Control::Enter]) {
        bench.cup.froth = pull.froth;
        bench.cup.lost = (bench.cup.lost + pull.lost).min(0.8);
        bench.pull = None;
        bench.on = super::Tool::Cup;
        fx.sounds.play("pour_out");
        next.set(Mode::Bench);
        return;
    }
    let dt = time.delta_secs();
    let mut jug = pull.jug + hands.arrows().x * 1.6 * dt;
    if hands.moved()
        && let Some(p) = hands.pointer()
    {
        jug = (p.x - 240.0) / REACH;
    }
    #[cfg(feature = "dev")]
    if pilot.is_some() {
        jug = pull.jug + (pull.stream - pull.jug) * 0.2;
    }
    let pulls = pull.pulls;
    let caught = pull.advance(dt, hands.held(), jug);
    let below = Vec2::new(240.0 + pull.jug * REACH, BELOW);
    let above = Vec2::new(240.0 + 22.0 + pull.stream * 40.0, BELOW - 48.0 - pull.height * 92.0);
    lower.translation = at(below.x.round(), below.y, 3.0).translation;
    let tilt = if caught.is_some() { 62.0 } else { (pull.height * 60.0).min(40.0) };
    **upper = at(above.x.round(), above.y.round(), 4.0).with_rotation(turned(-tilt));
    // The beaker shows its froth above the rim once there is a lot of it.
    fit(&mut head, &mut froth, below.x - 18.0, below.y - 19.0 - pull.froth * 11.0, 32.0, below.y - 16.0);
    let lip = above + Vec2::from_angle(-tilt.to_radians()).rotate(Vec2::new(-28.0, -20.0));
    let land = Vec2::new(240.0 + pull.stream * REACH, if caught == Some(false) { 226.0 } else { BELOW - 18.0 });
    for (piece, mut transform, mut visibility) in &mut pieces {
        let t = piece.0 as f32 / (PIECES - 1) as f32;
        visibility.set_if_neq(if caught.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        // Coffee leaves the lip sideways and then falls faster and faster.
        let y = lip.y + (land.y - lip.y) * t * t;
        let x = lip.x + (land.x - lip.x) * t + (time.elapsed_secs() * 14.0 + t * 9.0).sin() * t * 1.2;
        let long = ((land.y - lip.y) * 2.0 * t / PIECES as f32 + 3.0) / 5.0;
        *transform = at(x.round(), y.round(), 2.0).with_scale(Vec3::new(1.0 - 0.45 * t, long, 1.0));
    }
    if caught.is_some() {
        loops.want("pull_pour", 0.4 + 0.5 * pull.height);
    }
    match caught {
        Some(false) if fx.dice.0.unit() < 0.4 => {
            fx.puff(Puff::Bean, hands.over(land.x, land.y), 0.0, 2);
            fx.sounds.play_at("splash", 0.3, 1.3);
        }
        Some(true) if fx.dice.0.unit() < 0.12 * pull.height => fx.puff(Puff::Spark, hands.over(land.x, land.y - 6.0), 0.0, 1),
        _ => {}
    }
    if pull.pulls > pulls {
        fx.sounds.play("place");
    }
}

