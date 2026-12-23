//! The backpack, set down and folded open. You lay things in with your own hands.

use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::{
    gear::Part,
    pack::{Ground, MEADOW, swings_in},
};

use super::{
    open_overlay,
    scene::{Hands, Remarks, at, footer, stage},
};
use crate::{
    Mode, Play,
    controls::Control,
    fx::Fx,
    player::Player,
    ui::{CREAM, SHADE, SOFT, Ui, set_text},
};

/// Where the middle of the floor of the pack is in the picture.
const FLOOR: Vec2 = Vec2::new(240.0, 218.0);
const HAND_SPEED: f32 = 250.0;
/// Seconds between two things that are swung in while the key is held.
const SWING: f32 = 0.22;

/// What lies on the ground in front of you.
#[derive(Resource)]
pub struct Unpacked {
    pub ground: Option<Ground>,
    /// Where the hand wants to be.
    pub hand: Vec2,
    pub at: Vec2,
    swing: f32,
    inside: usize,
}

#[derive(Component)]
struct Thing(usize);
#[derive(Component)]
struct Hand;
#[derive(Component)]
struct Label;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Pack), open).add_systems(OnExit(Mode::Pack), close).add_systems(Update, (pack, show).chain().run_if(in_state(Mode::Pack)));
}

fn open(mut commands: Commands, ui: Ui, play: Res<Play>, player: Single<&Player>, camera: Single<Entity, With<Camera2d>>, mut fx: Fx) {
    let frame = play.gear(Part::Frame);
    let ground = Ground::new(frame, &play.pack, &play.around(player.at.into()));
    let kind = ["none", "copper", "iron", "star"][frame.map_or(0, |g| g.metal as usize + 1)];
    fx.sounds.play("rustle");
    open_overlay(&mut commands, *camera, Mode::Pack).with_children(|scene| {
        scene.spawn((ui.sheets.still("pack_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        for (sheet, layer) in [("pack_back", 1.0), ("pack_front", 4.0)] {
            scene.spawn((ui.sheets.tagged(sheet, kind), Anchor::TOP_LEFT, at(FLOOR.x - 130.0, FLOOR.y - 122.0, layer)));
        }
        for (i, thing) in ground.things().enumerate() {
            scene.spawn((Thing(i), ui.sheets.tagged("pack_things", thing.what.id()), at(0.0, 0.0, 2.0)));
        }
        scene.spawn((Hand, ui.sheets.still("pack_hand", 0), at(0.0, 0.0, 6.0)));
    });
    stage(&mut commands, Mode::Pack).with_children(|stage| {
        stage.spawn((Node { position_type: PositionType::Absolute, top: px(26), left: px(30), padding: UiRect::axes(px(16), px(6)), flex_direction: FlexDirection::Column, ..default() }, BackgroundColor(SHADE))).with_children(|note| {
            note.spawn((Label, ui.text("", 32.0, CREAM)));
            note.spawn(ui.text(format!("{} of {} pockets are full", play.pockets.len(), play.pocket_room()), 24.0, SOFT));
        });
        let swing = if swings_in(frame) { "Hold E: swing things in    " } else { "" };
        footer(stage, &ui, &format!("WASD or mouse: hand    Hold Space or left mouse: grab    {swing}R: shake the pack    I or Esc: take it up"));
    });
    let (_, height) = ground.room();
    commands.insert_resource(Unpacked { ground: Some(ground), hand: Vec2::new(0.0, -height - 30.0), at: player.at, swing: 0.0, inside: play.pack.len() });
}

fn pack(time: Res<Time>, hands: Hands, play: Res<Play>, mut unpacked: ResMut<Unpacked>, mut next: ResMut<NextState<Mode>>, mut remarks: Remarks, mut fx: Fx) {
    let unpacked = &mut *unpacked;
    let Some(ground) = &mut unpacked.ground else { return };
    let dt = time.delta_secs();
    unpacked.hand += hands.arrows() * HAND_SPEED * dt;
    if hands.moved() && let Some(pointer) = hands.pointer() {
        unpacked.hand = pointer - FLOOR;
    }
    unpacked.hand = unpacked.hand.clamp(Vec2::new(-MEADOW, -190.0), Vec2::new(MEADOW, -2.0));
    let held = ground.held();
    ground.advance(dt, unpacked.hand.into(), hands.held());
    if held.is_none() && ground.held().is_some() {
        fx.sounds.play_at("lift", 0.7, 1.1);
    }
    if hands.keys.just_pressed(Control::Turn) && !ground.is_shaking() {
        ground.shake();
        fx.sounds.play("rustle");
    }
    unpacked.swing -= dt;
    if hands.keys.pressed(Control::Use) && unpacked.swing < 0.0 && swings_in(play.gear(Part::Frame)) {
        unpacked.swing = SWING;
        if ground.swing_in() {
            fx.sounds.play_at("lift", 0.5, 1.3);
        } else if hands.keys.just_pressed(Control::Use) {
            remarks.say("Nothing is left on the ground.");
        }
    }
    let inside = (0..ground.things().count()).filter(|&i| ground.is_inside(i)).count();
    if inside > unpacked.inside {
        fx.sounds.play_at("place", 0.6, 1.2);
    }
    unpacked.inside = inside;
    if hands.keys.any_just_pressed([Control::Back, Control::Pack]) {
        next.set(Mode::World);
    }
}

fn close(mut unpacked: ResMut<Unpacked>, mut play: ResMut<Play>, mut fx: Fx) {
    let at = unpacked.at;
    let Some((inside, outside)) = unpacked.ground.take().map(Ground::close) else { return };
    play.take_up(inside, outside, at.into());
    fx.sounds.play("rustle");
}

fn show(
    unpacked: Res<Unpacked>,
    hands: Hands,
    mut things: Query<(&Thing, &mut Transform, &mut Sprite), Without<Hand>>,
    hand: Single<(&mut Transform, &mut Sprite), With<Hand>>,
    mut label: Single<&mut Text, With<Label>>,
) {
    let Some(ground) = &unpacked.ground else { return };
    let places: Vec<_> = ground.things().collect();
    let held = ground.held();
    let (x, y) = ground.hand();
    let near = held.or_else(|| ground.within_reach(x, y));
    for (thing, mut transform, mut sprite) in &mut things {
        let place = &places[thing.0];
        // What is held passes in front of the pack while it is above the rim.
        let layer = if held == Some(thing.0) { 3.0 } else { 2.0 };
        *transform = at(FLOOR.x + place.x, FLOOR.y + place.y, layer + thing.0 as f32 * 0.001).with_rotation(Quat::from_rotation_z(-place.turn));
        let color = if near == Some(thing.0) { Color::srgb(1.25, 1.25, 1.15) } else { Color::WHITE };
        if sprite.color != color {
            sprite.color = color;
        }
    }
    let (mut transform, mut sprite) = hand.into_inner();
    transform.translation = at((FLOOR.x + x).round(), (FLOOR.y + y).round(), 6.0).translation;
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = hands.held() as usize;
    }
    set_text(&mut label, match (unpacked.inside, places.len() - unpacked.inside) {
        (0, 0) => "The pack is empty".into(),
        (inside, 0) => format!("{inside} in the pack"),
        (inside, outside) => format!("{inside} in the pack, {outside} outside"),
    });
}
