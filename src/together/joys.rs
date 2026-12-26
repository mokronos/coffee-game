//! What is only fun with somebody else: hugs, high fives and clinking cups. Whoever starts tells the others, and both join in on their own computer.

use std::collections::HashMap;

use bevy::prelude::*;
use coffee_sim::boons::Boon;
use coffee_text::tr;
use serde::{Deserialize, Serialize};

use super::{Happened, Happening, Mate, Party};
use crate::{
    Mode, Play,
    controls::{Control, Controls},
    fx::{Fx, Puff, Scenery},
    player::{Player, Rest},
    world::{Map, nearness},
};

/// How far friends reach.
pub const REACH: f32 = 40.0;
/// A raised hand waits this long for another one.
const RAISED: f32 = 2.5;
const EARSHOT: f32 = 260.0;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Joy {
    Hug,
    Five,
    Clink,
}

impl Joy {
    fn poses(self) -> [&'static str; 2] {
        match self {
            Self::Hug => ["hug_right", "hug_left"],
            Self::Five => ["five_right", "five_left"],
            Self::Clink => ["clink_right", "clink_left"],
        }
    }

    fn seconds(self) -> f32 {
        match self {
            Self::Hug => 1.8,
            Self::Five => 0.75,
            Self::Clink => 0.9,
        }
    }

    /// How far each of them stands from the middle.
    fn apart(self) -> f32 {
        match self {
            Self::Hug => 5.5,
            Self::Five => 9.0,
            Self::Clink => 10.0,
        }
    }

    fn boon(self) -> Boon {
        match self {
            Self::Hug => Boon::Hug,
            Self::Five => Boon::Five,
            Self::Clink => Boon::Cheers,
        }
    }
}

#[derive(Resource, Default)]
pub struct Joys {
    wanted: Option<(u8, Joy)>,
    /// What the player is doing with a friend, and for how many more seconds.
    now: Option<(Joy, f32)>,
    /// Who has a hand up, and since when.
    hands: HashMap<u8, f32>,
}

impl Joys {
    pub fn is_on(&self) -> bool {
        self.now.is_some()
    }

    pub fn want(&mut self, seat: u8, joy: Joy) {
        self.wanted = Some((seat, joy));
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Joys>().add_systems(Update, (ask, raise, start, join, end).chain());
}

/// The nearest friend who stands within reach.
pub fn friend(party: &Party, at: Vec2, fits: impl Fn(&Mate) -> bool) -> Option<(u8, &Mate, Vec2)> {
    let near = party.mates.iter().filter(|(_, mate)| mate.is_free() && fits(mate)).filter_map(|(seat, mate)| Some((*seat, mate, mate.at()?)));
    near.filter(|(.., place)| place.distance(at) < REACH).min_by(|a, b| a.2.distance(at).total_cmp(&b.2.distance(at)))
}

fn can_join(mode: &Mode, player: &Player) -> bool {
    *mode == Mode::World && player.rest.is_none() && player.labour.is_none() && !player.in_water && player.led.is_none()
}

fn ask(controls: Res<Controls>, mode: Res<State<Mode>>, party: Res<Party>, player: Single<&Player>, mut joys: ResMut<Joys>) {
    if **mode == Mode::World
        && controls.just_pressed(Control::Hug)
        && let Some((seat, ..)) = friend(&party, player.at, |_| true)
    {
        joys.want(seat, Joy::Hug);
    }
}

/// Two raised hands next to each other meet.
fn raise(time: Res<Time<Real>>, controls: Res<Controls>, mode: Res<State<Mode>>, mut party: ResMut<Party>, player: Single<&Player>, mut happened: MessageReader<Happened>, mut joys: ResMut<Joys>) {
    let now = time.elapsed_secs();
    let raised = happened.read().filter(|Happened(_, what)| matches!(what, Happening::Raised)).map(|Happened(seat, _)| (*seat, now));
    joys.hands.extend(raised);
    joys.hands.retain(|_, since| now - *since < RAISED);
    if **mode != Mode::World || !controls.just_pressed(Control::HIGH_FIVE) || !party.has_company() {
        return;
    }
    let met = friend(&party, player.at, |_| true).map(|(seat, ..)| seat).filter(|seat| joys.hands.contains_key(seat));
    match met {
        Some(seat) => joys.want(seat, Joy::Five),
        None => party.tell(Happening::Raised),
    }
}

fn start(mode: Res<State<Mode>>, map: Res<Map>, mut party: ResMut<Party>, mut play: ResMut<Play>, mut player: Single<&mut Player>, mut joys: ResMut<Joys>, mut fx: Scenery) {
    let Some((seat, joy)) = joys.wanted.take() else { return };
    let Some(friend) = party.mates.get(&seat).and_then(Mate::at).filter(|_| can_join(&mode, &player)) else { return };
    let middle = (player.at + friend) / 2.0;
    let left = player.at.x <= friend.x;
    pose(&mut player, &map, joy, middle, left);
    rejoice(&mut fx, &mut play, &mut joys, joy, player.at);
    show(&mut fx, joy, middle, 1.0);
    party.tell(Happening::Joy { with: seat, joy, at: middle.into(), left: !left });
}

fn join(mode: Res<State<Mode>>, map: Res<Map>, party: Res<Party>, mut play: ResMut<Play>, mut player: Single<&mut Player>, mut happened: MessageReader<Happened>, mut joys: ResMut<Joys>, mut fx: Scenery) {
    for Happened(seat, happening) in happened.read() {
        let Happening::Joy { with, joy, at, left } = *happening else { continue };
        let at = Vec2::from(at);
        if !mode.hides_valley() {
            show(&mut fx, joy, at, nearness(at, player.at, EARSHOT));
        }
        if with != party.seat() {
            continue;
        }
        joys.hands.remove(seat);
        if can_join(&mode, &player) && player.at.distance(at) < 2.0 * REACH {
            pose(&mut player, &map, joy, at, left);
            rejoice(&mut fx, &mut play, &mut joys, joy, player.at);
        }
        if joy == Joy::Hug
            && let Some(mate) = party.mates.get(seat)
        {
            fx.news.note("heart", tr!("friend-hugs", name = mate.name.as_str()));
        }
    }
}

fn pose(player: &mut Player, map: &Map, joy: Joy, middle: Vec2, left: bool) {
    let aside = if left { -joy.apart() } else { joy.apart() };
    player.shuffle(map, middle + Vec2::X * aside, 2.0 * REACH);
    player.velocity = Vec2::ZERO;
    player.back = player.at;
    player.rest = Some(Rest { pose: joy.poses()[usize::from(!left)], height: 0.0, flies: false });
}

fn rejoice(fx: &mut Scenery, play: &mut Play, joys: &mut Joys, joy: Joy, at: Vec2) {
    joys.now = Some((joy, joy.seconds()));
    let boon = joy.boon();
    if !play.boons().iter().any(|(known, _)| *known == boon) {
        fx.text(at, boon.about(), crate::ui::GOLD);
    }
    play.enjoy(boon);
}

/// For everybody who sees it.
fn show(fx: &mut Scenery, joy: Joy, at: Vec2, near: f32) {
    match joy {
        Joy::Hug => {
            fx.sounds.play_at("star2", 0.6 * near, 0.8);
            fx.icon(at + Vec2::new(-7.0, 2.0), "heart");
            fx.icon(at + Vec2::new(8.0, -5.0), "heart");
        }
        Joy::Five => {
            fx.sounds.play_at("bounce", near, 1.7);
            fx.sounds.play_at("star3", 0.5 * near, 1.4);
            fx.puff(Puff::Steam, at, 30.0, 8);
            fx.icon(at, "hand");
        }
        Joy::Clink => {
            fx.sounds.play_at("cup_down", near, 1.6);
            fx.sounds.play_at("star1", 0.5 * near, 1.5);
            fx.puff(Puff::Steam, at, 24.0, 6);
        }
    }
}

fn end(time: Res<Time<Real>>, mut joys: ResMut<Joys>, mut player: Single<&mut Player>, mut fx: Fx) {
    let Some((joy, left)) = &mut joys.now else { return };
    *left -= time.delta_secs();
    let is_posing = player.rest.is_some_and(|rest| joy.poses().contains(&rest.pose));
    if is_posing && *left > 0.0 {
        return;
    }
    if is_posing {
        player.rest = None;
        if *joy == Joy::Clink {
            fx.sounds.play("sip");
        }
    }
    joys.now = None;
}
