//! Pages of the story, told over views of the valley.

use bevy::{platform::collections::HashSet, prelude::*};
use coffee_text::tr;
use coffee_sim::{
    guests::VILLAGERS,
    story::{festival, intro},
};

use crate::{
    Mode, Play,
    anim::{Animation, Sheets},
    controls::{Control, Controls, YES},
    fx::Dice,
    player::{Focus, Player},
    save::Saves,
    light::Moment,
    sound::Sounds,
    talk::Typed,
    together::{Happened, Happening, Party},
    ui::{CREAM, INK, SOFT, Ui},
    world::{GLOW_LAYER, Map, SpotKind, place},
};

/// The hour of the day in every story scene.
const DUSK: f32 = 20.0;
const LANTERNS: usize = 70;
/// Pages of the festival on which something happens.
const LANTERNS_RISE: usize = 2;
const ALMA_COMES: usize = 3;

#[derive(Resource)]
pub struct Tale {
    pub festival: bool,
    page: usize,
}

#[derive(Component)]
struct Words;
#[derive(Component)]
struct Neighbour;
#[derive(Component)]
struct SkyLantern {
    at: Vec2,
    height: f32,
    speed: f32,
    phase: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Story), open)
        .add_systems(Update, (turn, happen).chain().run_if(in_state(Mode::Story)))
        .add_systems(Update, (join, rise))
        .add_systems(OnExit(Mode::Story), close);
}

/// Nobody misses the festival.
fn join(mut happened: MessageReader<Happened>, mode: Res<State<Mode>>, mut next: ResMut<NextState<Mode>>) {
    if happened.read().any(|Happened(_, what)| matches!(what, Happening::Festival)) && **mode != Mode::Story {
        next.set(Mode::Story);
    }
}

fn open(mut commands: Commands, ui: Ui, play: Res<Play>, party: Res<Party>, map: Res<Map>, sheets: Res<Sheets>, mut moment: ResMut<Moment>, mut player: Single<&mut Player>) {
    let festival = play.intro_seen;
    commands.insert_resource(Tale { festival, page: 0 });
    moment.0 = Some(DUSK);
    if festival {
        let middle = map.spot(SpotKind::Stones, 0).at();
        player.at = middle + Vec2::new([0.0, -16.0, 16.0, 32.0][party.seat() as usize], 10.0);
        for (i, villager) in VILLAGERS.iter().enumerate() {
            let angle = std::f32::consts::PI * (1.0 + i as f32 / (VILLAGERS.len() - 1) as f32);
            let at = middle + Vec2::from_angle(angle) * Vec2::new(40.0, 22.0) + Vec2::Y * 6.0;
            commands.spawn((DespawnOnExit(Mode::Story), Neighbour, sheets.looping_from(villager.id, "idle", i as f32 * 0.4), Transform::from_translation(place(at))));
        }
    }
    let bar = |top: bool| {
        let node = Node { position_type: PositionType::Absolute, width: percent(100), height: px(if top { 80 } else { 210 }), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() };
        Node { top: if top { px(0) } else { auto() }, bottom: if top { auto() } else { px(0) }, ..node }
    };
    commands.spawn((DespawnOnExit(Mode::Story), bar(true), BackgroundColor(INK)));
    commands.spawn((DespawnOnExit(Mode::Story), bar(false), BackgroundColor(INK))).with_children(|bar| {
        bar.spawn(Node { width: px(980), height: px(130), ..default() }).with_child((Words, Typed::new("", None), ui.text("", 34.0, CREAM)));
        bar.spawn((ui.text(tr!("keys-story"), 22.0, SOFT), Node { position_type: PositionType::Absolute, bottom: px(14), right: px(24), ..default() }));
    });
}

/// Where the camera looks on each page, and how close.
fn view(tale: &Tale, map: &Map) -> (Vec2, f32) {
    let at = |kind, x: f32, y: f32| map.spot(kind, 0).at() + Vec2::new(x, y);
    if tale.festival {
        let middle = at(SpotKind::Stones, 0.0, -22.0);
        return if tale.page < LANTERNS_RISE { (middle, 0.7) } else { (middle - Vec2::Y * 14.0, 0.85) };
    }
    match tale.page {
        0 => (at(SpotKind::Entrance, -40.0, 0.0), 0.8),
        1 => (at(SpotKind::Queue, 20.0, 20.0), 1.0),
        2 => (at(SpotKind::Home, 0.0, -34.0), 0.55),
        3 => (at(SpotKind::Brew, 40.0, -14.0), 0.5),
        4 => (at(SpotKind::Stones, 0.0, -20.0), 0.7),
        _ => (at(SpotKind::Cat, -6.0, -24.0), 0.45),
    }
}

fn turn(
    controls: Res<Controls>,
    mouse: Res<ButtonInput<MouseButton>>,
    map: Res<Map>,
    mut tale: ResMut<Tale>,
    mut focus: ResMut<Focus>,
    mut words: Single<&mut Typed, With<Words>>,
    mut next: ResMut<NextState<Mode>>,
    mut sounds: Sounds,
) {
    let pages = if tale.festival { festival() } else { intro() };
    if tale.is_added() {
        **words = Typed::new(pages[0], None);
        focus.jump(view(&tale, &map));
        return;
    }
    let skip = controls.just_pressed(Control::Back);
    if !(skip || controls.any_just_pressed(YES) || mouse.just_pressed(MouseButton::Left)) {
        return;
    }
    if !skip && !words.is_done() {
        words.finish();
    } else if skip || tale.page + 1 == pages.len() {
        next.set(Mode::World);
    } else {
        tale.page += 1;
        **words = Typed::new(pages[tale.page], None);
        sounds.play("page");
        let view = view(&tale, &map);
        if tale.festival { focus.on = Some(view) } else { focus.jump(view) }
    }
}

fn happen(
    mut commands: Commands,
    tale: Res<Tale>,
    map: Res<Map>,
    sheets: Res<Sheets>,
    mut dice: ResMut<Dice>,
    mut neighbours: Query<&mut Animation, With<Neighbour>>,
    mut sounds: Sounds,
    mut done: Local<HashSet<usize>>,
) {
    if tale.is_added() {
        done.clear();
    }
    if !tale.festival || !done.insert(tale.page) {
        return;
    }
    let middle = map.spot(SpotKind::Stones, 0).at();
    if tale.page == LANTERNS_RISE {
        sounds.play("wish");
        neighbours.iter_mut().for_each(|mut animation| animation.play("happy"));
        for i in 0..LANTERNS {
            let around = Vec2::from_angle(dice.0.range(0.0, 6.3)) * Vec2::new(230.0, 90.0) * dice.0.unit();
            let lantern = SkyLantern { at: middle + around, height: -(i as f32) * 5.0, speed: dice.0.range(9.0, 19.0), phase: dice.0.range(0.0, 6.0) };
            commands.spawn((lantern, sheets.looping_from("sky_lantern", "glow", dice.0.unit()), Visibility::Hidden, Transform::default()));
        }
    }
    if tale.page == ALMA_COMES {
        let at = middle + Vec2::new(22.0, 12.0);
        commands.spawn((DespawnOnExit(Mode::Story), sheets.looping("alma", "idle"), Transform::from_translation(place(at))));
    }
}

fn rise(mut commands: Commands, time: Res<Time>, mut lanterns: Query<(Entity, &mut SkyLantern, &mut Transform, &mut Visibility)>) {
    for (entity, mut lantern, mut transform, mut visibility) in &mut lanterns {
        lantern.height += lantern.speed * time.delta_secs();
        let sway = (time.elapsed_secs() * 0.6 + lantern.phase).sin() * 7.0;
        transform.translation = place(lantern.at) + Vec3::new(sway, lantern.height, GLOW_LAYER + 4.0);
        visibility.set_if_neq(if lantern.height > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
        if lantern.height > 420.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn close(mut commands: Commands, map: Res<Map>, saves: Res<Saves>, mut play: ResMut<Play>, tale: Res<Tale>, mut moment: ResMut<Moment>, mut player: Single<&mut Player>) {
    moment.0 = None;
    if tale.festival {
        play.festival_seen = true;
    } else {
        play.intro_seen = true;
        player.at = map.spot(SpotKind::Home, 0).stand() + Vec2::Y * 10.0;
    }
    commands.remove_resource::<Tale>();
    saves.store(&play);
}
