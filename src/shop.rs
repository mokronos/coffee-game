use bevy::prelude::*;

use crate::{
    PixelFont, Scene, Wallet,
    anim::{Animation, Sheets},
    screen,
};

const SPEED: f32 = 85.0;
const BODY: Vec2 = Vec2::new(12.0, 5.0);

/// Things the player cannot walk through, in room pixels: left, top, right, bottom.
const WALLS: [[f32; 4]; 7] = [
    [0.0, 0.0, 480.0, 92.0],
    [68.0, 78.0, 268.0, 118.0],
    [380.0, 88.0, 422.0, 112.0],
    [24.0, 196.0, 134.0, 236.0],
    [338.0, 188.0, 362.0, 200.0],
    [368.0, 186.0, 392.0, 200.0],
    [0.0, 268.0, 480.0, 270.0],
];
const MACHINE: (f32, f32) = (110.0, 88.0);

#[derive(Component)]
pub struct Player {
    pub at: Vec2,
}

#[derive(Component)]
struct Prompt;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Scene::Shop), enter)
        .add_systems(Update, (walk, prompt).chain().run_if(in_state(Scene::Shop)));
}

fn standing(x: f32, y: f32) -> Transform {
    Transform::from_translation(screen(x, y).extend(1.0 + y / 100.0))
}

fn enter(mut commands: Commands, sheets: Res<Sheets>, font: Res<PixelFont>, wallet: Res<Wallet>) {
    let here = DespawnOnExit(Scene::Shop);
    commands.spawn((sheets.still("room", 0), here.clone()));
    for (sheet, tag, x, y) in [
        ("espresso_machine", "brew", MACHINE.0, MACHINE.1),
        ("roaster", "roast", 400.0, 116.0),
        ("cafe_corner", "idle", 366.0, 206.0),
        ("coffee_plant", "sway", 50.0, 222.0),
        ("coffee_plant", "sway", 79.0, 226.0),
        ("coffee_plant", "sway", 108.0, 222.0),
    ] {
        commands.spawn((sheets.looping(sheet, tag), standing(x, y), here.clone()));
    }
    let at = Vec2::new(130.0, 140.0);
    commands.spawn((Player { at }, sheets.looping("barista", "idle"), standing(at.x, at.y), here.clone()));
    let text = |size: f32| (TextFont { font: font.0.clone().into(), font_size: size.into(), ..default() }, TextColor(Color::srgb_u8(0xff, 0xfa, 0xea)));
    commands.spawn((
        Text::new(format!("Coins: {}", wallet.0)),
        text(30.0),
        Node { position_type: PositionType::Absolute, top: px(12), right: px(20), ..default() },
        here.clone(),
    ));
    commands.spawn((
        Text::new("WASD or arrow keys to walk"),
        text(26.0),
        Node { position_type: PositionType::Absolute, bottom: px(14), left: px(20), ..default() },
        Prompt,
        here,
    ));
}

fn blocked(at: Vec2) -> bool {
    let half = BODY.x / 2.0;
    at.x < half
        || at.x > crate::VIEW.x - half
        || WALLS.iter().any(|&[l, t, r, b]| at.x + half > l && at.x - half < r && at.y > t && at.y - BODY.y < b)
}

fn walk(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    player: Single<(&mut Player, &mut Transform, &mut Animation)>,
) {
    let (mut player, mut transform, mut animation) = player.into_inner();
    let axis = |neg: [KeyCode; 2], pos: [KeyCode; 2]| keys.any_pressed(pos) as i8 as f32 - keys.any_pressed(neg) as i8 as f32;
    let input = Vec2::new(
        axis([KeyCode::KeyA, KeyCode::ArrowLeft], [KeyCode::KeyD, KeyCode::ArrowRight]),
        axis([KeyCode::KeyW, KeyCode::ArrowUp], [KeyCode::KeyS, KeyCode::ArrowDown]),
    );
    let step = input.normalize_or_zero() * SPEED * time.delta_secs();
    for step in [Vec2::new(step.x, 0.0), Vec2::new(0.0, step.y)] {
        if !blocked(player.at + step) {
            player.at += step;
        }
    }
    animation.play(match (input.x, input.y) {
        (x, _) if x > 0.0 => "walk_right",
        (x, _) if x < 0.0 => "walk_left",
        (_, y) if y > 0.0 => "walk_down",
        (_, y) if y < 0.0 => "walk_up",
        _ => "idle",
    });
    *transform = standing(player.at.x.round(), player.at.y.round());
}

fn prompt(
    keys: Res<ButtonInput<KeyCode>>,
    player: Single<&Player>,
    mut prompt: Single<&mut Text, With<Prompt>>,
    mut next: ResMut<NextState<Scene>>,
) {
    let near = player.at.distance(Vec2::new(MACHINE.0, 122.0)) < 36.0;
    let message = if near { "Press E to pour a latte" } else { "WASD or arrow keys to walk" };
    if prompt.0 != message {
        prompt.0 = message.into();
    }
    if near && keys.just_pressed(KeyCode::KeyE) {
        next.set(Scene::Latte);
    }
}
