//! Belts between the machines: rolled out by walking, then turning on their own.

use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::{
    beans::Form,
    belts::{self, Belt, Line},
    conveyor,
    material::Material,
};

use crate::{
    Mode, Play,
    anim::Sheets,
    controls::{Control, Controls},
    fx::{Fx, Puff},
    interact,
    player::Player,
    skills::image,
    sound::Loops,
    ui::{CREAM, GOLD, SHADE, Ui, set_text},
    world::{Map, SpotKind, place},
};

/// Above everything flat on the ground, below everybody's feet.
const BELT_LAYER: f32 = 0.7;
const REACH: f32 = 30.0;
/// Footsteps closer together than this are one.
const STRIDE: f32 = 4.0;
const FRAMES_PER_SECOND: f32 = 9.0;

/// The belt in the player's hands, and every step since it was picked up.
#[derive(Resource, Default)]
pub struct Rolling(pub Option<Roll>);

pub struct Roll {
    line: Line,
    steps: Vec<(f32, f32)>,
}

#[derive(Component)]
struct Hint;
#[derive(Component)]
struct HintPanel;
#[derive(Component)]
struct Laid {
    line: Line,
    frames: Vec<Handle<Image>>,
}
#[derive(Component)]
struct Lever(Line);
#[derive(Component)]
struct Cargo(Line, usize);
#[derive(Component)]
struct Unrolled;
#[derive(Component)]
struct Bundle;

pub fn plugin(app: &mut App) {
    app.init_resource::<Rolling>()
        .add_systems(PostStartup, build)
        .add_systems(Update, (unroll, handle, preview, lay_out, turn, ride).chain().after(interact::shortcuts).run_if(in_state(Mode::World)))
        .add_systems(OnEnter(Mode::World), |mut panel: Single<&mut Visibility, With<HintPanel>>| **panel = Visibility::Hidden)
        .add_systems(OnExit(Mode::World), |mut panel: Single<&mut Visibility, With<HintPanel>>| **panel = Visibility::Hidden);
}

fn build(mut commands: Commands, ui: Ui, sheets: Res<Sheets>) {
    let row = Node { position_type: PositionType::Absolute, bottom: px(104), width: percent(100), justify_content: JustifyContent::Center, ..default() };
    commands.spawn((HintPanel, row, Visibility::Hidden)).with_children(|row| {
        row.spawn((Node { padding: UiRect::axes(px(18), px(7)), ..default() }, BackgroundColor(SHADE))).with_child((Hint, ui.text("", 27.0, CREAM)));
    });
    commands.spawn((Bundle, sheets.tagged("belt_end", "roll"), Anchor::BOTTOM_CENTER, Transform::default(), Visibility::Hidden));
}

fn starts(line: Line) -> SpotKind {
    match line {
        Line::FieldToMill => SpotKind::Well,
        Line::MillToPatio => SpotKind::Wash,
        Line::PatioToRoaster => SpotKind::Bed,
    }
}

fn ends(line: Line) -> SpotKind {
    match line {
        Line::FieldToMill => SpotKind::Wash,
        Line::MillToPatio => SpotKind::Bed,
        Line::PatioToRoaster => SpotKind::Roast,
    }
}

fn is_at(map: &Map, at: Vec2, kind: SpotKind) -> bool {
    map.spots.iter().any(|s| s.kind == kind && s.stand().distance(at) < REACH)
}

/// The belt follows the player, and rolls up again where they walk back over it.
fn unroll(player: Single<&Player>, mut rolling: ResMut<Rolling>) {
    let Some(roll) = &mut rolling.bypass_change_detection().0 else { return };
    let far = |p: &(f32, f32)| Vec2::from(*p).distance(player.at);
    if roll.steps.last().is_some_and(|last| far(last) < STRIDE) {
        return;
    }
    let older = roll.steps.len().saturating_sub(4);
    match roll.steps[..older].iter().position(|p| far(p) < STRIDE * 1.7) {
        Some(back) => roll.steps.truncate(back + 1),
        None => roll.steps.push(player.at.into()),
    }
    rolling.set_changed();
}

fn handle(
    controls: Res<Controls>,
    map: Res<Map>,
    player: Single<&Player>,
    mut play: ResMut<Play>,
    mut rolling: ResMut<Rolling>,
    mut hint: Single<(&mut Text, &mut TextColor), With<Hint>>,
    mut panel: Single<&mut Visibility, With<HintPanel>>,
    mut fx: Fx,
) {
    let mut say = |text: Option<(String, Color)>| {
        panel.set_if_neq(if text.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some((text, color)) = text {
            set_text(&mut hint.0, text);
            hint.1.0 = color;
        }
    };
    let turn = controls.just_pressed(Control::Turn);
    if let Some(roll) = &rolling.0 {
        let line = roll.line;
        let pieces = belts::cost(belts::length(&belts::tidy(&roll.steps)));
        let [wood, copper] = [Material::Wood, Material::Copper].map(|m| play.materials(m));
        let enough = wood.min(copper) >= pieces;
        let arrived = is_at(&map, player.at, ends(line)) && roll.steps.len() > 4;
        let have = format!("{pieces} wood and {pieces} copper (you have {wood} and {copper})");
        say(Some(match () {
            _ if !enough => (format!("Too long: {have}    Walk back over it, or Esc"), Color::srgb_u8(0xf7, 0xa9, 0x8a)),
            _ if arrived => (format!("E  Connect the belt: {have}"), GOLD),
            _ => (format!("Walk to {}: {have}    Esc  put it away", line.towards()), CREAM),
        }));
        if controls.just_pressed(Control::Back) || turn {
            rolling.0 = None;
            fx.sounds.play("lift");
        } else if controls.just_pressed(Control::Use) {
            if arrived && enough && play.lay(line, &roll.steps) {
                rolling.0 = None;
                fx.sounds.play("place");
                fx.sounds.play("success");
                fx.puff(Puff::Spark, player.at, 10.0, 24);
                fx.text(player.at, format!("{} is running", line.name()), GOLD);
            } else {
                fx.sounds.play("ui_no");
            }
        }
        return;
    }
    let near = play.belts.iter().find(|b| Vec2::from(b.path[0]).distance(player.at) < REACH).map(|b| (b.line, b.running));
    if let Some((line, running)) = near {
        say(Some((format!("R  {} the {}    X  roll it up", if running { "Stop" } else { "Start" }, line.name().to_lowercase()), CREAM)));
        if turn {
            if let Some(belt) = play.belts.iter_mut().find(|b| b.line == line) {
                belt.running = !running;
            }
            fx.sounds.play("lever");
        } else if controls.just_pressed(Control::Remove) {
            play.roll_up(line);
            fx.sounds.play("lift");
            fx.puff(Puff::Dust, player.at, 4.0, 18);
            fx.text(player.at, "Everything is back in your bag", GOLD);
        }
        return;
    }
    let ready = play.materials(Material::Copper) > 0 && play.cup.is_none() && player.rest.is_none() && !player.swimming;
    let line = Line::ALL.into_iter().find(|&line| ready && play.may_lay(line) && is_at(&map, player.at, starts(line)));
    say(line.map(|line| (format!("R  Roll out a belt to {}", line.towards()), CREAM)));
    if let Some(line) = line.filter(|_| turn) {
        rolling.0 = Some(Roll { line, steps: vec![player.at.into()] });
        fx.sounds.play("pickup");
    }
}

fn picture(images: &mut Assets<Image>, path: &[(f32, f32)], frame: usize) -> (Handle<Image>, Transform) {
    let painting = conveyor::paint(path, frame);
    let corner = Vec2::new(-painting.origin.0, painting.origin.1);
    let handle = images.add(image(painting.width, painting.height, painting.pixels));
    (handle, Transform::from_translation(corner.extend(BELT_LAYER)))
}

fn preview(
    mut commands: Commands,
    rolling: Res<Rolling>,
    player: Single<&Player>,
    mut images: ResMut<Assets<Image>>,
    shown: Query<Entity, With<Unrolled>>,
    mut bundle: Single<(&mut Transform, &mut Visibility), With<Bundle>>,
) {
    bundle.1.set_if_neq(if rolling.0.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    bundle.0.translation = place(player.at + Vec2::Y * 5.0);
    if !rolling.is_changed() {
        return;
    }
    shown.iter().for_each(|entity| commands.entity(entity).despawn());
    let Some(roll) = rolling.0.as_ref().filter(|r| r.steps.len() > 1) else { return };
    let (handle, transform) = picture(&mut images, &belts::tidy(&roll.steps), 0);
    commands.spawn((Unrolled, Sprite { image: handle, color: Color::WHITE.with_alpha(0.8), ..default() }, Anchor::TOP_LEFT, transform));
}

/// Draws the belts whenever one is laid or rolled up, and after loading.
fn lay_out(
    mut commands: Commands,
    sheets: Res<Sheets>,
    play: Res<Play>,
    mut images: ResMut<Assets<Image>>,
    shown: Query<Entity, Or<(With<Laid>, With<Lever>)>>,
    mut last: Local<Vec<(Line, Vec<(f32, f32)>)>>,
) {
    if play.belts.iter().map(|b| (&b.line, &b.path)).eq(last.iter().map(|(line, path)| (line, path))) {
        return;
    }
    *last = play.belts.iter().map(|b| (b.line, b.path.clone())).collect();
    shown.iter().for_each(|entity| commands.entity(entity).despawn());
    for Belt { line, path, .. } in &play.belts {
        let pictures: Vec<_> = (0..conveyor::FRAMES).map(|frame| picture(&mut images, path, frame)).collect();
        let transform = pictures[0].1;
        let frames: Vec<_> = pictures.into_iter().map(|(handle, _)| handle).collect();
        commands.spawn((Sprite::from_image(frames[0].clone()), Anchor::TOP_LEFT, transform, Laid { line: *line, frames }));
        for (end, tag) in [(path[0], "on"), (path[path.len() - 1], "end")] {
            let mut entity = commands.spawn((sheets.looping("belt_end", tag), Transform::from_translation(place(Vec2::from(end) + Vec2::new(4.0, 7.0)))));
            entity.insert(Lever(*line));
        }
    }
}

fn turn(time: Res<Time>, play: Res<Play>, player: Single<&Player>, mut loops: ResMut<Loops>, mut laid: Query<(&Laid, &mut Sprite)>, mut levers: Query<(&Lever, &mut crate::anim::Animation)>) {
    for (laid, mut sprite) in &mut laid {
        let Some(belt) = play.belt(laid.line).filter(|b| b.running) else { continue };
        let frame = &laid.frames[(time.elapsed_secs() * FRAMES_PER_SECOND) as usize % laid.frames.len()];
        if sprite.image != *frame {
            sprite.image = frame.clone();
        }
        let near = belt.path.windows(2).map(|w| {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let along = ((player.at - a).dot(b - a) / (b - a).length_squared().max(0.01)).clamp(0.0, 1.0);
            player.at.distance(a.lerp(b, along))
        });
        let volume = 1.0 - near.fold(f32::MAX, f32::min) / 110.0;
        if volume > 0.0 {
            loops.want("mill_wheel", volume * 0.5);
        }
    }
    for (lever, mut animation) in &mut levers {
        let running = play.belt(lever.0).is_some_and(|b| b.running);
        if animation.tag() != "end" {
            animation.play(if running { "on" } else { "off" });
        }
    }
}

/// Crates sit on the belts where the game says they are.
fn ride(mut commands: Commands, sheets: Res<Sheets>, play: Res<Play>, mut shown: Query<(Entity, &Cargo, &mut Transform, &mut Sprite)>) {
    let mut there = Vec::new();
    for (entity, cargo, mut transform, mut sprite) in &mut shown {
        let Some((belt, load)) = play.belt(cargo.0).and_then(|b| Some((b, b.crates.get(cargo.1)?))) else {
            commands.entity(entity).despawn();
            continue;
        };
        there.push((cargo.0, cargo.1));
        transform.translation = spot(belt, load.gone);
        sprite.texture_atlas = Some(sheets.atlas("belt_crate", tag(load.beans.form)));
    }
    for belt in &play.belts {
        for (i, load) in belt.crates.iter().enumerate().filter(|(i, _)| !there.contains(&(belt.line, *i))) {
            commands.spawn((Cargo(belt.line, i), sheets.tagged("belt_crate", tag(load.beans.form)), Transform::from_translation(spot(belt, load.gone))));
        }
    }
}

fn spot(belt: &Belt, gone: f32) -> Vec3 {
    let (at, _) = belt.at(gone);
    Vec3::new(at.0.round(), 4.0 - at.1.round(), BELT_LAYER + 0.1 + at.1 * 0.00005)
}

fn tag(form: Form) -> &'static str {
    match form {
        Form::Washed => "washed",
        Form::Green => "green",
        _ => "cherry",
    }
}
