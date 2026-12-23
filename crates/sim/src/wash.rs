//! Washing at the river mill. Water runs through a sluice onto a bucket wheel, the wheel turns the pulper,
//! and beans and skins land in a channel where the beans sink and the skins float.
//! Places are pixels of the 480 by 270 picture; the room reaches a little beyond it.

use std::f32::consts::TAU;

use crate::{
    rng::Rng,
    water::{Area, Drop, GRAVITY, Picture, SPACING, STEP, Water},
};

pub const WHEEL: [f32; 2] = [164.0, 130.0];
pub const RIM: f32 = 58.0;
const SOLE: f32 = 37.0;
pub const BUCKETS: usize = 16;
/// How far a bucket leans against the turn, as an angle.
const LEAN: f32 = 0.2;
pub const DRUM: [f32; 2] = [312.0, 128.0];
pub const DRUM_RADIUS: f32 = 24.0;

pub const ROOM: Area = Area::new(-84.0, -10.0, 566.0, 280.0);
const FLUME_BED: f32 = 66.0;
const FLUME_END: f32 = 150.0;
pub const GATE: f32 = 108.0;
const GATE_LIFT: f32 = 17.0;
pub const CHANNEL_BED: f32 = 228.0;
const CHANNEL_START: f32 = 92.0;
pub const TAIL: f32 = 438.0;
const TAIL_WIDTH: f32 = 7.0;
/// The upper edge of the tail board, raised and lowered.
const CREST: (f32, f32) = (192.0, 218.5);
const SOLIDS: [Area; 5] = [
    Area::new(-120.0, FLUME_BED, FLUME_END, FLUME_BED + 9.0),
    Area::new(-120.0, CHANNEL_BED, TAIL + TAIL_WIDTH, 300.0),
    Area::new(CHANNEL_START - 40.0, 178.0, CHANNEL_START, 300.0),
    Area::new(TAIL, 247.0, 640.0, 300.0),
    Area::new(ROOM.left, 0.0, GATE - 4.0, 30.0),
];
/// Room for water in front of the gate at normal and at high water.
const RIVER: (f32, f32) = (23.0, 31.0);

/// Turns per second the pulper likes.
pub const PACE: f32 = 0.25;
pub const BAND: f32 = 0.032;
const CHERRIES: u32 = 44;
const INERTIA: f32 = 900_000.0;
const LOAD: f32 = 330_000.0;
const DROP_MASS: f32 = 0.58;
/// Seconds left to skim once the hopper is empty.
const REST_SECONDS: f32 = 9.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Went through the drum with its fruit still on.
    Cherry,
    Bean,
    Chip,
    Skin,
    Leaf,
}

#[derive(Clone, Copy)]
pub struct Thing {
    pub kind: Kind,
    pub at: [f32; 2],
    pub speed: [f32; 2],
    pub turn: f32,
    pub wet: f32,
    /// Already over the board.
    pub gone: bool,
}

/// What just happened, for the ears and the eyes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum News {
    Pulped,
    Stuck,
    Broken,
    BeanLost,
    SkinGone,
    Surge,
    Leaves,
    LeavesGone,
    Clump,
    ClumpGone,
    HopperEmpty,
}

#[derive(Default, Clone, Copy)]
pub struct Tally {
    pub stuck: u32,
    pub broken: u32,
    pub washed_away: u32,
}

pub struct Mill {
    pub water: Water,
    pub things: Vec<Thing>,
    /// Turns per second, and where the wheel stands in radians. It turns clockwise.
    pub speed: f32,
    pub angle: f32,
    /// How far the gate is up and the tail board down, from 0 to 1.
    pub gate: f32,
    pub tail: f32,
    pub left: u32,
    pub tally: Tally,
    pub time: f32,
    pub news: Vec<News>,
    river: f32,
    surge: f32,
    /// Leaves that hang in the gate, from 0 to 1.
    pub leaves: f32,
    pub clump: f32,
    trouble: f32,
    troubles: u32,
    fall: f32,
    rest: f32,
    spill: f32,
    rng: Rng,
    heavy: bool,
    sieve: bool,
    owed: f32,
}

impl Mill {
    pub fn new(seed: u64, flywheel: bool, sieve: bool) -> Self {
        let mut mill = Self {
            water: Water::new(ROOM),
            things: Vec::new(),
            speed: 0.0,
            angle: 0.0,
            gate: 0.0,
            tail: 0.0,
            left: CHERRIES,
            tally: Tally::default(),
            time: 0.0,
            news: Vec::new(),
            river: RIVER.0,
            surge: 0.0,
            leaves: 0.0,
            clump: 0.0,
            trouble: 7.0,
            troubles: seed as u32 % 3,
            fall: 0.0,
            rest: 0.0,
            spill: 0.0,
            rng: Rng::new(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15)),
            heavy: flywheel,
            sieve,
            owed: 0.0,
        };
        for (from, to, top, bed) in [(ROOM.left, GATE - 4.0, FLUME_BED - RIVER.0, FLUME_BED), (CHANNEL_START, TAIL, CHANNEL_BED - 16.0, CHANNEL_BED)] {
            let (columns, rows) = (((to - from) / SPACING) as i32, ((bed - top) / SPACING) as i32);
            for (i, j) in (0..columns).flat_map(|i| (0..rows).map(move |j| (i, j))) {
                let shift = (j % 2) as f32 * SPACING / 2.0;
                mill.water.drops.push(Drop::new([from + 1.5 + i as f32 * SPACING + shift, bed - 1.5 - j as f32 * SPACING], [0.0; 2]));
            }
        }
        for _ in 0..90 {
            mill.flow();
        }
        mill
    }

    pub fn is_happy(&self) -> bool {
        (self.speed - PACE).abs() < BAND
    }

    /// Cherries only fall once the wheel has got going.
    pub fn is_running(&self) -> bool {
        self.time > 4.0 || self.left < CHERRIES
    }

    pub fn is_done(&self) -> bool {
        self.left == 0 && (self.rest > REST_SECONDS || self.rest > 2.5 && self.count(Kind::Skin) == 0)
    }

    pub fn count(&self, kind: Kind) -> usize {
        self.things.iter().filter(|t| t.kind == kind && !t.gone).count()
    }

    pub fn crest(&self) -> f32 {
        CREST.0 + (CREST.1 - CREST.0) * self.tail
    }

    /// Shares of the batch: stuck in their fruit, broken, washed away, and the skins left among the beans.
    pub fn losses(&self) -> [f32; 4] {
        let whole = 2.0 * (CHERRIES - self.left).max(1) as f32;
        [self.tally.stuck as f32 * 2.0, self.tally.broken as f32, self.tally.washed_away as f32, self.count(Kind::Skin) as f32 * 2.0].map(|n| n / whole)
    }

    pub fn care(&self) -> f32 {
        let [stuck, broken, away, skins] = self.losses();
        (1.0 - 1.25 * (stuck + broken + away) - 0.6 * skins).clamp(0.1, 1.0)
    }

    /// `gate` is where the hand wants it, from 0 to 1.
    pub fn advance(&mut self, dt: f32, gate: f32, tail: bool) {
        self.news.clear();
        self.owed = (self.owed + dt).min(3.0 * STEP);
        while self.owed >= STEP {
            self.owed -= STEP;
            self.time += STEP;
            self.gate += (gate.clamp(0.0, 1.0) - self.gate).clamp(-1.5 * STEP, 1.5 * STEP);
            self.tail = (self.tail + if tail { 0.85 * STEP } else { -3.0 * STEP }).clamp(0.0, 1.0);
            self.worries();
            self.pulp();
            self.flow();
            self.float();
        }
    }

    fn worries(&mut self) {
        self.surge = (self.surge - STEP).max(0.0);
        let level = if self.surge > 0.0 { RIVER.1 } else { RIVER.0 };
        self.river += (level - self.river) * 1.4 * STEP;
        if self.leaves > 0.0 && self.gate > 0.8 {
            self.leaves -= 1.6 * STEP;
            if self.leaves <= 0.0 {
                self.leaves = 0.0;
                self.news.push(News::LeavesGone);
                for i in 0..7 {
                    let speed = [self.rng.range(60.0, 110.0), self.rng.range(-20.0, 10.0)];
                    self.things.push(Thing { kind: Kind::Leaf, at: [GATE + 8.0, FLUME_BED - 4.0 - i as f32], speed, turn: i as f32, wet: 1.0, gone: false });
                }
            }
        }
        if self.clump > 0.0 {
            self.clump -= STEP * (0.12 + 1.5 * self.speed.max(0.0));
            if self.clump <= 0.0 {
                self.clump = 0.0;
                self.news.push(News::ClumpGone);
            }
        }
        if !self.is_running() || self.left == 0 {
            return;
        }
        self.trouble -= STEP;
        if self.trouble <= 0.0 {
            self.trouble = self.rng.range(6.5, 9.0);
            self.troubles += 1;
            match self.troubles % 3 {
                0 => {
                    self.surge = 3.5;
                    self.news.push(News::Surge);
                }
                1 => {
                    self.leaves = 1.0;
                    self.news.push(News::Leaves);
                }
                _ => {
                    self.clump = 1.0;
                    self.news.push(News::Clump);
                }
            }
        }
    }

    fn pulp(&mut self) {
        if self.left == 0 {
            self.rest += STEP;
            return;
        }
        if !self.is_running() {
            return;
        }
        self.fall += STEP * (0.7 + 3.0 * self.speed.clamp(0.0, 0.5));
        if self.fall < 1.0 {
            return;
        }
        self.fall -= 1.0;
        self.left -= 1;
        let off = (self.speed - PACE).abs() - BAND;
        let fails = self.rng.unit() < off * 9.0;
        let mut out = |kind: Kind, mill_rng: &mut Rng| {
            let at = [DRUM[0] + DRUM_RADIUS + mill_rng.range(5.0, 15.0), DRUM[1] + 35.0 + mill_rng.range(-3.0, 3.0)];
            let speed = [mill_rng.range(-8.0, 26.0), mill_rng.range(30.0, 80.0)];
            self.things.push(Thing { kind, at, speed, turn: mill_rng.range(0.0, TAU), wet: 0.0, gone: false });
        };
        let rng = &mut self.rng;
        if fails && self.speed < PACE {
            out(Kind::Cherry, rng);
            self.tally.stuck += 1;
            self.news.push(News::Stuck);
        } else {
            let kind = if fails { Kind::Chip } else { Kind::Bean };
            out(kind, rng);
            out(kind, rng);
            if !(self.sieve && self.left % 2 == 0) {
                out(Kind::Skin, rng);
            }
            self.tally.broken += if fails { 2 } else { 0 };
            self.news.push(if fails { News::Broken } else { News::Pulped });
        }
        if self.left == 0 {
            self.news.push(News::HopperEmpty);
        }
    }

    /// The lower edge of the gate.
    pub fn sill(&self) -> f32 {
        FLUME_BED - GATE_LIFT * self.gate
    }

    fn gate_area(&self) -> Area {
        let clogged = (FLUME_BED - self.sill()) * 0.62 * self.leaves;
        Area::new(GATE - 3.5, 0.0, GATE + 3.5, self.sill() + clogged)
    }

    fn flow(&mut self) {
        // The river keeps the flume filled up to its own level.
        self.spill += STEP * 900.0;
        let brim = FLUME_BED - self.river;
        while self.spill > 1.0 {
            self.spill -= 1.0;
            let at = [ROOM.left + self.rng.range(1.0, 26.0), self.rng.range(brim, FLUME_BED - 2.0)];
            if self.water.feel(at).0 < 0.72 {
                self.water.drops.push(Drop::new(at, [90.0, 0.0]));
            }
        }
        let (gate, crest, turn) = (self.gate_area(), self.crest(), self.speed * TAU);
        let lost = Area::new(TAIL, crest, TAIL + TAIL_WIDTH, CHANNEL_BED);
        let mut torque = 0.0;
        let angle = self.angle;
        self.water.step(|drop| {
            for solid in &SOLIDS {
                Water::eject(drop, solid);
            }
            Water::eject(drop, &gate);
            if lost.holds(drop.at) {
                // The board is a grating that lets water through, but slowly.
                let slow = 22.0 * STEP;
                drop.at[0] = drop.at[0].clamp(drop.before[0] - slow, drop.before[0] + slow);
                drop.at[1] = drop.at[1].clamp(drop.before[1] - slow, drop.before[1] + slow);
            }
            torque += push_buckets(drop, angle, turn);
        });
        let gear = 1.0 + 2.4 * self.clump;
        let weight = INERTIA * if self.heavy { 2.2 } else { 1.0 };
        let load = LOAD * gear * turn + 14_000.0 * turn.signum() * (turn.abs() * 8.0).min(1.0);
        let turn = turn + (torque * DROP_MASS - load) / weight * STEP;
        self.speed = turn / TAU;
        self.angle = (self.angle + turn * STEP).rem_euclid(TAU);
        self.water.keep(&ROOM);
    }

    fn float(&mut self) {
        let board = Area::new(TAIL, self.crest(), TAIL + TAIL_WIDTH, CHANNEL_BED);
        let lively = if self.sieve { 1.5 } else { 1.0 };
        for thing in &mut self.things {
            let (deep, stream) = self.water.feel(thing.at);
            let (lift, drag) = match thing.kind {
                Kind::Bean => (0.42, 3.6),
                Kind::Chip => (0.8, 6.0),
                Kind::Cherry => (0.86, 5.0),
                Kind::Skin | Kind::Leaf => (1.0 + 0.5 * lively, 7.0),
            };
            thing.wet = deep;
            thing.speed[1] += GRAVITY * (1.0 - lift * deep) * STEP;
            for k in [0, 1] {
                thing.speed[k] += (stream[k] - thing.speed[k]) * drag * deep * STEP;
                thing.at[k] += thing.speed[k] * STEP;
            }
            thing.turn += thing.speed[0] * 0.09 * STEP;
            let radius = thing.kind.radius();
            let mut touch = |solid: &Area| {
                let before = thing.at;
                if solid.eject(&mut thing.at, radius) {
                    if thing.at[1] != before[1] {
                        thing.speed[1] = 0.0;
                        thing.speed[0] *= 1.0 - 16.0 * STEP;
                    } else {
                        thing.speed[0] = 0.0;
                    }
                }
            };
            SOLIDS.iter().for_each(&mut touch);
            touch(&board);
            if thing.at[0] > board.left && thing.at[1] < board.top {
                thing.speed[0] = thing.speed[0].max(25.0);
            }
            let away = [thing.at[0] - WHEEL[0], thing.at[1] - WHEEL[1]];
            let far = away[0].hypot(away[1]);
            if far < RIM + radius && far > 1.0 {
                thing.at = [0, 1].map(|k| WHEEL[k] + away[k] / far * (RIM + radius));
            }
        }
        for i in 0..self.things.len() {
            for j in i + 1..self.things.len() {
                let (a, b) = (self.things[i], self.things[j]);
                // Skins slip up between the beans.
                if a.kind.floats() != b.kind.floats() {
                    continue;
                }
                let away = [b.at[0] - a.at[0], b.at[1] - a.at[1]];
                let far = away[0].hypot(away[1]);
                let near = (a.kind.radius() + b.kind.radius()) * 1.05;
                if far < near && far > 0.01 {
                    let push = (near - far) * 0.45 / far;
                    for k in [0, 1] {
                        self.things[i].at[k] -= away[k] * push;
                        self.things[j].at[k] += away[k] * push;
                    }
                }
            }
        }
        let news = &mut self.news;
        let tally = &mut self.tally;
        self.things.retain_mut(|thing| {
            if !thing.gone && thing.at[0] > TAIL + TAIL_WIDTH + 3.0 {
                thing.gone = true;
                match thing.kind {
                    Kind::Bean => {
                        tally.washed_away += 1;
                        news.push(News::BeanLost);
                    }
                    Kind::Skin => news.push(News::SkinGone),
                    _ => {}
                }
            }
            thing.at[0] < ROOM.right - 8.0
        });
    }
}

impl Kind {
    fn floats(self) -> bool {
        matches!(self, Kind::Skin | Kind::Leaf)
    }

    fn radius(self) -> f32 {
        match self {
            Kind::Cherry => 3.0,
            Kind::Bean => 2.4,
            Kind::Chip => 1.4,
            Kind::Skin | Kind::Leaf => 2.0,
        }
    }
}

/// Keeps a drop out of the wheel's wood and returns the torque it leaves there.
fn push_buckets(drop: &mut Drop, angle: f32, turn: f32) -> f32 {
    let from = [drop.at[0] - WHEEL[0], drop.at[1] - WHEEL[1]];
    let far = from[0].hypot(from[1]);
    if far > RIM + 2.0 {
        return 0.0;
    }
    let mut at = from;
    if far < SOLE + 1.6 {
        at = from.map(|v| v / far.max(0.1) * (SOLE + 1.6));
    }
    let width = TAU / BUCKETS as f32;
    let place = ((at[1].atan2(at[0]) - angle) / width).round();
    for i in [-1.0, 0.0, 1.0] {
        let [a, b] = bucket(angle + turn * STEP + (place + i) * width);
        let along = [b[0] - a[0], b[1] - a[1]];
        let length = along[0] * along[0] + along[1] * along[1];
        let share = (((at[0] - a[0]) * along[0] + (at[1] - a[1]) * along[1]) / length).clamp(0.0, 1.0);
        let off = [at[0] - a[0] - share * along[0], at[1] - a[1] - share * along[1]];
        let gap = off[0].hypot(off[1]);
        if gap < 2.0 && gap > 0.001 {
            at = [0, 1].map(|k| at[k] + off[k] / gap * (2.0 - gap));
        }
    }
    let moved = [at[0] - from[0], at[1] - from[1]];
    drop.at = [WHEEL[0] + at[0], WHEEL[1] + at[1]];
    -(at[0] * moved[1] - at[1] * moved[0]) / (STEP * STEP)
}

/// Both ends of the board of a bucket, seen from the axle.
pub fn bucket(angle: f32) -> [[f32; 2]; 2] {
    let end = |angle: f32, far: f32| [angle.cos() * far, angle.sin() * far];
    [end(angle, SOLE), end(angle - LEAN, RIM)]
}

/// Where the picture of everything that moves lies, and its size.
pub const CORNER: [f32; 2] = [-80.0, 34.0];
pub const SIZE: [usize; 2] = [640, 230];

/// The brass ring of the governor: its middle, and how long the arms are.
const RING: [f32; 2] = [398.0, 74.0];
const ARM: f32 = 36.0;
const INK: [u8; 3] = [0x2b, 0x1a, 0x24];

const SHADE: [u8; 3] = [0x1f, 0x4a, 0x6e];

impl Mill {
    pub fn paint(&self, pixels: &mut [u8]) {
        let mut picture = Picture { pixels, width: SIZE[0], corner: CORNER };
        self.water.paint(&mut picture);
        // No water shows on the stones of the left bank.
        let bank = (CHANNEL_START - CORNER[0]) as usize * 4;
        picture.pixels.chunks_exact_mut(SIZE[0] * 4).skip((178.0 - CORNER[1]) as usize).for_each(|row| row[..bank].fill(0));
        self.paint_hopper(&mut picture);
        for i in 0..(self.leaves * 11.0).ceil() as usize {
            let at = [GATE - 5.0 - (i % 3) as f32 * 3.5, FLUME_BED - 2.0 - i as f32 * 1.7];
            Thing::still(Kind::Leaf, at, i as f32 * 1.3).paint(&mut picture);
        }
        self.paint_governor(&mut picture);
        for thing in &self.things {
            thing.paint(&mut picture);
        }
    }

    fn paint_hopper(&self, picture: &mut Picture) {
        let shake = (self.time * 40.0).sin() * (self.speed * 2.0 + self.clump).min(1.0) * 0.5;
        for i in 0..self.left {
            let (row, place) = if i < 4 { (0, i) } else if i < 11 { (1, i - 4) } else { ((i - 11) / 10 + 2, (i - 11) % 10) };
            let wide = match row {
                0 => 1.5,
                1 => 3.0,
                _ => 4.5,
            };
            let at = [DRUM[0] + (place as f32 - wide) * 6.4 + (row % 2) as f32 * 1.5 + shake, 95.0 - row as f32 * 5.6];
            Thing::still(Kind::Cherry, at, 0.0).paint(picture);
        }
        for i in 0..(self.clump * 6.0).ceil() as usize {
            let angle = -1.75 + 0.27 * i as f32 + shake * 0.05;
            let at = [DRUM[0] + angle.cos() * (DRUM_RADIUS + 5.0), DRUM[1] + angle.sin() * (DRUM_RADIUS + 5.0)];
            Thing::still(Kind::Cherry, at, 0.0).paint(picture);
        }
    }

    /// The faster it spins, the higher the balls fly. In the green they are right.
    fn paint_governor(&self, picture: &mut Picture) {
        let down = (55.0 + (self.speed - PACE) / BAND * 8.0).clamp(10.0, 122.0).to_radians();
        let spin = (self.angle * 9.0).cos();
        let brass = |far: f32| if far > 0.72 { INK } else { [0xc0, 0x7f, 0x2e] };
        picture.line([RING[0], RING[1] - 34.0], [RING[0], RING[1] + 32.0], 2.0, brass);
        let collar = RING[1] + ARM * 0.92 * down.cos().max(-0.4) - 4.0;
        for side in [-1.0, 1.0] {
            let elbow = [RING[0] + side * down.sin() * ARM * 0.5, RING[1] + down.cos() * ARM * 0.5];
            picture.line([RING[0], collar.max(RING[1] + 4.0)], elbow, 1.2, |_| [0x8a, 0x4a, 0x26]);
            let ball = [RING[0] + side * down.sin() * ARM, RING[1] + down.cos() * ARM];
            picture.line(RING, ball, 1.6, brass);
            let size = 6.4 + 0.9 * side * spin;
            let light = if self.is_happy() { [0xff, 0xf6, 0xc2] } else { [0xff, 0xe5, 0x8a] };
            picture.stamp(ball, 8, 1.0, |x, y| {
                let far = x.hypot(y);
                Some(match x + y {
                    _ if far > size => return None,
                    _ if far > size - 1.2 => INK,
                    d if d < -4.0 => light,
                    d if d < 1.0 => [0xef, 0xb8, 0x45],
                    d if d < 4.5 => [0xc0, 0x7f, 0x2e],
                    _ => [0x8a, 0x4a, 0x26],
                })
            });
        }
        picture.stamp(RING, 4, 1.0, |x, y| match x.hypot(y) {
            far if far > 4.2 => None,
            far if far > 3.0 => Some(INK),
            _ => Some([0xff, 0xe5, 0x8a]),
        });
    }
}

impl Thing {
    fn still(kind: Kind, at: [f32; 2], turn: f32) -> Self {
        Self { kind, at, speed: [0.0; 2], turn, wet: 0.0, gone: false }
    }

    fn paint(&self, picture: &mut Picture) {
        let (sin, cos) = self.turn.sin_cos();
        // Colours fade under water.
        let tint = |c: [u8; 3]| [0, 1, 2].map(|k| (c[k] as f32 + (SHADE[k] as f32 - c[k] as f32) * 0.22 * self.wet) as u8);
        let look = |x: f32, y: f32| {
            let (u, v) = (x * cos + y * sin, y * cos - x * sin);
            let color = match self.kind {
                Kind::Bean => match (u / 3.6).powi(2) + (v / 2.6).powi(2) {
                    q if q > 1.0 => return None,
                    _ if v.abs() < 0.6 && u.abs() < 2.4 => [0xb8, 0x8a, 0x52],
                    q if q > 0.55 && y > 0.0 => [0xc9, 0xa0, 0x66],
                    _ if y < -0.5 => [0xff, 0xf4, 0xcc],
                    _ => [0xf0, 0xd8, 0x9c],
                },
                Kind::Chip => match (u / 2.4).powi(2) + (v / 1.7).powi(2) {
                    q if q > 1.0 || u > 1.0 => return None,
                    _ => [0xd8, 0xb0, 0x78],
                },
                Kind::Cherry => match x * x + y * y {
                    q if q > 10.5 => return None,
                    _ if x < 0.0 && y < -0.5 && x > -2.5 && y > -2.5 => [0xf7, 0xa9, 0x8a],
                    _ if y > 1.0 || x > 2.0 => [0x8f, 0x2a, 0x35],
                    _ => [0xd6, 0x3c, 0x3c],
                },
                Kind::Skin => match (u.hypot(v), v) {
                    (r, v) if r > 3.6 || r < 1.6 || v > 1.0 => return None,
                    (r, _) if r > 2.8 => [0xb0, 0x34, 0x40],
                    _ => [0xe5, 0x73, 0x5a],
                },
                Kind::Leaf => match (u / 4.4).powi(2) + (v / 1.9).powi(2) {
                    q if q > 1.0 => return None,
                    _ if v.abs() < 0.5 => [0xd3, 0xe2, 0x7a],
                    _ => [0x6b, 0xa0, 0x46],
                },
            };
            Some(tint(color))
        };
        picture.stamp(self.at, 5, 1.0, look);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    /// Somebody who looks at the governor and the skins and answers a little late.
    fn attentive(mill: &Mill, seen: f32) -> (f32, bool) {
        let gate = if mill.leaves > 0.0 { 1.0 } else { (0.4 + (PACE - seen) * 4.0).clamp(0.05, 0.9) };
        let skins = mill.count(Kind::Skin);
        (gate, skins >= 5 && mill.time % 2.6 < 0.8 || mill.left == 0 && skins > 0 && mill.time % 2.2 < 0.9)
    }

    fn play(seed: u64, perks: bool, mut hand: impl FnMut(&Mill) -> (f32, bool)) -> Mill {
        let mut mill = Mill::new(seed, perks, perks);
        while !mill.is_done() {
            let (gate, tail) = hand(&mill);
            mill.advance(FRAME, gate, tail);
            assert!(mill.time < 90.0, "{} cherries never fell", mill.left);
        }
        mill
    }

    fn careful(seed: u64, perks: bool) -> Mill {
        let mut late = std::collections::VecDeque::from([0.0; 15]);
        play(seed, perks, move |mill| {
            late.push_back(mill.speed);
            attentive(mill, late.pop_front().unwrap())
        })
    }

    #[test]
    fn care_pays_and_every_carelessness_costs_something_else() {
        let mean = |perks| (1..4).map(|seed| careful(seed, perks).care()).sum::<f32>() / 3.0;
        let (plain, skilled) = (mean(false), mean(true));
        assert!((0.7..0.95).contains(&plain) && skilled > plain, "{plain} {skilled}");
        let [stuck, broken, ..] = play(1, false, |_| (1.0, false)).losses();
        assert!(broken > 0.5 && stuck < 0.1);
        let [stuck, broken, ..] = play(1, false, |_| (0.12, false)).losses();
        assert!(stuck > 0.5 && broken < 0.1);
        let [.., away, skins] = play(1, false, |_| (0.4, false)).losses();
        assert!(skins > 0.4 && away < 0.1);
        let [.., away, skins] = play(1, false, |_| (0.4, true)).losses();
        assert!(skins < 0.1 && away > 0.15);
    }

    #[test]
    fn water_stays_calm_and_in_its_bed() {
        let mut mill = Mill::new(3, false, false);
        for i in 0..60 * 40 {
            mill.advance(FRAME, if i % 300 < 150 { 1.0 } else { 0.0 }, i % 170 < 60);
            assert!(mill.water.drops.len() < 3000);
            for drop in &mill.water.drops {
                assert!(ROOM.holds(drop.at));
                assert!(!SOLIDS.iter().any(|s| Area::new(s.left + 2.0, s.top + 2.0, s.right - 2.0, s.bottom - 2.0).holds(drop.at)), "{:?}", drop.at);
            }
        }
        for _ in 0..60 * 20 {
            mill.advance(FRAME, 0.0, false);
        }
        let still = mill.water.drops.iter().filter(|d| d.at[0] < GATE - 10.0 && d.at[0] > 0.0).map(|d| d.speed[0].hypot(d.speed[1])).fold(0.0, f32::max);
        assert!(still < 40.0, "{still}");
    }

    #[test]
    #[ignore = "prints how long a frame takes"]
    fn cost() {
        let mut mill = Mill::new(5, false, false);
        let mut pixels = vec![0; SIZE[0] * SIZE[1] * 4];
        let (mut flow, mut paint) = (0.0f32, 0.0f32);
        for _ in 0..60 * 30 {
            let start = std::time::Instant::now();
            mill.advance(FRAME, 0.45, false);
            flow += start.elapsed().as_secs_f32();
            let start = std::time::Instant::now();
            mill.paint(&mut pixels);
            paint += start.elapsed().as_secs_f32();
        }
        println!("{} drops, {:.2} ms to move and {:.2} ms to paint a frame", mill.water.drops.len(), flow / 1.8, paint / 1.8);
    }
}
