//! The backpack. Things fly into it while you walk, and for as long as something happens it can be seen from the side:
//! everything tumbles around in there for real. What does not fit falls back to the ground.

use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::{
    gear::{Gear, Part},
    material::Material,
    matter::Loose,
    pack::{Bag, follows, grasp},
};

use crate::{
    Mode, Play,
    controls::{Control, Controls},
    fx::{Fx, Puff},
    games::scene::{Hands, at},
    interact::{Action, Offer},
    matter::Airborne,
    player::Player,
    tools::Tools,
    ui::{GOLD, SHADE, SOFT, Ui, set_text},
    world::{GLOW_LAYER, Map, place},
};

/// How long something flies from the ground into the pack.
const FLIGHT: f32 = 0.24;
/// Where the middle of the floor of the pack is on the screen.
const FLOOR: Vec2 = Vec2::new(288.0, 261.0);
/// Seconds for which it stays after something went in or out.
const LINGER: f32 = 2.6;
/// How far things are thrown.
const THROW: f32 = 40.0;
const FARTHEST: f32 = 84.0;
/// Whatever is thrown this close to a campfire was meant for it.
const AIM: f32 = 24.0;

#[derive(Resource)]
pub struct Backpack {
    bag: Bag,
    frame: Option<Gear>,
    /// It was opened to look into it.
    pub open: bool,
    linger: f32,
    /// From 0 for out of sight to 1.
    shown: f32,
    next: f32,
    /// How full it was when this did not fit.
    full: Option<(Material, usize)>,
    /// Thrown away on purpose, so it stays where it is until its owner comes back for it.
    unwanted: Vec<u32>,
    /// The mouse is over it, and not over the valley.
    pub under_mouse: bool,
    /// How fast its owner was a moment ago.
    speed: Vec2,
}

impl Backpack {
    pub fn is_visible(&self) -> bool {
        self.open || self.linger > 0.0
    }

    /// Whether there may still be room for this.
    pub fn takes(&self, play: &Play, what: Material) -> bool {
        play.has_pocket(what) || self.full.is_none_or(|(big, count)| big != what || play.pack.len() < count)
    }

    /// Puts something in from above.
    pub fn stow(&mut self, play: &mut Play, what: Material) {
        self.bag.drop_in(what);
        play.pack = self.bag.contents();
        self.linger = LINGER;
    }

    /// Lets something fall to the ground, and leaves it there.
    fn part_with(&mut self, play: &mut Play, what: Material, at: Vec2) -> u32 {
        let id = play.drop_at(what, at.into());
        self.unwanted.push(id);
        id
    }
}

#[derive(Component)]
struct Panel;
/// The cloth behind and in front of the things.
#[derive(Component)]
struct Cloth;
#[derive(Component)]
struct Packed(usize);
#[derive(Component)]
struct Note;
#[derive(Component)]
struct NoteText;

/// On its way from the ground into the pack.
#[derive(Component)]
struct Flying {
    from: Vec2,
    t: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(PostStartup, build)
        .add_systems(Update, (carry, gather, hands_in, throw, tumble).chain().run_if(in_state(Mode::World)))
        .add_systems(Update, (fly_in, show, cloth))
        .add_systems(OnExit(Mode::World), |mut pack: ResMut<Backpack>| pack.bag.let_go());
}

fn build(mut commands: Commands, ui: Ui, play: Res<Play>, camera: Single<Entity, With<Camera2d>>) {
    let frame = play.gear(Part::Frame);
    commands.insert_resource(Backpack { bag: Bag::new(frame, &play.pack), frame, open: false, linger: 0.0, shown: 0.0, next: 0.0, full: None, unwanted: Vec::new(), under_mouse: false, speed: Vec2::ZERO });
    commands.spawn((Panel, ChildOf(*camera), Transform::from_xyz(0.0, 0.0, GLOW_LAYER + 40.0), Visibility::Hidden));
    let line = Node { position_type: PositionType::Absolute, bottom: px(300), left: percent(50), width: px(800), margin: px(-256).left(), justify_content: JustifyContent::Center, display: Display::None, ..default() };
    commands.spawn((Note, line)).with_children(|line| {
        line.spawn((Node { padding: UiRect::axes(px(12), px(4)), ..default() }, BackgroundColor(SHADE))).with_child((NoteText, ui.text("", 22.0, SOFT)));
    });
}

/// Keeps up with whatever else happened to the pack: a new frame, or things that were taken out to build something.
fn carry(controls: Res<Controls>, mut pack: ResMut<Backpack>, play: Res<Play>, mut fx: Fx) {
    let frame = play.gear(Part::Frame);
    if pack.frame != frame || !pack.bag.holds(&play.pack) {
        pack.bag = Bag::new(frame, &play.pack);
        pack.frame = frame;
        pack.full = None;
    }
    if controls.just_pressed(Control::Pack) {
        pack.open = !pack.is_visible();
        pack.linger = 0.0;
        fx.sounds.play("rustle");
    }
}

fn gather(
    time: Res<Time>,
    controls: Res<Controls>,
    offer: Res<Offer>,
    tools: Res<Tools>,
    mut player: Single<&mut Player>,
    mut pack: ResMut<Backpack>,
    mut play: ResMut<Play>,
    mut fx: Fx,
) {
    pack.next -= time.delta_secs();
    let frame = play.gear(Part::Frame);
    let (reach, pace) = grasp(frame);
    pack.unwanted.retain(|id| play.loose.iter().any(|l| l.id == *id && player.at.distance(Vec2::new(l.x, l.y)) < reach + 12.0));
    let asked = controls.pressed(Control::Use) && !tools.is_busy() && matches!(offer.action, Some(Action::PickUp(_)));
    let walks_past = follows(frame) && !tools.is_busy();
    if !pack.bag.holds(&play.pack) || pack.next > 0.0 || pack.bag.overflows() || player.under > 0.0 || !(asked || walks_past) {
        return;
    }
    let wanted = |l: &Loose| !l.is_hot() && pack.takes(&play, l.what) && (asked || !pack.unwanted.contains(&l.id));
    let Some(thing) = play.nearest(player.at.into(), reach, wanted).copied() else {
        if asked && controls.just_pressed(Control::Use) {
            fx.sounds.play("dull");
            fx.text(player.at, "No room for that", GOLD);
            pack.linger = LINGER;
        }
        return;
    };
    let (what, from) = (thing.what, Vec2::new(thing.x, thing.y));
    let pocket = play.has_pocket(what);
    if play.lift(thing.id).is_none() {
        return;
    }
    if asked && player.velocity.length() < 20.0 {
        player.busy = 0.16;
        player.stoops = true;
    }
    pack.next = pace;
    if pocket {
        play.pockets.push(what);
    } else {
        pack.stow(&mut play, what);
    }
    play.get_used_to("PickUp");
    let pitch = 1.0 + 0.02 * play.pack.len().min(20) as f32;
    fx.sounds.play_at("pickup", 0.8, pitch);
    let sprite = fx.sheets.tagged("pack_things", what.id());
    fx.commands.spawn((Flying { from, t: 0.0 }, sprite, Transform::from_translation(place(from))));
}

fn fly_in(mut commands: Commands, time: Res<Time>, player: Single<&Player>, mut flying: Query<(Entity, &mut Flying, &mut Transform)>) {
    for (entity, mut thing, mut transform) in &mut flying {
        thing.t += time.delta_secs() / FLIGHT;
        if thing.t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let t = thing.t;
        let at = thing.from.lerp(player.at + Vec2::Y, t * t * (3.0 - 2.0 * t));
        transform.translation = place(at) + Vec3::new(0.0, 16.0 * t + 60.0 * t * (1.0 - t), 1.0);
        transform.rotation = Quat::from_rotation_z(t * 4.0 * (thing.from.x - player.at.x).signum());
        transform.scale = Vec3::splat(1.0 - 0.45 * t * t);
    }
}

/// Lets something fly out of the pack or a pocket to a place in the valley.
fn toss(pack: &mut Backpack, play: &mut Play, airborne: &mut Airborne, map: &Map, player: &Player, what: Material, aim: Vec2, fx: &mut Fx) {
    let way = (aim - player.at).clamp_length_max(FARTHEST);
    let free = |share: &f32| {
        let at = player.at + way * *share;
        !map.grid.blocks_swimmer(at.into(), 2.0, 2.0)
    };
    let mut to = player.at + way * [1.0, 0.8, 0.6, 0.4, 0.2].into_iter().find(free).unwrap_or(0.0);
    let fire = play.fires.iter().map(|f| Vec2::new(f.x, f.y)).find(|f| f.distance(to) < AIM);
    if let Some(fire) = fire {
        // Clay belongs next to the flames, wood into them.
        to = if what.burns().is_some() { fire } else { fire + (player.at - fire).normalize_or(Vec2::Y) * 17.0 };
    }
    let id = pack.part_with(play, what, to);
    airborne.throw(id, player.at);
    fx.sounds.play_at("dash", 0.35, 1.5);
}

fn throw(controls: Res<Controls>, map: Res<Map>, player: Single<&Player>, mut pack: ResMut<Backpack>, mut play: ResMut<Play>, mut airborne: ResMut<Airborne>, mut fx: Fx) {
    if !controls.just_pressed(Control::Remove) || player.rest.is_some() || !pack.bag.holds(&play.pack) {
        return;
    }
    let what = match pack.bag.top() {
        Some(i) => {
            let what = pack.bag.take_out(i);
            play.pack = pack.bag.contents();
            what
        }
        None => match play.pockets.pop() {
            Some(what) => what,
            None => return,
        },
    };
    pack.linger = LINGER;
    pack.full = None;
    let aim = player.at + player.facing.vector() * THROW + player.velocity * 0.2;
    toss(&mut pack, &mut play, &mut airborne, &map, &player, what, aim, &mut fx);
    play.get_used_to("Throw");
}

/// The mouse takes hold of things in the pack and lays them somewhere else, or throws them out.
fn hands_in(hands: Hands, map: Res<Map>, player: Single<&Player>, camera: Single<&Transform, With<Camera2d>>, mut pack: ResMut<Backpack>, mut play: ResMut<Play>, mut airborne: ResMut<Airborne>, mut fx: Fx) {
    let Some(pointer) = hands.pointer().filter(|_| pack.shown > 0.5 && pack.bag.holds(&play.pack)) else {
        pack.under_mouse = false;
        return;
    };
    let inside = pointer - FLOOR;
    let (width, height) = pack.bag.room();
    let over = inside.x.abs() < width / 2.0 + 12.0 && (-height - 46.0..12.0).contains(&inside.y);
    pack.under_mouse = over || pack.bag.held().is_some();
    if hands.clicked() && pack.bag.grab(inside.into()) {
        fx.sounds.play_at("lift", 0.6, 1.1);
    }
    let Some(held) = pack.bag.held() else { return };
    pack.linger = LINGER;
    pack.bag.pull(inside.into());
    if hands.mouse.pressed(MouseButton::Left) {
        return;
    }
    if over {
        pack.bag.let_go();
        return;
    }
    let what = pack.bag.take_out(held);
    play.pack = pack.bag.contents();
    pack.full = None;
    let seen = pointer - crate::VIEW / 2.0;
    let aim = Vec2::new(camera.translation.x, -camera.translation.y) + seen;
    toss(&mut pack, &mut play, &mut airborne, &map, &player, what, aim, &mut fx);
}

/// The things in there feel every step.
fn tumble(time: Res<Time>, player: Single<&Player>, mut pack: ResMut<Backpack>, mut play: ResMut<Play>, mut fx: Fx) {
    let pack = &mut *pack;
    let dt = time.delta_secs();
    pack.linger -= dt;
    let change = player.velocity - pack.speed;
    pack.speed = player.velocity;
    // Somebody else took something out in this very frame. The next one starts with a new bag.
    if !pack.bag.holds(&play.pack) {
        return;
    }
    if pack.bag.is_still() && (!pack.is_visible() || change.length() < 4.0) {
        return;
    }
    if pack.is_visible() {
        pack.bag.jostle(-change.x * 0.22, (change.y * 0.1).clamp(-12.0, 12.0));
    }
    for what in pack.bag.advance(dt) {
        pack.full = Some((what, pack.bag.contents().len()));
        pack.linger = LINGER;
        let to = Vec2::new(player.at.x + fx.dice.0.range(-14.0, 14.0), player.at.y + fx.dice.0.range(2.0, 8.0));
        pack.part_with(&mut play, what, to);
        fx.sounds.play_at("dull", 0.7, 1.2);
        fx.puff(Puff::Dust, to, 2.0, 5);
        fx.text(player.at, "The pack is full", GOLD);
    }
    play.pack = pack.bag.contents();
}

fn cloth(mut commands: Commands, ui: Ui, pack: Res<Backpack>, panel: Single<Entity, With<Panel>>, old: Query<Entity, With<Cloth>>, mut last: Local<Option<Option<Gear>>>) {
    if last.replace(pack.frame) == Some(pack.frame) {
        return;
    }
    old.iter().for_each(|entity| commands.entity(entity).despawn());
    let kind = ["none", "copper", "iron", "star"][pack.frame.map_or(0, |g| g.metal as usize + 1)];
    commands.entity(*panel).with_children(|panel| {
        for (sheet, layer) in [("pack_back", 1.0), ("pack_front", 4.0)] {
            panel.spawn((Cloth, ui.sheets.tagged(sheet, kind), Anchor::TOP_LEFT, at(FLOOR.x - 130.0, FLOOR.y - 122.0, layer)));
        }
    });
}

fn show(
    mut commands: Commands,
    time: Res<Time>,
    mode: Res<State<Mode>>,
    ui: Ui,
    play: Res<Play>,
    mut pack: ResMut<Backpack>,
    panel: Single<(Entity, &mut Transform, &mut Visibility), With<Panel>>,
    mut things: Query<(Entity, &Packed, &mut Transform, &mut Sprite), Without<Panel>>,
    mut note: Single<&mut Node, With<Note>>,
    mut words: Single<&mut Text, With<NoteText>>,
    mut shown: Local<Vec<Material>>,
) {
    let (panel, mut transform, mut visibility) = panel.into_inner();
    let wanted = (pack.is_visible() && **mode == Mode::World) as u8 as f32;
    pack.shown += (wanted - pack.shown) * (1.0 - (-14.0 * time.delta_secs()).exp());
    if (pack.shown - wanted).abs() < 0.004 {
        pack.shown = wanted;
    }
    visibility.set_if_neq(if pack.shown > 0.0 && **mode == Mode::World { Visibility::Inherited } else { Visibility::Hidden });
    let display = if pack.open && wanted > 0.0 { Display::Flex } else { Display::None };
    if note.display != display {
        note.display = display;
    }
    if pack.shown == 0.0 {
        return;
    }
    transform.translation.y = ((pack.shown - 1.0) * 130.0).round();
    set_text(&mut words, format!("{} of {} pockets full    X: throw out what is on top    Mouse: pull out    I: close", play.pockets.len(), play.pocket_room()));
    let contents = pack.bag.contents();
    let now: Vec<Material> = contents.iter().map(|p| p.what).collect();
    if *shown != now {
        things.iter().for_each(|(entity, ..)| commands.entity(entity).despawn());
        commands.entity(panel).with_children(|panel| {
            for (i, thing) in contents.iter().enumerate() {
                panel.spawn((Packed(i), ui.sheets.tagged("pack_things", thing.what.id()), at(FLOOR.x + thing.x, FLOOR.y + thing.y, 2.0 + 0.001 * i as f32).with_rotation(Quat::from_rotation_z(-thing.turn))));
            }
        });
        *shown = now;
        return;
    }
    let held = pack.bag.held();
    for (_, packed, mut transform, mut sprite) in &mut things {
        let Some(thing) = contents.get(packed.0) else { continue };
        let layer = if held == Some(packed.0) { 5.0 } else { 2.0 };
        let to = at(FLOOR.x + thing.x, FLOOR.y + thing.y, layer + 0.001 * packed.0 as f32).with_rotation(Quat::from_rotation_z(-thing.turn));
        if *transform != to {
            *transform = to;
        }
        let color = if held == Some(packed.0) { Color::srgb(1.2, 1.2, 1.1) } else { Color::WHITE };
        if sprite.color != color {
            sprite.color = color;
        }
    }
}
