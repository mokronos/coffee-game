//! Roasting: beans tumble in a turning drum over a fire. Temperatures are in °C, and a second is about twenty real ones.
//! Every bean takes up heat from the wall, the air and its neighbours. Its water has to boil away first. The steam
//! builds up pressure until the bean bursts with a crack, and later the gas of the browning breaks it a second time.
//! The fire burns the wood that lies in it, and the drum gets soft and melts if it is made of the wrong metal.
//! Places are pixels of the 480 by 270 picture.

use std::f32::consts::{PI, TAU};

use crate::{
    beans::RoastLevel,
    material::Material,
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
const SCORCHING: f32 = 318.0;
/// Browner than this is charcoal.
const COAL: f32 = 1.25;
/// The dry weight of a bean is 1, and this is the water in it.
const WATER: f32 = 0.11;
/// By how much boiling away its own weight in water cools a bean.
const LATENT: f32 = 1400.0;
/// The share of a bean that gets hot at once.
const SKIN: f32 = 0.25;
/// Beans catch fire at this heat.
const KINDLES: f32 = 262.0;
/// Pieces of fuel that fit under the drum.
pub const HEARTH_ROOM: usize = 5;
const ZONE: f32 = 0.055;

pub fn target(level: RoastLevel) -> f32 {
    match level {
        RoastLevel::Light => 0.46,
        RoastLevel::Medium => 0.68,
        RoastLevel::Dark => 0.9,
    }
}

/// The pressure of steam in bar.
fn pressure(heat: f32) -> f32 {
    10f32.powf(5.115 - 1687.0 / (heat + 230.0))
}

/// How fast a bean gets brown. Twice as fast with every 22 degrees.
fn browning(heat: f32) -> f32 {
    0.036 * 2f32.powf((heat - 205.0) / 22.0)
}

#[derive(Clone, Copy)]
pub struct Grain {
    pub at: [f32; 2],
    before: [f32; 2],
    speed: [f32; 2],
    turn: f32,
    skin: f32,
    pub core: f32,
    pub water: f32,
    /// Bar of steam that its walls stand.
    strength: f32,
    /// What the browning sets free and has not leaked out yet.
    gas: f32,
    cracked: bool,
    split: bool,
    /// How brown it is, from 0 for green to 1 for almost burnt.
    pub done: f32,
    burn: f32,
    touch: f32,
    out: bool,
    /// Fell into the fire.
    lost: bool,
}

/// Something in the hearth.
#[derive(Clone, Copy, Debug)]
pub struct Log {
    pub what: Material,
    /// Brushwood from the yard lies under the drum already.
    twigs: bool,
    pub left: f32,
    pub wet: f32,
    breaks: f32,
}

/// Light skins that come off when beans crack.
#[derive(Clone, Copy)]
struct Flake {
    at: [f32; 2],
    speed: [f32; 2],
    left: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum News {
    FirstCrack([f32; 2]),
    SecondCrack([f32; 2]),
    LogFell,
    BeltSlips,
    DrumGlows,
    /// The drum has a hole here, and everything falls into the fire.
    DrumMelts([f32; 2]),
}

/// What the drum is like: how well it spreads the heat, from 0 for thin sheet, and where it gets soft and melts.
#[derive(Clone, Copy)]
pub struct Sheet {
    pub bulk: f32,
    pub limits: (f32, f32),
}

pub struct Roast {
    pub beans: Vec<Grain>,
    pub logs: Vec<Log>,
    flakes: Vec<Flake>,
    /// How well the fire burns, from 0 to a little more than 1.
    pub flame: f32,
    pub air: f32,
    /// Turns per second, against the clock.
    pub speed: f32,
    pub angle: f32,
    wall: [f32; SECTORS],
    /// How far every piece of the wall bulges, in pixels.
    bulge: [f32; SECTORS],
    pub time: f32,
    pub open: Option<f32>,
    /// Seconds since the drum melted through.
    pub ruined: Option<f32>,
    pub news: Vec<News>,
    surge: f32,
    /// Seconds for which the belt will still slip.
    slip: f32,
    rng: Rng,
    sheet: Sheet,
    tray: bool,
    owed: f32,
    fire: Vec<u8>,
    /// Pieces of fuel that have burned down.
    ash: u32,
}

/// How hot a fire of it gets, and for how many seconds of full flame a piece lasts.
fn fuel(what: Material) -> (f32, f32) {
    match what {
        Material::Charcoal => (1.2, 26.0),
        Material::Ironbark => (1.5, 24.0),
        Material::Moonwood => (3.2, 20.0),
        _ => (1.0, 15.0),
    }
}

/// How much a drum may bulge before it tears.
const TEARS: f32 = 9.0;

impl Roast {
    pub fn new(seed: u64, sheet: Sheet, cooling_tray: bool) -> Self {
        let mut rng = Rng::new(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let beans = (0..BEANS)
            .map(|i| {
                let at = [DRUM[0] - 42.0 + (i % 9) as f32 * 10.5 + rng.range(-1.0, 1.0), DRUM[1] + 50.0 - (i / 9) as f32 * 10.0];
                let water = WATER * rng.range(0.9, 1.1);
                Grain {
                    at, before: at, speed: [0.0; 2], turn: rng.range(0.0, TAU), skin: 60.0, core: 60.0, water, strength: rng.range(12.0, 16.5), gas: 0.0,
                    cracked: false, split: false, done: 0.0, burn: 0.0, touch: 0.0, out: false, lost: false,
                }
            })
            .collect();
        let mut roast = Self {
            beans, logs: Vec::new(), flakes: Vec::new(), flame: 0.3, air: 130.0, speed: 0.1, angle: 0.0, wall: [160.0; SECTORS], bulge: [0.0; SECTORS], time: 0.0,
            open: None, ruined: None, news: Vec::new(), surge: 0.0, slip: 0.0, rng, sheet, tray: cooling_tray, owed: 0.0, fire: vec![0; FIRE[0] * FIRE[1]], ash: 0,
        };
        for _ in 0..2 {
            roast.lay(Material::Wood);
            let twigs = roast.logs.last_mut().expect("the hearth is empty at first");
            (twigs.twigs, twigs.wet) = (true, 0.0);
        }
        (0..90).for_each(|_| roast.tumble());
        roast
    }

    pub fn has_room(&self) -> bool {
        self.logs.len() < HEARTH_ROOM
    }

    /// Puts a piece of fuel under the drum. Wood that lay outside may be damp.
    pub fn lay(&mut self, what: Material) -> &Log {
        let wet = if what.is_wood() && self.rng.unit() < 0.35 { self.rng.range(0.55, 0.9) } else { self.rng.range(0.0, 0.15) };
        let breaks = if what.is_wood() { self.rng.range(0.35, 0.6) } else { 0.0 };
        self.logs.push(Log { what, twigs: false, left: 1.0, wet, breaks });
        self.logs.last().expect("a log was just added")
    }

    /// Pieces that burned down, and those that can be raked out as charcoal.
    pub fn leftovers(&self) -> (u32, u32) {
        (self.ash, self.logs.iter().filter(|l| !l.twigs && l.left > 0.3).count() as u32)
    }

    pub fn advance(&mut self, dt: f32, bellows: bool, speed: f32) {
        self.news.clear();
        self.owed = (self.owed + dt).min(3.0 * STEP);
        while self.owed >= STEP {
            self.owed -= STEP;
            self.time += STEP;
            let wanted = if self.open.is_some() { speed.clamp(0.18, 0.26) } else { speed.clamp(CRANK.0, CRANK.1) };
            // The belt only holds on if nobody tears at it.
            if (wanted - self.speed).abs() > 0.2 && self.slip <= 0.0 && self.open.is_none() {
                self.slip = 1.6;
                self.news.push(News::BeltSlips);
            }
            self.slip = (self.slip - STEP).max(0.0);
            self.speed += (wanted - self.speed) * if self.slip > 0.0 { 0.9 } else { 3.0 } * STEP;
            self.burn(bellows);
            self.heat_wall();
            self.tumble();
            self.cook();
            self.blow_chaff();
            for time in [&mut self.open, &mut self.ruined].into_iter().flatten() {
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
        self.ruined.is_some_and(|time| time > 4.0) || self.open.is_some_and(|time| time > 6.0 || time > 2.2 && self.beans.iter().all(|b| b.out && b.core < 120.0))
    }

    /// Every piece burns from its surface, faster with more air. Damp ones hiss, and thin ones break.
    fn burn(&mut self, bellows: bool) {
        let shut = self.open.is_some();
        let surface = |log: &Log| log.left.powf(0.67);
        let whole: f32 = self.logs.iter().map(surface).sum::<f32>().max(0.01);
        let damp = self.logs.iter().map(|l| l.wet * surface(l)).sum::<f32>() / whole;
        let supply = (0.75 * whole).min(1.1) * (1.0 - 0.75 * damp);
        self.surge = (self.surge - STEP / 2.2).max(0.0);
        let draught = if shut { 0.1 } else if bellows { 1.0 } else { 0.14 };
        let wanted = supply * (draught + 0.45 * self.surge);
        self.flame = (self.flame + (wanted - self.flame) * if wanted > self.flame { 1.5 } else { 0.9 } * STEP).clamp(0.0, 1.2);
        for log in &mut self.logs {
            let share = surface(log) / whole;
            log.wet = (log.wet - (0.03 + 0.14 * self.flame) * STEP).max(0.0);
            let before = log.left;
            log.left -= self.flame * share * (1.0 - log.wet) / fuel(log.what).1 * STEP;
            if before > log.breaks && log.left <= log.breaks && !shut {
                self.surge = 1.0;
                self.news.push(News::LogFell);
            }
        }
        let burned = self.logs.iter().filter(|l| l.left < 0.05);
        self.ash += burned.clone().filter(|l| !l.twigs).count() as u32;
        if burned.count() > 0 {
            self.logs.retain(|l| l.left >= 0.05);
        }
        self.air += (88.0 + 225.0 * self.power() - self.air) * 0.28 * STEP;
    }

    /// Flame and fuel together.
    pub fn power(&self) -> f32 {
        let whole: f32 = self.logs.iter().map(|l| l.left).sum::<f32>().max(0.01);
        self.flame * self.logs.iter().map(|l| l.left * fuel(l.what).0).sum::<f32>() / whole
    }

    fn heat_wall(&mut self) {
        let bulk = self.sheet.bulk.min(1.5);
        let (mass, share) = (1.0 - 0.45 * bulk, 0.5 + 1.1 * bulk);
        let (power, before) = (self.power(), self.wall);
        let (soft, melts) = self.sheet.limits;
        for i in 0..SECTORS {
            let place = (i as f32 + 0.5) / SECTORS as f32 * TAU + self.angle;
            let below = ((place - PI / 2.0).cos() * 1.6 - 0.6).max(0.0);
            let beside = before[(i + 1) % SECTORS] + before[(i + SECTORS - 1) % SECTORS] - 2.0 * before[i];
            self.wall[i] += (below * power * 135.0 * mass + (self.air - before[i]) * 0.4 * mass + beside * share) * STEP;
            // Melting takes up all further heat.
            let hot = (self.wall[i] - soft) / (melts - soft);
            self.wall[i] = self.wall[i].min(melts + 1.0);
            if hot > 0.0 && self.ruined.is_none() {
                let before = self.bulge.iter().copied().fold(0.0, f32::max);
                self.bulge[i] += hot * hot * if hot >= 1.0 { 5.0 } else { 0.5 } * STEP;
                if before < 0.6 && self.bulge[i] >= 0.6 {
                    self.news.push(News::DrumGlows);
                }
                if self.bulge[i] > TEARS {
                    self.ruined = Some(0.0);
                    self.news.push(News::DrumMelts([0, 1].map(|k| DRUM[k] + [place.cos(), place.sin()][k] * RADIUS)));
                }
            }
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
        let (angle, open, bulge, ruined) = (self.angle, self.open.is_some(), self.bulge, self.ruined.is_some());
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
                    let shared = (a.skin - b.skin) * 1.1 * STEP;
                    self.beans[i].skin -= shared;
                    self.beans[j].skin += shared;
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
                match () {
                    _ if bean.lost => bean.at = [bean.at[0].clamp(DRUM[0] - HEARTH_HALF, DRUM[0] + HEARTH_HALF), bean.at[1].min(EMBER_BED)],
                    _ if bean.out => bean.leave(),
                    _ => bean.stay(angle, turn, open, &bulge, ruined),
                }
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
            let wall = self.wall[self.sector([bean.at[0] - DRUM[0], bean.at[1] - DRUM[1]])];
            let bean = &mut self.beans[i];
            if bean.lost {
                bean.done = (bean.done + 0.7 * STEP).min(1.4);
                continue;
            }
            let gain = if bean.out {
                (25.0 - bean.skin) * if self.tray { 3.2 } else { 0.5 }
            } else {
                // What spins fast is pressed against the wall.
                let press = (bean.speed[0].powi(2) + bean.speed[1].powi(2)) / (RADIUS * GRAVITY);
                let press = (press - 0.6).clamp(0.0, 3.0);
                bean.burn += ((wall + 22.0 * press - SCORCHING) / 45.0).clamp(0.0, 1.5) * bean.touch * STEP;
                (self.air - bean.skin) * 0.21 + (wall - bean.skin) * bean.touch * (0.05 + 0.2 * press)
            };
            let inwards = (bean.skin - bean.core) * 0.9;
            let boiled = bean.water * (0.0009 * (bean.core - 75.0).max(0.0)) * STEP;
            bean.water -= boiled;
            let rate = browning(bean.core).min(0.4) * if bean.core > KINDLES { 3.0 } else { 1.0 };
            let browned = rate * STEP;
            bean.skin += (gain - inwards) / SKIN * STEP;
            bean.core += (inwards * STEP - boiled * LATENT + browned * 14.0) / (1.0 - SKIN);
            bean.done = (bean.done + browned).min(1.4);
            bean.gas = (bean.gas + browned * (1.0 - 0.02 * STEP)).max(0.0) * (1.0 - 0.012 * STEP);
            let steam = pressure(bean.core) * (bean.water / 0.015).min(1.0);
            let bursts = !bean.cracked && steam > bean.strength;
            let splits = !bean.split && bean.cracked && bean.gas * (0.6 + bean.done) > 0.105 * (bean.strength - 3.0);
            if !bursts && !splits {
                continue;
            }
            let force = if bursts { steam / 14.0 } else { 0.6 };
            if bursts {
                bean.cracked = true;
                bean.water *= 0.35;
                bean.core -= 5.0;
            }
            bean.split |= splits;
            let way = self.rng.range(0.0, TAU);
            bean.speed = [bean.speed[0] + way.cos() * 85.0 * force, bean.speed[1] + way.sin() * 60.0 * force - 55.0 * force];
            bean.turn += self.rng.range(-1.5, 1.5);
            let at = bean.at;
            self.news.push(if splits { News::SecondCrack(at) } else { News::FirstCrack(at) });
            for _ in 0..if bursts { 2 } else { 1 } {
                let speed = [self.rng.range(-30.0, 30.0), self.rng.range(-50.0, 10.0)];
                self.flakes.push(Flake { at, speed, left: self.rng.range(2.0, 4.5) });
            }
        }
    }

    /// The hot air carries the chaff around until it finds its way out.
    fn blow_chaff(&mut self) {
        let (updraught, turn) = (30.0 + 90.0 * self.flame, self.speed * TAU);
        for flake in &mut self.flakes {
            let from = [flake.at[0] - DRUM[0], flake.at[1] - DRUM[1]];
            let wanted = [from[1] * turn * 0.8 - from[0] * 0.5, -from[0] * turn * 0.8 - updraught * (1.0 - (from[0] / RADIUS).powi(2))];
            for k in [0, 1] {
                flake.speed[k] += (wanted[k] - flake.speed[k]) * 2.5 * STEP;
                flake.at[k] += flake.speed[k] * STEP;
            }
            let from = [flake.at[0] - DRUM[0], flake.at[1] - DRUM[1]];
            let far = from[0].hypot(from[1]);
            if far > RADIUS - 2.0 {
                flake.at = [0, 1].map(|k| DRUM[k] + from[k] / far * (RADIUS - 2.0));
            }
            flake.left -= STEP;
        }
        self.flakes.retain(|f| f.left > 0.0);
    }

    /// How far those beans are that are not charcoal, from 0 for green to 1 for almost burnt.
    pub fn done(&self) -> f32 {
        let (sum, count) = self.beans.iter().filter(|b| b.done < COAL).fold((0.0, 0), |(sum, n), b| (sum + b.done, n + 1));
        if count == 0 { 1.4 } else { sum / count as f32 }
    }

    /// The share of beans that turned to charcoal.
    pub fn burnt(&self) -> f32 {
        self.beans.iter().filter(|b| b.done >= COAL).count() as f32 / BEANS as f32
    }

    /// The share of beans that dried out before the steam could crack them.
    pub fn flat(&self) -> f32 {
        self.beans.iter().filter(|b| !b.cracked).count() as f32 / BEANS as f32
    }

    pub fn water(&self) -> f32 {
        self.beans.iter().map(|b| b.water).sum::<f32>() / BEANS as f32
    }

    /// How differently the beans turned out.
    pub fn unevenness(&self) -> f32 {
        let mean = self.beans.iter().map(|b| b.done).sum::<f32>() / BEANS as f32;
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
        let uneven = (self.unevenness() - 0.06).max(0.0);
        (1.0 - miss * 3.5 - uneven * 4.0 - self.scorched() * 0.9 - self.burnt() * 0.8 - self.flat() * 0.5).clamp(0.1, 1.0)
    }
}

const SCORCHED: f32 = 0.5;
/// Where things come to lie that fall into the fire.
const EMBER_BED: f32 = 240.0;
const HEARTH_HALF: f32 = 62.0;

impl Grain {
    /// Beans shrink a little while they dry, and swell when they crack.
    fn radius(&self) -> f32 {
        4.3 + 2.0 * self.water + if self.cracked { 0.6 } else { 0.0 } + if self.split { 0.25 } else { 0.0 }
    }

    fn stay(&mut self, angle: f32, turn: f32, open: bool, bulge: &[f32; SECTORS], ruined: bool) {
        let from = [self.at[0] - DRUM[0], self.at[1] - DRUM[1]];
        let far = from[0].hypot(from[1]);
        let radius = self.radius();
        let place = from[1].atan2(from[0]);
        if open && (DOOR.0..DOOR.1).contains(&place) {
            self.out = far > RADIUS + 4.0;
            return;
        }
        let bulge = bulge[(((place - angle).rem_euclid(TAU) / TAU * SECTORS as f32) as usize).min(SECTORS - 1)];
        if ruined && bulge > TEARS * 0.6 {
            self.lost = far > RADIUS + 5.0;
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
        let deep = far + radius - RADIUS - bulge.min(6.0);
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
        let angle = (-135.0 + 270.0 * (self.air / 300.0).min(1.05)).to_radians();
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
        self.paint_logs(&mut picture);
        self.paint_drum(&mut picture);
        self.paint_needle(&mut picture);
        for bean in &self.beans {
            self.paint_bean(&mut picture, bean);
        }
        for flake in &self.flakes {
            let color = blend([0xf0, 0xd8, 0xa0], [0xa8, 0x70, 0x40], (flake.at[0] * 0.37).sin().abs());
            let at = [(flake.at[0] - CORNER[0]) as i32, (flake.at[1] - CORNER[1]) as i32];
            picture.dot(at[0], at[1], color, (flake.left * 2.0).min(0.9));
            picture.dot(at[0] + 1, at[1], color, (flake.left * 2.0).min(0.6));
        }
    }

    /// What lies in the hearth, thinner and blacker the longer it burns.
    fn paint_logs(&self, picture: &mut Picture) {
        for (i, log) in self.logs.iter().enumerate() {
            let (row, x) = (i / 3, 192.0 + (i % 3) as f32 * 44.0 + if i > 2 { 22.0 } else { 0.0 });
            let half = if log.what == Material::Charcoal { 10.0 } else { 19.0 };
            let thick = 2.0 + 3.0 * log.left.max(0.0);
            let y = HEARTH[1] + 57.0 - thick - row as f32 * 7.0;
            let bark = match log.what {
                Material::Ironbark => [0x4a, 0x3a, 0x44],
                Material::Moonwood => [0xb8, 0xc8, 0xe0],
                Material::Charcoal => [0x2a, 0x26, 0x2e],
                _ => [0x8a, 0x58, 0x38],
            };
            let char = blend(bark, [0x1c, 0x14, 0x18], (1.0 - log.left) * 1.6);
            for dy in -(thick as i32)..=thick as i32 {
                for dx in -(half as i32)..=half as i32 {
                    let glow = ((dx as f32 * 0.9 + i as f32 * 2.0).sin() * (dy as f32 * 1.3 + self.time).cos()).max(0.0) * self.flame * (1.2 - log.left);
                    let lit = if dy < 0 { 0.18 } else { 0.0 };
                    let color = blend(blend(char, [0xff, 0xe0, 0xb0], lit), [0xff, 0x8a, 0x28], glow * 1.4);
                    let color = if log.wet > 0.35 { blend(color, [0x40, 0x60, 0x70], 0.35) } else { color };
                    let edge = dx.abs() as f32 > half - 1.0 || dy.abs() as f32 > thick - 1.0;
                    picture.dot((x - CORNER[0]) as i32 + dx, (y - CORNER[1]) as i32 + dy, if edge { [0x1c, 0x14, 0x18] } else { color }, 1.0);
                }
            }
        }
    }

    fn paint_drum(&self, picture: &mut Picture) {
        let reach = (RADIUS + WALL + TEARS) as i32 + 1;
        let glow = ((self.air - 110.0) / 150.0).clamp(0.0, 1.0);
        for y in -reach..=reach {
            for x in -reach..=reach {
                let from = [x as f32, y as f32];
                let real = from[0].hypot(from[1]);
                if real > RADIUS + WALL + TEARS {
                    continue;
                }
                let place = if real > RADIUS - VANE { from[1].atan2(from[0]) } else { 0.0 };
                let bulge = if real > RADIUS - VANE { self.bulge[self.sector(from)] } else { 0.0 };
                if real > RADIUS && self.ruined.is_some() && bulge > TEARS * 0.6 {
                    continue;
                }
                let far = if real > RADIUS { (real - bulge).max(RADIUS + 0.1) } else { real };
                if far > RADIUS + WALL {
                    continue;
                }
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
                    let wall = self.wall[self.sector(from)];
                    let hot = ((wall - 215.0) / 95.0).clamp(0.0, 1.0);
                    let soft = ((wall - self.sheet.limits.0) / (self.sheet.limits.1 - self.sheet.limits.0)).clamp(0.0, 1.0);
                    let red = blend([0xb8, 0x30, 0x20], [0xff, 0xb0, 0x40], (hot - 0.6) * 2.5);
                    let red = blend(red, [0xff, 0xf8, 0xd8], soft);
                    if far - RADIUS > WALL - 1.0 && soft < 0.3 { iron } else { blend(iron, red, hot * 0.9) }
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
        // Oil comes to the surface of dark beans.
        let shine = 0.34 + ((bean.done - 0.75) * 1.6).clamp(0.0, 0.3);
        let (long, wide) = (bean.radius() + 0.9, bean.radius() * 0.76);
        picture.stamp(bean.at, 7, 1.0, |x, y| {
            let (u, v) = (x * cos + y * sin, y * cos - x * sin);
            let q = (u / long).powi(2) + (v / wide).powi(2);
            let edge = (u / (long - 1.0)).powi(2) + (v / (wide - 1.0)).powi(2);
            Some(match q {
                q if q > 1.0 => return None,
                _ if edge > 1.0 => blend(base, [0x12, 0x08, 0x10], 0.62),
                _ if burnt && (u * 1.3 + v).sin() > 0.1 && u > -1.5 => [0x18, 0x10, 0x12],
                _ if (v - (u * 0.7).sin() * 0.6).abs() < if bean.cracked { 0.8 } else { 0.45 } => blend(base, [0x20, 0x10, 0x10], 0.45),
                _ if x < 0.0 && y < -0.5 => blend(base, [0xff, 0xec, 0xc0], shine),
                _ if y > 1.0 => blend(base, [0x20, 0x10, 0x18], 0.2),
                _ => base,
            })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gear::limits;

    const FRAME: f32 = 1.0 / 60.0;

    fn sheet(bulk: f32) -> Sheet {
        Sheet { bulk, limits: limits(None) }
    }

    /// Roasts until the batch has the colour of `level`, with a little look ahead for the breath in the tray.
    fn run(level: RoastLevel, seed: u64, bulk: f32, speed: f32, mut flame: impl FnMut(&Roast) -> bool) -> Roast {
        let mut roast = Roast::new(seed, sheet(bulk), bulk > 0.0);
        while !roast.is_done() {
            let rate = roast.beans.iter().map(|b| browning(b.core)).sum::<f32>() / BEANS as f32;
            let ahead = rate * if bulk > 0.0 { 1.6 } else { 2.0 };
            if roast.done() > target(level) - ahead {
                roast.drop_beans();
            }
            if roast.logs.len() < 2 && roast.open.is_none() {
                roast.lay(Material::Charcoal);
            }
            let bellows = flame(&roast);
            roast.advance(FRAME, bellows, speed);
            assert!(roast.time < 120.0);
        }
        roast
    }

    fn steady(roast: &Roast) -> bool {
        roast.air < 232.0
    }

    #[test]
    fn every_level_can_be_reached_with_care() {
        for level in RoastLevel::ALL {
            for (bulk, seed) in [(0.0, 4), (1.0, 4), (0.0, 5), (1.0, 5), (0.0, 6), (1.0, 6)] {
                let roast = run(level, seed, bulk, 0.26, steady);
                assert_eq!(roast.level(), level);
                assert!(roast.score() > if bulk > 0.0 { 0.8 } else { 0.68 }, "{level:?}: {}", roast.score());
                assert!((20.0..55.0).contains(&roast.time), "{level:?} takes {} s", roast.time);
            }
        }
    }

    #[test]
    fn a_wrong_drum_or_a_wild_fire_costs_quality() {
        for (speed, wild) in [(0.05, false), (0.6, false), (0.26, true)] {
            let roast = run(RoastLevel::Medium, 4, 0.0, speed, |r| wild || steady(r));
            assert!(roast.score() < 0.65, "{speed} {wild}: {}", roast.score());
        }
    }

    #[test]
    fn a_heavy_drum_forgives_a_slow_hand() {
        let scorched = |heavy| run(RoastLevel::Medium, 4, heavy, 0.13, steady).scorched();
        assert!(scorched(1.0) < scorched(0.0) * 0.6, "{} {}", scorched(1.0), scorched(0.0));
    }

    #[test]
    fn beans_crack_while_they_still_hold_steam_and_again_when_they_are_dark() {
        let light = run(RoastLevel::Light, 4, 1.0, 0.26, steady);
        assert!(light.flat() < 0.1 && light.beans.iter().filter(|b| b.split).count() < BEANS / 10);
        let dark = run(RoastLevel::Dark, 4, 1.0, 0.26, steady);
        assert!(dark.beans.iter().filter(|b| b.split).count() > BEANS / 2);
        // Baked for ages over a small fire, they dry out and never crack.
        let mut baked = Roast::new(4, sheet(1.0), false);
        for _ in 0..60 * 100 {
            if baked.logs.len() < 2 {
                baked.lay(Material::Charcoal);
            }
            let bellows = baked.air < 178.0;
            baked.advance(FRAME, bellows, 0.26);
        }
        assert!(baked.flat() > 0.8, "{} {}", baked.flat(), baked.water());
    }

    #[test]
    fn a_fire_goes_out_without_wood() {
        let mut roast = Roast::new(4, sheet(0.0), false);
        (0..60 * 70).for_each(|_| roast.advance(FRAME, true, 0.26));
        assert!(roast.logs.is_empty() && roast.flame < 0.05 && roast.air < 130.0);
    }

    #[test]
    fn the_metal_of_the_drum_decides_which_fire_it_stands() {
        let melts = |metal: Option<crate::gear::Metal>, fuel: Material| {
            let gear = metal.map(|metal| crate::gear::Gear { metal, quality: 1.0 });
            let mut roast = Roast::new(4, Sheet { bulk: 0.4, limits: limits(gear) }, false);
            for _ in 0..60 * 90 {
                if roast.logs.len() < 3 {
                    roast.lay(fuel);
                }
                roast.advance(FRAME, true, 0.26);
            }
            roast.ruined.is_some()
        };
        use crate::gear::Metal::*;
        assert!(melts(None, Material::Charcoal) && melts(Some(Copper), Material::Moonwood));
        assert!(!melts(Some(Copper), Material::Ironbark) && !melts(Some(Iron), Material::Moonwood));
    }

    #[test]
    fn beans_stay_in_the_drum_until_the_door_opens() {
        let mut roast = Roast::new(8, sheet(0.0), false);
        for i in 0..60 * 30 {
            roast.advance(FRAME, false, if i % 400 < 200 { 0.6 } else { 0.04 });
            assert!(roast.beans.iter().all(|b| (b.at[0] - DRUM[0]).hypot(b.at[1] - DRUM[1]) < RADIUS));
        }
        roast.drop_beans();
        while !roast.is_done() {
            roast.advance(FRAME, false, 0.2);
        }
        let landed = roast.beans.iter().filter(|b| b.at[0] > TRAY.left).count();
        assert!(landed > BEANS * 8 / 10, "{landed}");
    }

    #[test]
    #[ignore = "prints how long a frame takes"]
    fn cost() {
        let mut roast = Roast::new(5, sheet(0.0), false);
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
