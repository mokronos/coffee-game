//! The backpack. Things fly into it while you walk, and for as long as something happens it can be seen from the side:
//! everything tumbles around in there for real. What does not fit falls back to the ground.

use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*, sprite::Anchor};
use coffee_text::tr;
use coffee_sim::{
    gear::{Gear, Part},
    material::Material,
    matter::Loose,
    pack::{Bag, follows, grasp},
};

use crate::{
    Eye, Mode, Play,
    anim::Sheets,
    controls::{Control, Controls},
    fx::{Fx, Puff},
    games::scene::{Hands, at},
    interact::{Action, Offer},
    matter::Airborne,
    player::Player,
    save::Opened,
    together::{Happened, Happening, Mate, Party},
    tools::Tools,
    ui::{SHADE, SOFT, Ui, set_text},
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
    /// Thrown away or fallen out. It stays where it is until somebody reaches for it again.
    unwanted: Vec<u32>,
    /// What was picked up hangs from the mouse until a click lets it fall.
    lent: bool,
    /// The mouse is over it, and not over the valley.
    pub under_mouse: bool,
    /// How fast its owner was a moment ago.
    speed: Vec2,
}

impl Backpack {
    pub fn is_visible(&self) -> bool {
        self.open || self.linger > 0.0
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

/// On its way from the ground into the pack of whoever sits there.
#[derive(Component)]
struct Flying {
    to: u8,
    from: Vec2,
    t: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(PostStartup, build)
        .add_observer(|_: On<Opened>, mut pack: ResMut<Backpack>| {
            (pack.open, pack.linger, pack.lent) = (false, 0.0, false);
            pack.unwanted.clear();
        })
        .add_systems(Update, (carry, gather, hands_in, throw, tumble).chain().run_if(in_state(Mode::World)))
        .add_systems(Update, (watch, fly_in, show, cloth))
        .add_systems(OnExit(Mode::World), |mut pack: ResMut<Backpack>| {
            pack.bag.let_go();
            pack.lent = false;
        });
}

fn build(mut commands: Commands, ui: Ui, play: Res<Play>, camera: Single<Entity, With<Eye>>) {
    let frame = play.gear(Part::Frame);
    commands.insert_resource(Backpack { bag: Bag::new(frame, &play.pack), frame, open: false, linger: 0.0, shown: 0.0, next: 0.0, unwanted: Vec::new(), lent: false, under_mouse: false, speed: Vec2::ZERO });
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
        pack.lent = false;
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
    hands: Hands,
    offer: Res<Offer>,
    tools: Res<Tools>,
    mut player: Single<&mut Player>,
    mut pack: ResMut<Backpack>,
    mut play: ResMut<Play>,
    mut party: ResMut<Party>,
    mut fx: Fx,
) {
    pack.next -= time.delta_secs();
    let frame = play.gear(Part::Frame);
    let (reach, pace) = grasp(frame);
    pack.unwanted.retain(|id| play.loose.iter().any(|l| l.id == *id && player.at.distance(Vec2::new(l.x, l.y)) < reach + 12.0));
    let asked = controls.pressed(Control::Use) && !tools.is_busy() && matches!(offer.action, Some(Action::PickUp(_)));
    let walks_past = follows(frame) && !tools.is_busy();
    if !pack.bag.holds(&play.pack) || pack.next > 0.0 || pack.lent || pack.bag.overflows() || player.under > 0.0 || !(asked || walks_past) {
        return;
    }
    if asked && controls.just_pressed(Control::Use) {
        pack.unwanted.clear();
    }
    let wanted = |l: &Loose| !l.is_hot() && !pack.unwanted.contains(&l.id);
    let Some(thing) = play.nearest(player.at.into(), reach, wanted).copied() else { return };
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
    } else if let Some(pointer) = hands.pointer().filter(|_| pack.under_mouse) {
        pack.bag.hand_over(what, (pointer - FLOOR).into());
        play.pack = pack.bag.contents();
        pack.lent = true;
    } else {
        pack.stow(&mut play, what);
    }
    play.get_used_to("PickUp");
    let pitch = 1.0 + 0.02 * play.pack.len().min(20) as f32;
    fx.sounds.play_at("pickup", 0.8, pitch);
    lift_off(&mut fx.commands, &fx.sheets, party.seat(), what, from);
    party.tell(Happening::Picked { what, from: from.into() });
}

fn lift_off(commands: &mut Commands, sheets: &Sheets, to: u8, what: Material, from: Vec2) {
    commands.spawn((Flying { to, from, t: 0.0 }, sheets.tagged("pack_things", what.id()), Transform::from_translation(place(from))));
}

/// Others pick things up as well.
fn watch(mut commands: Commands, mut happened: MessageReader<Happened>, sheets: Res<Sheets>) {
    for Happened(seat, happening) in happened.read() {
        if let Happening::Picked { what, from } = happening {
            lift_off(&mut commands, &sheets, *seat, *what, Vec2::from(*from));
        }
    }
}

fn fly_in(mut commands: Commands, time: Res<Time>, party: Res<Party>, player: Single<&Player>, mut flying: Query<(Entity, &mut Flying, &mut Transform)>) {
    for (entity, mut thing, mut transform) in &mut flying {
        thing.t += time.delta_secs() / FLIGHT;
        if thing.t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let t = thing.t;
        let to = party.mates.get(&thing.to).and_then(Mate::at).unwrap_or(player.at);
        let at = thing.from.lerp(to + Vec2::Y, t * t * (3.0 - 2.0 * t));
        transform.translation = place(at) + Vec3::new(0.0, 16.0 * t + 60.0 * t * (1.0 - t), 1.0);
        transform.rotation = Quat::from_rotation_z(t * 4.0 * (thing.from.x - to.x).signum());
        transform.scale = Vec3::splat(1.0 - 0.45 * t * t);
    }
}

/// Lets something fly out of the pack or a pocket to a place in the valley.
fn toss(pack: &mut Backpack, play: &mut Play, airborne: &mut Airborne, map: &Map, player: &Player, what: Material, aim: Vec2, party: &mut Party, fx: &mut Fx) {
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
    party.tell(Happening::Thrown { id, from: player.at.into() });
    fx.sounds.play_at("dash", 0.35, 1.5);
}

fn throw(controls: Res<Controls>, map: Res<Map>, player: Single<&Player>, mut pack: ResMut<Backpack>, mut play: ResMut<Play>, mut airborne: ResMut<Airborne>, mut party: ResMut<Party>, mut fx: Fx) {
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
    let aim = player.at + player.facing.vector() * THROW + player.velocity * 0.2;
    toss(&mut pack, &mut play, &mut airborne, &map, &player, what, aim, &mut party, &mut fx);
    play.get_used_to("Throw");
}

/// The mouse takes hold of things in the pack and lays them somewhere else, or throws them out.
fn hands_in(hands: Hands, scroll: Res<AccumulatedMouseScroll>, map: Res<Map>, player: Single<&Player>, camera: Single<&Transform, With<Eye>>, mut pack: ResMut<Backpack>, mut play: ResMut<Play>, mut airborne: ResMut<Airborne>, mut party: ResMut<Party>, mut fx: Fx) {
    let Some(pointer) = hands.pointer().filter(|_| pack.shown > 0.5 && pack.bag.holds(&play.pack)) else {
        pack.under_mouse = false;
        return;
    };
    let inside = pointer - FLOOR;
    let (width, height) = pack.bag.room();
    let over = inside.x.abs() < width / 2.0 + 12.0 && (-height - 46.0..12.0).contains(&inside.y);
    pack.under_mouse = over || pack.bag.held().is_some();
    if hands.clicked() && !pack.lent && pack.bag.grab(inside.into()) {
        fx.sounds.play_at("lift", 0.6, 1.1);
    }
    let Some(held) = pack.bag.held() else { return };
    pack.linger = LINGER;
    pack.bag.pull(inside.into());
    let turns = scroll.delta.y.signum() * (scroll.delta.y != 0.0) as u8 as f32 + (hands.keys.just_pressed(Control::Turn) || hands.mouse.just_pressed(MouseButton::Right)) as u8 as f32;
    if turns != 0.0 {
        pack.bag.twist(turns * std::f32::consts::FRAC_PI_4);
    }
    if if pack.lent { !hands.clicked() && !hands.keys.just_pressed(Control::Use) } else { hands.mouse.pressed(MouseButton::Left) } {
        return;
    }
    pack.lent = false;
    if over {
        pack.bag.let_go();
        return;
    }
    let what = pack.bag.take_out(held);
    play.pack = pack.bag.contents();
    let seen = pointer - crate::VIEW / 2.0;
    let aim = Vec2::new(camera.translation.x, -camera.translation.y) + seen;
    toss(&mut pack, &mut play, &mut airborne, &map, &player, what, aim, &mut party, &mut fx);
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
        pack.linger = LINGER;
        let to = Vec2::new(player.at.x + fx.dice.0.range(-14.0, 14.0), player.at.y + fx.dice.0.range(2.0, 8.0));
        pack.part_with(&mut play, what, to);
        fx.sounds.play_at("dull", 0.7, 1.2);
        fx.puff(Puff::Dust, to, 2.0, 5);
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
    hands: Hands,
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
    set_text(&mut words, tr!("keys-pack", full = play.pockets.len(), goal = play.pocket_room()));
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
    let near = hands.pointer().filter(|_| pack.under_mouse).and_then(|pointer| pack.bag.at_hand((pointer - FLOOR).into()));
    for (_, packed, mut transform, mut sprite) in &mut things {
        let Some(thing) = contents.get(packed.0) else { continue };
        let layer = if held == Some(packed.0) { 5.0 } else { 2.0 };
        let to = at(FLOOR.x + thing.x, FLOOR.y + thing.y, layer + 0.001 * packed.0 as f32).with_rotation(Quat::from_rotation_z(-thing.turn));
        if *transform != to {
            *transform = to;
        }
        let color = if held.or(near) == Some(packed.0) { Color::srgb(1.2, 1.2, 1.1) } else { Color::WHITE };
        if sprite.color != color {
            sprite.color = color;
        }
    }
}
