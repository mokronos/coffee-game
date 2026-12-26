//! The cottage: its door opens for whoever comes close, and behind it is a room of its own, south of the valley on the same map.

use bevy::prelude::*;

use crate::{
    Mode, Play,
    anim::Animation,
    controls::{Control, Controls},
    player::{Facing, Focus, Player, STEP_IN},
    save::Opened,
    sound::Sounds,
    together::{Mate, Party},
    ui::INK,
    world::{Map, SpotKind, nearness},
};

/// How close to the door somebody has to be for it to open, and how close to walk in.
const OPENS: f32 = 34.0;
const ENTERS: Vec2 = Vec2::new(10.0, 9.0);
/// Seconds until it is dark, and until it is light again.
const FADE: f32 = 0.2;
const DOOR_FRAMES: f32 = 4.0;

/// The front door, and how far it is open.
#[derive(Component, Default)]
pub struct Door(f32);
#[derive(Component)]
pub struct Window;
#[derive(Component)]
struct Curtain;

/// On the way through the door.
#[derive(Resource)]
struct Passage {
    age: f32,
    to: Vec2,
    way: Facing,
}

pub fn plugin(app: &mut App) {
    app.add_systems(PostStartup, spawn)
        .add_observer(|_: On<Opened>, mut commands: Commands| commands.remove_resource::<Passage>())
        .add_systems(Update, (swing, glance, (enter, pass).chain().run_if(in_state(Mode::World))));
}

fn spawn(mut commands: Commands) {
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    commands.spawn((Curtain, whole, BackgroundColor(INK.with_alpha(0.0)), GlobalZIndex(8), Visibility::Hidden));
}

fn swing(time: Res<Time>, map: Res<Map>, mode: Res<State<Mode>>, player: Single<&Player>, party: Res<Party>, door: Single<(&mut Door, &mut Sprite)>, mut sounds: Sounds) {
    let (mut door, mut sprite) = door.into_inner();
    let step = map.spot(SpotKind::Home, 0).stand();
    let near = party.mates.values().filter_map(Mate::at).chain([player.at]).any(|at| at.distance(step) < OPENS);
    let heard = nearness(step, player.at, 200.0).sqrt();
    let before = door.0;
    door.0 = (door.0 + time.delta_secs() * if near { 5.0 } else { -3.5 }).clamp(0.0, 1.0);
    if (before == 0.0 && door.0 > 0.0 || before == 1.0 && door.0 < 1.0) && **mode == Mode::World {
        sounds.play_at("door", 0.7 * heard, if near { 1.1 } else { 0.95 });
    }
    let frame = (door.0 * DOOR_FRAMES).round() as usize;
    if let Some(atlas) = &mut sprite.texture_atlas
        && atlas.index != frame
    {
        atlas.index = frame;
    }
}

/// The view from the window follows the hour.
fn glance(play: Res<Play>, mut windows: Query<&mut Animation, With<Window>>) {
    let sky = match play.hour {
        h if h < 5.4 => "night",
        h if h < 7.5 => "dawn",
        h if h < 17.8 => "day",
        h if h < 20.4 => "dusk",
        _ => "night",
    };
    windows.iter_mut().for_each(|mut window| window.play(sky));
}

fn enter(mut commands: Commands, controls: Res<Controls>, map: Res<Map>, passage: Option<Res<Passage>>, mut player: Single<&mut Player>) {
    if passage.is_some() || player.rest.is_some() || player.swimming {
        return;
    }
    let doorstep = map.spot(SpotKind::Home, 0).stand();
    let inside = map.spot(SpotKind::Way, 0);
    let gap = (player.at - doorstep).abs();
    let (to, way) = if controls.pressed(Control::Up) && gap.cmplt(ENTERS).all() {
        (inside.stand(), Facing::Up)
    } else if map.is_inside(player.at) && player.at.y > inside.at().y - 4.0 {
        (doorstep + Vec2::Y * 3.0, Facing::Down)
    } else {
        return;
    };
    player.facing = way;
    player.led = Some(way.vector() * STEP_IN);
    commands.insert_resource(Passage { age: 0.0, to, way });
}

fn pass(mut commands: Commands, time: Res<Time>, map: Res<Map>, passage: Option<ResMut<Passage>>, mut player: Single<&mut Player>, mut focus: ResMut<Focus>, curtain: Single<(&mut BackgroundColor, &mut Visibility), With<Curtain>>) {
    let (mut color, mut visibility) = curtain.into_inner();
    let Some(mut passage) = passage else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let before = passage.age;
    passage.age += time.delta_secs() / FADE;
    if before < 1.0 && passage.age >= 1.0 {
        player.at = passage.to - passage.way.vector() * 4.0;
        focus.cut(map.view(&player));
    }
    visibility.set_if_neq(Visibility::Inherited);
    color.0.set_alpha(if passage.age < 1.0 { passage.age } else { 2.0 - passage.age }.clamp(0.0, 1.0));
    if passage.age >= 2.0 {
        player.led = None;
        commands.remove_resource::<Passage>();
    }
}
