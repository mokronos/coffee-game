//! Roasting: beans tumble in a turning drum over a fire. Every bean has its own heat and colour.
//! Too slow and they lie on hot iron, too fast and they cling to it; you choose when to let them out.
//! Places are pixels of the 480 by 270 picture.

use std::f32::consts::{PI, TAU};

use crate::{
    beans::RoastLevel,
    rng::Rng,
    water::{Area, GRAVITY, Picture, STEP},
};

pub const DRUM: [f32; 2] = [240.0, 108.0];
pub const RADIUS: f32 = 76.0;
const WALL: f32 = 7.0;
const VANES: usize = 5;
const VANE: f32 = 9.0;
const SECTORS: usize = 30;
const BEANS: usize = 76;
/// The door in the lower right of the drum, as angles from the right, clockwise.
const DOOR: (f32, f32) = (0.42, 1.0);
const CHUTE: [[f32; 2]; 2] = [[275.0, 180.0], [350.0, 206.0]];
pub const TRAY: Area = Area::new(340.0, 196.0, 464.0, 224.0);

/// Turns per second of the crank at its slowest and fastest.
pub const CRANK: (f32, f32) = (0.04, 0.6);
const FIRST_CRACK: f32 = 0.34;
const SECOND_CRACK: f32 = 0.8;
const SCORCHING: f32 = 262.0;
const ZONE: f32 = 0.055;

pub fn target(level: RoastLevel) -> f32 {
    match level {
        RoastLevel::Light => 0.46,
        RoastLevel::Medium => 0.68,
        RoastLevel::Dark => 0.9,
    }
}

#[derive(Clone, Copy)]
pub struct Grain {
    pub at: [f32; 2],
    before: [f32; 2],
    speed: [f32; 2],
    turn: f32,
    pub heat: f32,
    pub done: f32,
    pub burn: f32,
    /// How far this bean cracks early or late.
    shift: f32,
    touch: f32,
    out: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum News {
    FirstCrack([f32; 2]),
    SecondCrack([f32; 2]),
    LogFell,
    DampWood,
    BeltSlips,
}

pub struct Roast {
    pub beans: Vec<Grain>,
    pub flame: f32,
    pub air: f32,
    /// Turns per second, against the clock.
    pub speed: f32,
    pub angle: f32,
    iron: [f32; SECTORS],
    pub time: f32,
    pub open: Option<f32>,
    pub news: Vec<News>,
    gust: f32,
    /// Seconds for which the belt will still slip.
    slip: f32,
    fate: f32,
    rng: Rng,
    /// How well the drum spreads the heat, from 0 for thin sheet.
    bulk: f32,
    tray: bool,
    owed: f32,
    fire: Vec<u8>,
}

impl Roast {
    pub fn new(seed: u64, bulk: f32, cooling_tray: bool) -> Self {
        let mut rng = Rng::new(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let beans = (0..BEANS)
            .map(|i| {
                let at = [DRUM[0] - 42.0 + (i % 9) as f32 * 10.5 + rng.range(-1.0, 1.0), DRUM[1] + 50.0 - (i / 9) as f32 * 10.0];
                Grain { at, before: at, speed: [0.0; 2], turn: rng.range(0.0, TAU), heat: 60.0, done: 0.0, burn: 0.0, shift: rng.range(-0.03, 0.03), touch: 0.0, out: false }
            })
            .collect();
        let fire = vec![0; FIRE[0] * FIRE[1]];
        let mut roast = Self {
            beans, flame: 0.3, air: 120.0, speed: 0.1, angle: 0.0, iron: [150.0; SECTORS], time: 0.0, open: None, news: Vec::new(),
            gust: 0.0, slip: 0.0, fate: 9.0, rng, bulk, tray: cooling_tray, owed: 0.0, fire,
        };
        (0..90).for_each(|_| roast.tumble());
        roast
    }

    pub fn advance(&mut self, dt: f32, bellows: bool, speed: f32) {
        self.news.clear();
        self.owed = (self.owed + dt).min(3.0 * STEP);
        while self.owed >= STEP {
            self.owed -= STEP;
            self.time += STEP;
            self.slip = (self.slip - STEP).max(0.0);
            let grip = if self.slip > 0.0 { 0.5 } else { 1.0 };
            let wanted = if self.open.is_some() { speed.clamp(0.18, 0.26) } else { speed.clamp(CRANK.0, CRANK.1) * grip };
            self.speed += (wanted - self.speed) * 3.0 * STEP;
            self.burn(bellows);
            self.tumble();
            self.cook();
            if let Some(time) = &mut self.open {
                *time += STEP;
            }
        }
        self.flicker();
    }

    /// Pulls the door open. The beans fall into the tray.
    pub fn drop_beans(&mut self) {
        self.open.get_or_insert(0.0);
    }

    pub fn is_done(&self) -> bool {
        self.open.is_some_and(|time| time > 6.0 || time > 2.2 && self.beans.iter().all(|b| b.out && b.heat < 120.0))
    }

    fn burn(&mut self, bellows: bool) {
        self.fate -= STEP;
        if self.fate < 0.0 && self.open.is_none() {
            self.fate = self.rng.range(6.5, 9.5);
            self.news.push(match self.rng.index(3) {
                0 => {
                    self.gust = 2.2;
                    News::LogFell
                }
                1 => {
                    self.gust = -3.0;
                    News::DampWood
                }
                _ => {
                    self.slip = 4.0;
                    News::BeltSlips
                }
            });
        }
        let gust = if self.gust == 0.0 { 0.0 } else { self.gust.signum() };
        self.gust = if self.gust.abs() <= STEP { 0.0 } else { self.gust - gust * STEP };
        let blown = if bellows { 1.0 } else { 0.12 };
        let wanted = if self.open.is_some() { 0.1 } else { blown + 0.4 * gust };
        self.flame = (self.flame + (wanted - self.flame) * if bellows { 1.5 } else { 0.9 } * STEP).clamp(0.05, 1.1);
        self.air += (105.0 + 200.0 * self.flame - self.air) * 0.3 * STEP;
        let bulk = self.bulk.min(1.5);
        let (mass, share) = (1.0 - 0.45 * bulk, 0.5 + 1.1 * bulk);
        let before = self.iron;
        for (i, iron) in self.iron.iter_mut().enumerate() {
            let place = (i as f32 + 0.5) / SECTORS as f32 * TAU + self.angle;
            let below = ((place - PI / 2.0).cos() * 1.6 - 0.6).max(0.0);
            *iron += (below * self.flame * 135.0 * mass + (self.air - *iron) * 0.4 * mass) * STEP;
            let beside = before[(i + 1) % SECTORS] + before[(i + SECTORS - 1) % SECTORS] - 2.0 * before[i];
            *iron += beside * share * STEP;
        }
    }

    /// The piece of the wall next to a place, seen from the axle.
    fn sector(&self, from: [f32; 2]) -> usize {
        (((from[1].atan2(from[0]) - self.angle).rem_euclid(TAU) / TAU * SECTORS as f32) as usize).min(SECTORS - 1)
    }

    fn tumble(&mut self) {
        // Against the clock means that angles, which grow clockwise here, get smaller.
        let turn = -self.speed * TAU;
        self.angle = (self.angle + turn * STEP).rem_euclid(TAU);
        let (angle, open) = (self.angle, self.open.is_some());
        for bean in &mut self.beans {
            bean.speed[1] += GRAVITY * STEP;
            bean.before = bean.at;
            bean.at = [0, 1].map(|k| bean.at[k] + bean.speed[k] * STEP);
            bean.touch = (bean.touch - 6.0 * STEP).max(0.0);
        }
        for _ in 0..3 {
            for i in 0..self.beans.len() {
                for j in i + 1..self.beans.len() {
                    let (a, b) = (self.beans[i], self.beans[j]);
                    let away = [b.at[0] - a.at[0], b.at[1] - a.at[1]];
                    let near = a.radius() + b.radius();
                    let square = away[0] * away[0] + away[1] * away[1];
                    // In the tray they lie two deep.
                    let apart = a.out && b.out && a.at[0].min(b.at[0]) > TRAY.left && (i + j) % 2 == 1;
                    if square >= near * near || square < 1e-4 || apart {
                        continue;
                    }
                    let far = square.sqrt();
                    let way = away.map(|v| v / far);
                    let push = (near - far) * 0.5;
                    let shared = (a.heat - b.heat) * 0.45 * STEP;
                    self.beans[i].heat -= shared;
                    self.beans[j].heat += shared;
                    let slide = [0, 1].map(|k| (b.at[k] - b.before[k]) - (a.at[k] - a.before[k]));
                    let along = slide[1] * way[0] - slide[0] * way[1];
                    let rub = (along * 0.5).clamp(-0.45 * push, 0.45 * push);
                    let side = [-way[1] * rub, way[0] * rub];
                    for k in [0, 1] {
                        self.beans[i].at[k] += side[k] - way[k] * push;
                        self.beans[j].at[k] += way[k] * push - side[k];
                    }
                }
            }
            for bean in &mut self.beans {
                if bean.out { bean.leave() } else { bean.stay(angle, turn, open) }
            }
        }
        for bean in &mut self.beans {
            let moved = [0, 1].map(|k| bean.at[k] - bean.before[k]);
            bean.speed = moved.map(|v| (v / STEP * 0.999).clamp(-400.0, 400.0));
            bean.turn += (moved[0] + moved[1]) * 0.12;
        }
    }

    fn cook(&mut self) {
        for i in 0..self.beans.len() {
            let bean = self.beans[i];
            let from = [bean.at[0] - DRUM[0], bean.at[1] - DRUM[1]];
            let wall = self.iron[self.sector(from)];
            let bean = &mut self.beans[i];
            if bean.out {
                bean.heat += (25.0 - bean.heat) * if self.tray { 6.0 } else { 0.3 } * STEP;
            } else {
                // What spins fast is pressed against the iron.
                let press = (bean.speed[0].powi(2) + bean.speed[1].powi(2)) / (RADIUS * GRAVITY);
                let press = (press - 0.6).clamp(0.0, 3.0);
                let grip = bean.touch * (0.2 + 0.35 * press);
                bean.heat += ((self.air - bean.heat) * 0.3 + (wall - bean.heat) * grip) * STEP;
                bean.burn += ((wall + 22.0 * press - SCORCHING) / 45.0).clamp(0.0, 1.5) * bean.touch * STEP;
            }
            let before = bean.done;
            let warm = ((bean.heat - 138.0) / 70.0).max(0.0);
            bean.done = (bean.done + warm.powf(1.4) * 0.036 * STEP).min(1.4);
            for (crack, news) in [(FIRST_CRACK, News::FirstCrack(bean.at)), (SECOND_CRACK, News::SecondCrack(bean.at))] {
                if (before..bean.done).contains(&(crack + bean.shift)) {
                    bean.speed = [bean.speed[0] + self.rng.range(-60.0, 60.0), bean.speed[1] - self.rng.range(40.0, 110.0)];
                    self.news.push(news);
                }
            }
        }
    }

    /// How far the whole batch is, from 0 for green to 1 for almost burnt.
    pub fn done(&self) -> f32 {
        self.beans.iter().map(|b| b.done).sum::<f32>() / BEANS as f32
    }

    /// How differently the beans turned out.
    pub fn unevenness(&self) -> f32 {
        let mean = self.done();
        (self.beans.iter().map(|b| (b.done - mean).powi(2)).sum::<f32>() / BEANS as f32).sqrt()
    }

    pub fn scorched(&self) -> f32 {
        self.beans.iter().filter(|b| b.burn > SCORCHED).count() as f32 / BEANS as f32
    }

    /// The share of beans that ride on the wall instead of tumbling.
    pub fn clinging(&self) -> f32 {
        self.beans.iter().filter(|b| b.touch > 0.5 && b.at[1] < DRUM[1] - RADIUS * 0.7).count() as f32 / BEANS as f32
    }

    pub fn can_stop(&self) -> bool {
        self.open.is_none() && self.done() > 0.3
    }

    pub fn level(&self) -> RoastLevel {
        match self.done() {
            d if d < 0.57 => RoastLevel::Light,
            d if d < 0.79 => RoastLevel::Medium,
            _ => RoastLevel::Dark,
        }
    }

    /// 1 for an even batch in the middle of a roast level.
    pub fn score(&self) -> f32 {
        let miss = ((self.done() - target(self.level())).abs() - ZONE * 0.4).max(0.0);
        let uneven = (self.unevenness() - 0.03).max(0.0);
        (1.0 - miss * 3.5 - uneven * 4.0 - self.scorched() * 0.9).clamp(0.1, 1.0)
    }
}

const SCORCHED: f32 = 0.5;

impl Grain {
    /// Beans swell when they crack.
    fn radius(&self) -> f32 {
        4.6 + 0.8 * (self.done / 0.5).min(1.0)
    }

    fn stay(&mut self, angle: f32, turn: f32, open: bool) {
        let from = [self.at[0] - DRUM[0], self.at[1] - DRUM[1]];
        let far = from[0].hypot(from[1]);
        let radius = self.radius();
        let place = from[1].atan2(from[0]);
        if open && (DOOR.0..DOOR.1).contains(&place) {
            self.out = far > RADIUS + 4.0;
            return;
        }
        for i in 0..VANES {
            let angle = angle + i as f32 / VANES as f32 * TAU;
            let way = [angle.cos(), angle.sin()];
            let along = (from[0] * way[0] + from[1] * way[1]).clamp(RADIUS - VANE, RADIUS);
            let off = [from[0] - way[0] * along, from[1] - way[1] * along];
            let gap = off[0].hypot(off[1]);
            if gap < radius + 1.0 && gap > 0.01 {
                self.at = [0, 1].map(|k| self.at[k] + off[k] / gap * (radius + 1.0 - gap));
                self.touch = 1.0;
            }
        }
        let from = [self.at[0] - DRUM[0], self.at[1] - DRUM[1]];
        let far = from[0].hypot(from[1]);
        let deep = far + radius - RADIUS;
        if deep > 0.0 {
            let way = from.map(|v| v / far);
            let slide = (self.at[1] - self.before[1]) * way[0] - (self.at[0] - self.before[0]) * way[1] - turn * RADIUS * STEP;
            let rub = slide.clamp(-0.55 * deep, 0.55 * deep);
            self.at = [self.at[0] - way[0] * deep + way[1] * rub, self.at[1] - way[1] * deep - way[0] * rub];
            self.touch = 1.0;
        }
    }

    /// Down the chute and into the tray.
    fn leave(&mut self) {
        let radius = self.radius();
        let [a, b] = CHUTE;
        let along = [b[0] - a[0], b[1] - a[1]];
        let share = (((self.at[0] - a[0]) * along[0] + (self.at[1] - a[1]) * along[1]) / (along[0] * along[0] + along[1] * along[1])).clamp(0.0, 1.0);
        let off = [0, 1].map(|k| self.at[k] - a[k] - share * along[k]);
        let gap = off[0].hypot(off[1]);
        if gap < radius + 1.0 && gap > 0.01 {
            self.at = [0, 1].map(|k| self.at[k] + off[k] / gap * (radius + 1.0 - gap));
        }
        if self.at[0] > TRAY.left {
            self.at[0] = self.at[0].clamp(TRAY.left + radius, TRAY.right - radius);
            if self.at[1] > TRAY.bottom - radius {
                self.at[1] = TRAY.bottom - radius;
                self.before[0] += (self.at[0] - self.before[0]) * 0.12;
            }
        }
    }

    pub fn color(&self) -> [u8; 3] {
        shade(self.done)
    }
}

const SHADES: [(f32, [u8; 3]); 8] = [
    (0.0, [0x9d, 0xae, 0x66]),
    (0.14, [0xd6, 0xc0, 0x6e]),
    (0.3, [0xcf, 0x9c, 0x52]),
    (0.46, [0xb0, 0x70, 0x38]),
    (0.68, [0x80, 0x48, 0x26]),
    (0.9, [0x4e, 0x2a, 0x1e]),
    (1.1, [0x2a, 0x18, 0x18]),
    (1.4, [0x16, 0x10, 0x14]),
];

pub fn shade(done: f32) -> [u8; 3] {
    let i = SHADES.iter().rposition(|(at, _)| *at <= done).unwrap_or(0).min(SHADES.len() - 2);
    let ((from, a), (to, b)) = (SHADES[i], SHADES[i + 1]);
    blend(a, b, (done - from) / (to - from))
}

fn blend(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|k| (a[k] as f32 + (b[k] as f32 - a[k] as f32) * t) as u8)
}

/// Where the picture of everything that moves lies, and its size.
pub const CORNER: [f32; 2] = [140.0, 16.0];
pub const SIZE: [usize; 2] = [330, 236];
/// Cells of two pixels in which the fire burns, and the place of its upper left corner.
const FIRE: [usize; 2] = [76, 32];
const HEARTH: [f32; 2] = [164.0, 188.0];
/// The middle of the thermometer.
const DIAL: [f32; 2] = [400.0, 68.0];
const EMBERS: [[u8; 3]; 7] = [[0x5a, 0x1c, 0x18], [0x94, 0x2c, 0x1a], [0xd9, 0x43, 0x1f], [0xf5, 0x8a, 0x25], [0xff, 0xb0, 0x35], [0xff, 0xd3, 0x4d], [0xff, 0xf6, 0xc2]];

impl Roast {
    fn paint_needle(&self, picture: &mut Picture) {
        let angle = (-135.0 + 270.0 * self.air / 300.0).to_radians();
        let way = [angle.sin(), -angle.cos()];
        let end = |far: f32| [0, 1].map(|k| DIAL[k] + way[k] * far);
        picture.line(end(-6.0), end(20.0), 1.1, |_| [0xa9, 0x26, 0x2e]);
        picture.stamp(DIAL, 3, 1.0, |x, y| (x.hypot(y) < 3.2).then_some(if x + y < 0.0 { [0xff, 0xe5, 0x8a] } else { [0x8a, 0x4a, 0x26] }));
    }

    /// Heat climbs from cell to cell and gets lost on the way.
    fn flicker(&mut self) {
        let [width, height] = FIRE;
        for x in 0..width {
            let middle = 1.0 - ((x as f32 / width as f32 - 0.5) * 2.0).powi(4);
            let lively = self.rng.range(0.55, 1.0) * middle * (0.4 + 0.7 * self.flame);
            self.fire[(height - 1) * width + x] = (lively * 255.0).min(255.0) as u8;
        }
        let loss = 13.0 - 9.0 * self.flame.min(1.0);
        for y in 0..height - 1 {
            for x in 0..width {
                let from = (x as i32 + self.rng.index(3) as i32 - 1).clamp(0, width as i32 - 1) as usize;
                let heat = self.fire[(y + 1) * width + from] as f32 - self.rng.range(0.0, 2.0 * loss);
                self.fire[y * width + x] = heat.max(0.0) as u8;
            }
        }
    }

    pub fn paint(&self, pixels: &mut [u8]) {
        pixels.fill(0);
        let mut picture = Picture { pixels, width: SIZE[0], corner: CORNER };
        for (i, &heat) in self.fire.iter().enumerate().filter(|(_, heat)| **heat > 34) {
            let color = EMBERS[((heat as usize - 34) * EMBERS.len() / 222).min(EMBERS.len() - 1)];
            let (x, y) = ((HEARTH[0] - CORNER[0]) as usize + i % FIRE[0] * 2, (HEARTH[1] - CORNER[1]) as usize + i / FIRE[0] * 2);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                picture.dot((x + dx) as i32, (y + dy) as i32, color, 1.0);
            }
        }
        self.paint_drum(&mut picture);
        self.paint_needle(&mut picture);
        for bean in &self.beans {
            self.paint_bean(&mut picture, bean);
        }
    }

    fn paint_drum(&self, picture: &mut Picture) {
        let reach = (RADIUS + WALL) as i32 + 1;
        let glow = ((self.air - 110.0) / 150.0).clamp(0.0, 1.0);
        for y in -reach..=reach {
            for x in -reach..=reach {
                let from = [x as f32, y as f32];
                let far = from[0].hypot(from[1]);
                if far > RADIUS + WALL {
                    continue;
                }
                let place = if far > RADIUS - VANE { from[1].atan2(from[0]) } else { 0.0 };
                if far > RADIUS && self.open.is_some() && (DOOR.0..DOOR.1).contains(&place) {
                    continue;
                }
                let ring = (place - self.angle).rem_euclid(TAU);
                let vane = (ring / TAU * VANES as f32).round() * TAU / VANES as f32;
                let beside = ((ring - vane) * far).abs();
                let color = if far > RADIUS {
                    let light = 0.5 - 0.5 * (x as f32 * 0.6 + y as f32 * 0.8) / far;
                    let iron = blend([0x33, 0x2f, 0x40], [0x8a, 0x86, 0x9a], light);
                    let rivet = (ring / TAU * 20.0).fract();
                    let iron = match far - RADIUS {
                        d if !(0.9..WALL - 1.0).contains(&d) => [0x1c, 0x16, 0x22],
                        d if (2.4..5.0).contains(&d) && (0.42..0.55).contains(&rivet) => blend(iron, [0xe8, 0xd8, 0xc8], 0.5),
                        _ => iron,
                    };
                    let hot = ((self.iron[self.sector(from)] - 185.0) / 95.0).clamp(0.0, 1.0);
                    let red = blend([0xb8, 0x30, 0x20], [0xff, 0xb0, 0x40], (hot - 0.6) * 2.5);
                    if far - RADIUS > WALL - 1.0 { iron } else { blend(iron, red, hot * 0.9) }
                } else if far > RADIUS - VANE && beside < 2.6 {
                    if beside > 1.6 || far < RADIUS - VANE + 1.0 { [0x1c, 0x16, 0x22] } else { [0x7a, 0x74, 0x88] }
                } else {
                    // The back wall catches the light of the fire from below.
                    let low = (y as f32 / RADIUS + 1.0) * 0.5;
                    let checker = ((x + y) & 1) as f32 * 0.03;
                    let step = (((low * 0.5 + glow * 0.6 + checker) * 8.0).floor() / 8.0).min(1.0);
                    let back = blend([0x20, 0x14, 0x1c], [0x74, 0x30, 0x20], step);
                    if (far / 13.0).fract() < 0.07 { blend(back, [0x10, 0x0a, 0x10], 0.4) } else { back }
                };
                picture.dot((DRUM[0] - CORNER[0]) as i32 + x, (DRUM[1] - CORNER[1]) as i32 + y, color, 1.0);
            }
        }
    }

    fn paint_bean(&self, picture: &mut Picture, bean: &Grain) {
        let (sin, cos) = bean.turn.sin_cos();
        let base = bean.color();
        let burnt = bean.burn > SCORCHED;
        let (long, wide) = (bean.radius() + 0.9, bean.radius() * 0.76);
        picture.stamp(bean.at, 7, 1.0, |x, y| {
            let (u, v) = (x * cos + y * sin, y * cos - x * sin);
            let q = (u / long).powi(2) + (v / wide).powi(2);
            let edge = (u / (long - 1.0)).powi(2) + (v / (wide - 1.0)).powi(2);
            Some(match q {
                q if q > 1.0 => return None,
                _ if edge > 1.0 => blend(base, [0x12, 0x08, 0x10], 0.62),
                _ if burnt && (u * 1.3 + v).sin() > 0.1 && u > -1.5 => [0x18, 0x10, 0x12],
                _ if (v - (u * 0.7).sin() * 0.6).abs() < 0.55 => blend(base, [0x20, 0x10, 0x10], 0.45),
                _ if x < 0.0 && y < -0.5 => blend(base, [0xff, 0xec, 0xc0], 0.34),
                _ if y > 1.0 => blend(base, [0x20, 0x10, 0x18], 0.2),
                _ => base,
            })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    /// Roasts until the batch has the colour of `level`, with a little look ahead for the breath in the tray.
    fn run(level: RoastLevel, seed: u64, bulk: f32, speed: f32, mut flame: impl FnMut(&Roast) -> bool) -> Roast {
        let mut roast = Roast::new(seed, bulk, bulk > 0.0);
        let ahead = if bulk > 0.0 { 0.05 } else { 0.1 };
        while !roast.is_done() {
            if roast.done() > target(level) - ahead {
                roast.drop_beans();
            }
            let bellows = flame(&roast);
            roast.advance(FRAME, bellows, speed);
            assert!(roast.time < 120.0);
        }
        roast
    }

    fn steady(roast: &Roast) -> bool {
        roast.air < 200.0
    }

    #[test]
    fn every_level_can_be_reached_with_care() {
        for level in RoastLevel::ALL {
            for (bulk, seed) in [(0.0, 4), (1.0, 4), (0.0, 5), (1.0, 5), (0.0, 6), (1.0, 6)] {
                let roast = run(level, seed, bulk, 0.26, steady);
                assert_eq!(roast.level(), level);
                assert!(roast.score() > if bulk > 0.0 { 0.88 } else { 0.68 }, "{level:?}: {}", roast.score());
                assert!((20.0..50.0).contains(&roast.time), "{level:?} takes {} s", roast.time);
            }
        }
    }

    #[test]
    fn a_wrong_drum_or_a_wild_fire_costs_quality() {
        for (speed, wild) in [(0.05, false), (0.6, false), (0.26, true)] {
            let roast = run(RoastLevel::Medium, 4, 0.0, speed, |r| wild || steady(r));
            assert!(roast.score() < 0.65 && roast.scorched() > 0.2, "{speed} {wild}: {}", roast.score());
        }
    }

    #[test]
    fn a_heavy_drum_forgives_a_slow_hand() {
        let scorched = |heavy| run(RoastLevel::Medium, 4, heavy, 0.13, steady).scorched();
        assert!(scorched(1.0) < scorched(0.0) * 0.6, "{} {}", scorched(1.0), scorched(0.0));
    }

    #[test]
    fn beans_stay_in_the_drum_until_the_door_opens() {
        let mut roast = Roast::new(8, 0.0, false);
        for i in 0..60 * 30 {
            roast.advance(FRAME, false, if i % 400 < 200 { 0.6 } else { 0.04 });
            assert!(roast.beans.iter().all(|b| (b.at[0] - DRUM[0]).hypot(b.at[1] - DRUM[1]) < RADIUS));
        }
        roast.drop_beans();
        while !roast.is_done() {
            roast.advance(FRAME, false, 0.2);
        }
        let landed = roast.beans.iter().filter(|b| b.at[0] > TRAY.left).count();
        assert!(landed > BEANS * 9 / 10, "{landed}");
    }

    #[test]
    #[ignore = "prints how long a frame takes"]
    fn cost() {
        let mut roast = Roast::new(5, 0.0, false);
        let mut pixels = vec![0; SIZE[0] * SIZE[1] * 4];
        let (mut turn, mut paint) = (0.0f32, 0.0f32);
        for i in 0..60 * 30 {
            let start = std::time::Instant::now();
            roast.advance(FRAME, i % 60 < 25, 0.25);
            turn += start.elapsed().as_secs_f32();
            let start = std::time::Instant::now();
            roast.paint(&mut pixels);
            paint += start.elapsed().as_secs_f32();
        }
        println!("{:.2} ms to turn and {:.2} ms to paint a frame", turn / 1.8, paint / 1.8);
    }
}
