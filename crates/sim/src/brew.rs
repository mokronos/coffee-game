//! The tools on the coffee bench. They only follow physics; what the result is called is decided in `recipes`.

use serde::{Deserialize, Serialize};

use crate::{
    beans::{Form, RoastLevel, Variety},
    latte::Star,
    pixels::noise,
    rng::Rng,
};

/// Whatever is brewed: ground beans, or whole cherries.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Charge {
    pub variety: Variety,
    pub form: Form,
    pub quality: f32,
    /// 0 is dust, 1 is coarse grit.
    pub size: f32,
    pub spoons: f32,
    /// 1 if every grain has the same size, less with dust among them.
    #[serde(default = "all_even")]
    pub even: f32,
}

fn all_even() -> f32 {
    1.0
}

impl Charge {
    /// How flawless the beans and the grounds are together.
    pub fn purity(&self) -> f32 {
        self.quality * self.even
    }

    pub fn is_fruit(&self) -> bool {
        matches!(self.form, Form::Cherry | Form::Unripe)
    }

    pub fn roast(&self) -> RoastLevel {
        if let Form::Roasted(level) = self.form { level } else { RoastLevel::Light }
    }
}

pub const NOTCHES: u8 = 9;
pub const JAR_SPOONS: f32 = 5.0;
const SPOONS_PER_SECOND: f32 = 0.95;

impl Charge {
    /// Grinds a bit more into the jar. What was ground before stays as it is.
    pub fn grind(&mut self, dt: f32, notch: u8) {
        let more = (SPOONS_PER_SECOND * dt).min(JAR_SPOONS - self.spoons);
        let size = notch as f32 / (NOTCHES - 1) as f32;
        self.size = if self.spoons + more > 0.0 { (self.size * self.spoons + size * more) / (self.spoons + more) } else { size };
        self.spoons += more;
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Brewer {
    Machine,
    Pot,
    Filter,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extra {
    Sugar,
    Cinnamon,
    SweetMilk,
    Ice,
    Berry,
    Flower,
    Glowcap,
    Water,
}

impl Extra {
    pub const ALL: [Self; 8] = [Self::Sugar, Self::Cinnamon, Self::SweetMilk, Self::Ice, Self::Berry, Self::Flower, Self::Glowcap, Self::Water];
    pub const MOST: u8 = 4;

    pub fn id(self) -> &'static str {
        ["sugar", "cinnamon", "sweet_milk", "ice", "berry", "flower", "glowcap", "water"][self as usize]
    }

    pub fn name(self) -> &'static str {
        ["Sugar", "Cinnamon", "Sweet milk", "Ice", "Berries", "Wildflowers", "Glowcap", "Hot water"][self as usize]
    }

    fn volume(self) -> f32 {
        [0.0, 0.0, 18.0, 12.0, 6.0, 0.0, 0.0, 45.0][self as usize]
    }
}

pub type Extras = [u8; Extra::ALL.len()];

/// Coffee as it leaves a tool.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Brewed {
    pub charge: Charge,
    pub brewer: Brewer,
    pub ml: f32,
    /// How steady the hands were, from 0 to 1.
    pub care: f32,
    pub rises: u8,
    /// Seconds of boiling, and of being hot without boiling.
    pub boiled: f32,
    pub steeped: f32,
    pub extras: Extras,
}

fn band(value: f32, lo: f32, hi: f32, slack: f32) -> f32 {
    let off = (lo - value).max(value - hi).max(0.0);
    (1.0 - off / slack).max(0.0)
}

// --- lever machine ---------------------------------------------------------

pub const GLASS: f32 = 90.0;
pub const MOST_BAR: f32 = 12.0;
pub const GREEN_BAR: (f32, f32) = (8.0, 10.0);

/// How much looser the coffee is once a whole glass has run through.
const WASHED_OUT: f32 = 0.22;

pub struct Lever {
    pub charge: Charge,
    pub bar: f32,
    pub ml: f32,
    pub tilt: f32,
    pub tamped: Option<f32>,
    sway: f32,
    pace: f32,
    steady: f32,
    /// Seconds of pressure left in the boiler.
    pub steam: f32,
    /// Seconds until the water finds the next way around the coffee.
    calm: f32,
    rng: Rng,
}

impl Lever {
    pub fn new(charge: Charge, steam: f32, rng: &mut Rng) -> Self {
        let mut rng = Rng::new((rng.unit() * 1e6) as u64);
        Self { charge, bar: 0.0, ml: 0.0, tilt: 1.0, tamped: None, sway: 0.0, pace: rng.range(2.2, 3.6), steady: 0.0, steam, calm: rng.range(1.0, 3.0), rng }
    }

    /// How hard the coffee holds the water back. 1 is a well filled basket of fine coffee.
    /// It gives way while the water washes it out.
    pub fn resistance(&self) -> f32 {
        ((0.22 - self.charge.size) * 3.4).exp() * (self.charge.spoons / 2.5).max(0.1) * (1.0 - WASHED_OUT * self.ml / GLASS)
    }

    pub fn advance(&mut self, dt: f32, held: bool, pressed: bool) {
        if self.tamped.is_none() {
            self.sway += dt * self.pace;
            self.tilt = self.sway.cos();
            if pressed {
                self.tamped = Some(band(self.tilt, -0.12, 0.12, 0.9));
            }
            return;
        }
        if self.ml >= GLASS {
            self.bar = (self.bar - 14.0 * dt).max(0.0);
            return;
        }
        let hold = self.resistance();
        if self.bar > 2.0 {
            self.steam -= dt;
        }
        let boiler = (1.0 + self.steam / 2.5).clamp(0.15, 1.0);
        let reach = (MOST_BAR + 1.5) * hold.powf(0.8).min(1.15) * boiler;
        let rate = if held { 1.15 } else { 0.9 };
        self.bar += ((if held { reach } else { 0.0 }) - self.bar) * rate * dt;
        self.calm -= dt * self.bar / 9.0;
        if self.calm < 0.0 {
            self.calm = self.rng.range(1.2, 3.0);
            self.bar -= self.rng.range(4.0, 9.0) * (1.0 - self.charge.even);
        }
        self.bar = self.bar.clamp(0.0, MOST_BAR);
        let flow = 5.2 * self.bar / 9.0 / hold.max(0.12) * dt;
        let flow = flow.min(GLASS - self.ml);
        self.ml += flow;
        self.steady += flow * band(self.bar, GREEN_BAR.0, GREEN_BAR.1, 5.0);
    }

    /// Nearly nothing comes through.
    pub fn is_choked(&self) -> bool {
        self.resistance() > 1.9
    }

    pub fn finish(&self) -> Option<Brewed> {
        let care = 0.75 * self.steady / self.ml.max(1.0) + 0.25 * self.tamped?;
        (self.ml > 4.0).then_some(Brewed { charge: self.charge, brewer: Brewer::Machine, ml: self.ml, care, rises: 0, boiled: 0.0, steeped: 0.0, extras: Extras::default() })
    }
}

// --- small pot in hot sand -------------------------------------------------

pub const POT: f32 = 200.0;
const POT_POUR: f32 = 42.0;
/// Foam above this mark counts as risen, and at 1 it runs over.
pub const RISEN: f32 = 0.7;
const FOAM_HEAT: f32 = 86.0;

#[derive(Clone, Default)]
pub struct Pot {
    pub charge: Option<Charge>,
    pub extras: Extras,
    pub water: f32,
    pub heat: f32,
    pub foam: f32,
    pub rises: u8,
    pub boiled: f32,
    pub steeped: f32,
    pub spilled: u8,
    /// 0 is lifted, 1 is deep in the sand.
    pub depth: f32,
    peak: f32,
}

impl Pot {
    pub fn is_empty(&self) -> bool {
        self.charge.is_none() && self.water == 0.0 && self.extras == Extras::default()
    }

    pub fn add(&mut self, extra: Extra) -> bool {
        if extra == Extra::Water {
            let more = extra.volume().min(POT - self.water);
            self.heat = (self.heat.max(20.0) * self.water + 85.0 * more) / (self.water + more);
            self.water += more;
            return more > 1.0;
        }
        let count = &mut self.extras[extra as usize];
        let room = *count < Extra::MOST;
        *count += room as u8;
        room
    }

    pub fn fill(&mut self, dt: f32) {
        let more = (POT_POUR * dt).min(POT - self.water);
        if more > 0.0 {
            let before = self.water;
            self.water += more;
            self.heat = (self.heat.max(20.0) * before + 20.0 * more) / self.water;
        }
    }

    /// How well this pot foams. Only dust gives a thick head.
    fn head(&self) -> f32 {
        self.charge.filter(|c| !c.is_fruit()).map_or(0.0, |c| (1.1 - c.size * 1.5).clamp(0.0, 1.0) * (c.spoons * 90.0 / self.water.max(30.0)).min(1.2).powf(0.5))
    }

    /// Returns true in the moment it runs over.
    pub fn advance(&mut self, dt: f32, lowered: bool) -> bool {
        self.depth += (lowered as u8 as f32 - self.depth) * (1.0 - (-10.0 * dt).exp());
        if self.water <= 0.0 {
            return false;
        }
        self.heat = self.heat.max(20.0);
        let mass = 0.6 + self.water / 190.0;
        self.heat += (self.depth * 0.21 * (107.0 - self.heat) / mass - (1.0 - self.depth) * (self.heat - 20.0) * 0.05) * dt;
        self.heat = self.heat.min(100.0);
        if self.heat > 99.0 {
            self.boiled += dt;
        } else if self.heat > 70.0 {
            self.steeped += dt;
        }
        let head = self.head();
        let push = (self.heat - FOAM_HEAT) / 14.0;
        self.foam += if push > 0.0 && self.depth > 0.35 { push * head * 1.15 * dt * (0.55 + self.foam) } else { -0.85 * self.foam.max(0.15) * dt };
        self.foam = self.foam.max(0.0);
        self.peak = self.peak.max(self.foam);
        if self.peak > RISEN && self.foam < 0.38 {
            self.rises += 1;
            self.peak = self.foam;
        }
        if self.foam < 1.0 {
            return false;
        }
        self.foam = 0.2;
        self.peak = 0.0;
        self.spilled += 1;
        self.water *= 0.85;
        true
    }

    pub fn finish(&self) -> Option<Brewed> {
        let charge = self.charge.filter(|_| self.water > 15.0 && self.heat > 60.0)?;
        // A head that is still up when it is poured has risen as well.
        let rises = self.rises + (self.peak > RISEN) as u8;
        let care = (1.0 - 0.3 * self.spilled as f32).max(0.1);
        Some(Brewed { charge, brewer: Brewer::Pot, ml: self.water, care, rises, boiled: self.boiled, steeped: self.steeped, extras: self.extras })
    }
}

// --- cloth filter, seen from above -----------------------------------------

pub const BED: usize = 26;
const FILTER_POUR: f32 = 24.0;
pub const SERVER: f32 = 200.0;

pub struct Filter {
    pub charge: Charge,
    pub wet: Vec<f32>,
    /// How much has been washed out of the coffee at each place.
    pub spent: Vec<f32>,
    pub poured: f32,
    pub ml: f32,
}

impl Filter {
    pub fn new(charge: Charge) -> Self {
        Self { charge, wet: vec![0.0; BED * BED], spent: vec![0.0; BED * BED], poured: 0.0, ml: 0.0 }
    }

    /// Bed coordinates run from -1 to 1.
    pub fn place(i: usize) -> (f32, f32) {
        let at = |i: usize| (i as f32 + 0.5) / BED as f32 * 2.0 - 1.0;
        (at(i % BED), at(i / BED))
    }

    pub fn is_inside(i: usize) -> bool {
        let (x, y) = Self::place(i);
        x.hypot(y) < 1.0
    }

    /// Fine coffee lets water through slowly.
    pub fn drain(&self) -> f32 {
        0.22 + 1.5 * self.charge.size.powf(1.3)
    }

    /// Water standing on the coffee. Above 1 it stands high.
    pub fn pool(&self) -> f32 {
        let inside = (0..BED * BED).filter(|&i| Self::is_inside(i));
        let (sum, count) = inside.fold((0.0, 0), |(s, n), i| (s + self.wet[i], n + 1));
        sum / count as f32
    }

    pub fn advance(&mut self, dt: f32, stream: Option<(f32, f32)>) {
        let stream = stream.filter(|(x, y)| x.hypot(*y) < 1.0 && self.poured < SERVER);
        let count = (0..BED * BED).filter(|&i| Self::is_inside(i)).count() as f32;
        if stream.is_some() {
            self.poured += FILTER_POUR * dt;
        }
        let kernel = |i: usize| stream.map_or(0.0, |(px, py)| {
            let (x, y) = Self::place(i);
            (-((x - px).powi(2) + (y - py).powi(2)) / 0.08).exp()
        });
        let total: f32 = (0..BED * BED).filter(|&i| Self::is_inside(i)).map(kernel).sum::<f32>().max(1e-3);
        let old = self.wet.clone();
        let drain = self.drain();
        let mut through = 0.0;
        for i in (0..BED * BED).filter(|&i| Self::is_inside(i)) {
            let near = [i.wrapping_sub(1), i + 1, i.wrapping_sub(BED), i + BED].into_iter().filter(|&j| j < BED * BED && Self::is_inside(j));
            let (sum, n) = near.fold((0.0, 0), |(s, n), j| (s + old[j], n + 1));
            let spread = if n > 0 { (sum / n as f32 - old[i]) * 3.0 * dt } else { 0.0 };
            let lost = (old[i] * drain * dt).min(old[i]);
            // The bed holds as much water as 80 ml before it stands high.
            self.wet[i] = (old[i] + spread - lost + kernel(i) / total * FILTER_POUR * dt * count / 80.0).max(0.0);
            let dust = 1.0 - 0.7 * (1.0 - self.charge.even) * noise(i as f32 % BED as f32 * 0.7, (i / BED) as f32 * 0.7);
            self.spent[i] += old[i].min(1.4) * dt * 0.4 * dust * (1.0 - self.spent[i]);
            through += lost;
        }
        self.ml += through / count * 80.0;
    }

    /// 1 when every place gave as much as every other.
    pub fn evenness(&self) -> f32 {
        let spent: Vec<f32> = (0..BED * BED).filter(|&i| Self::is_inside(i)).map(|i| self.spent[i]).collect();
        let mean = spent.iter().sum::<f32>() / spent.len() as f32;
        if mean < 0.02 {
            return 0.0;
        }
        let spread = (spent.iter().map(|s| (s - mean).powi(2)).sum::<f32>() / spent.len() as f32).sqrt() / mean;
        (1.36 - spread * 1.3).clamp(0.0, 1.0)
    }

    /// Whatever still stands in the filter runs through while the cup is taken away.
    pub fn finish(&self) -> Option<Brewed> {
        (self.poured > 15.0).then(|| Brewed { charge: self.charge, brewer: Brewer::Filter, ml: self.poured * 0.92, care: self.evenness(), rises: 0, boiled: 0.0, steeped: 0.0, extras: Extras::default() })
    }
}

// --- milk ------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Milk {
    pub heat: f32,
    /// Share of foam, 0 to 0.9.
    pub foam: f32,
    /// How fine the bubbles are.
    pub silk: f32,
}

impl Default for Milk {
    fn default() -> Self {
        Self { heat: 5.0, foam: 0.0, silk: 0.35 }
    }
}

/// Above this milk no longer holds its bubbles, in °C.
const SCALDS: f32 = 71.0;
pub const MILK_GREEN: (f32, f32) = (58.0, 66.0);

impl Milk {
    /// At the surface the wand blows air into the milk, deeper down it spins the bubbles fine.
    pub fn steam(&mut self, dt: f32, at_surface: bool) {
        // Steam that turns to water gives its heat away, less and less the warmer the milk is.
        self.heat = (self.heat + 0.066 * (112.0 - self.heat) * dt).min(100.0);
        if self.heat > SCALDS {
            self.foam = (self.foam - 0.05 * dt).max(0.0);
            self.silk = (self.silk - 0.24 * dt).max(0.0);
        }
        if at_surface {
            self.foam = (self.foam + 0.13 * dt * if self.heat < 45.0 { 1.0 } else { 0.5 }).min(0.9);
            self.silk = (self.silk - 0.05 * dt).max(0.0);
        } else {
            self.silk = (self.silk + 0.16 * dt).min(1.0);
        }
    }

    pub fn care(&self) -> f32 {
        band(self.heat, MILK_GREEN.0, MILK_GREEN.1, 24.0) * (0.45 + 0.55 * self.silk)
    }
}

// --- pulling between two jugs ----------------------------------------------

pub struct Pull {
    /// How far apart the jugs are, 0 to 1.
    pub height: f32,
    /// Where the stream lands and where the lower jug is, -1 to 1.
    pub stream: f32,
    pub jug: f32,
    /// Left in the upper jug.
    pub left: f32,
    pub froth: f32,
    pub lost: f32,
    pub pulls: u8,
    time: f32,
    seed: f32,
}

const PULL_SECONDS: f32 = 3.0;
pub const CATCH: f32 = 0.24;

impl Pull {
    pub fn new(froth: f32, rng: &mut Rng) -> Self {
        Self { height: 0.0, stream: 0.0, jug: 0.0, left: 1.0, froth, lost: 0.0, pulls: 0, time: 0.0, seed: rng.range(0.0, 50.0) }
    }

    /// Returns whether the stream is caught, or nothing while no coffee flows.
    pub fn advance(&mut self, dt: f32, raised: bool, jug: f32) -> Option<bool> {
        self.jug = jug.clamp(-1.0, 1.0);
        self.height += (raised as u8 as f32 - self.height) * (1.0 - (-(if raised { 1.5 } else { 4.0 }) * dt).exp());
        if self.height < 0.08 {
            if self.left <= 0.0 {
                self.left = 1.0;
                self.pulls += 1;
            }
            return None;
        }
        if self.left <= 0.0 {
            return None;
        }
        self.time += dt;
        let t = self.time * 1.25 + self.seed;
        self.stream = self.height * 0.8 * (0.62 * t.sin() + 0.38 * (t * 1.73 + 1.0).sin());
        self.left -= dt / PULL_SECONDS;
        let caught = (self.stream - self.jug).abs() < CATCH;
        if caught {
            self.froth = (self.froth + self.height.powf(1.4) * 0.13 * dt).min(1.0);
        } else {
            self.lost = (self.lost + 0.09 * dt).min(0.6);
        }
        Some(caught)
    }
}

// --- the cup ---------------------------------------------------------------

pub const CUP: f32 = 180.0;
/// A cup takes up as much heat as so much water.
const CERAMIC: f32 = 9.0;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Cup {
    /// What was in the cup before the coffee.
    pub first: Extras,
    pub coffee: Option<Brewed>,
    pub extras: Extras,
    pub milk: f32,
    pub foam: f32,
    pub milk_care: f32,
    /// In °C.
    #[serde(default)]
    pub milk_heat: f32,
    pub froth: f32,
    pub lost: f32,
    #[serde(default)]
    pub art: Art,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Art(pub Star);

impl Default for Art {
    fn default() -> Self {
        Self(Star::None)
    }
}

impl Cup {
    pub fn is_empty(&self) -> bool {
        self.volume() == 0.0 && self.first == Extras::default() && self.extras == Extras::default()
    }

    pub fn volume(&self) -> f32 {
        let extras: f32 = Extra::ALL.iter().map(|&e| e.volume() * (self.first[e as usize] + self.extras[e as usize]) as f32).sum();
        self.coffee.map_or(0.0, |c| c.ml) + self.milk + extras
    }

    /// What everything in it mixes to, in °C. Ice melts first, and whatever is left of it keeps the cup at zero.
    pub fn heat(&self) -> f32 {
        const ICE: f32 = 30.0;
        const MELTING: f32 = 80.0;
        let coffee = self.coffee.map_or((0.0, 0.0), |c| (c.ml, match c.brewer {
            Brewer::Machine => 86.0,
            Brewer::Pot => 94.0,
            Brewer::Filter => 84.0,
        }));
        let count = |e: Extra| self.first[e as usize] as f32 + self.extras[e as usize] as f32;
        let water = (count(Extra::Water) * Extra::Water.volume(), 85.0);
        let cold = (count(Extra::SweetMilk) * Extra::SweetMilk.volume() + count(Extra::Berry) * Extra::Berry.volume() + CERAMIC, 20.0);
        let parts = [coffee, water, cold, (self.milk, self.milk_heat)];
        let ice = count(Extra::Ice) * ICE;
        let warmth = parts.iter().map(|(ml, heat)| ml * heat).sum::<f32>() - ice * MELTING;
        (warmth / (parts.iter().map(|p| p.0).sum::<f32>() + ice)).max(0.0)
    }

    pub fn has_room(&self, extra: Extra) -> bool {
        self.volume() + extra.volume() <= CUP * 1.12
    }

    pub fn add(&mut self, extra: Extra) -> bool {
        let into = if self.coffee.is_some() { &mut self.extras } else { &mut self.first };
        let room = into[extra as usize] < Extra::MOST;
        into[extra as usize] += room as u8;
        room
    }

    /// Milk that went in while the picture was drawn.
    pub fn pour_milk(&mut self, milk: Milk, ml: f32, art: Star) {
        self.milk = ml;
        self.foam = milk.foam;
        self.milk_care = milk.care();
        self.milk_heat = milk.heat;
        self.art = Art(art);
    }

    pub fn pour_in(&mut self, coffee: Brewed) {
        let room = (CUP - self.volume()).max(10.0);
        self.coffee = Some(Brewed { ml: coffee.ml.min(room), ..coffee });
    }

    pub fn count(&self, extra: Extra) -> u8 {
        let i = extra as usize;
        self.first[i] + self.extras[i] + self.coffee.map_or(0, |c| c.extras[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    pub fn charge(size: f32, spoons: f32) -> Charge {
        Charge { variety: Variety::Valley, form: Form::Roasted(RoastLevel::Medium), quality: 0.8, size, spoons, even: 1.0 }
    }

    /// Keeps the needle at nine bar as well as somebody can who looks at it.
    fn pull(size: f32, spoons: f32, ml: f32) -> (Brewed, f32) {
        let mut lever = Lever::new(charge(size, spoons), 40.0, &mut Rng::new(3));
        lever.tamped = Some(1.0);
        let mut time = 0.0;
        while lever.ml < ml && time < 40.0 {
            let held = lever.bar < 9.0;
            lever.advance(DT, held, false);
            time += DT;
        }
        (lever.finish().unwrap(), time)
    }

    #[test]
    fn fine_coffee_keeps_pressure_coarse_gushes_and_dust_chokes() {
        let (good, seconds) = pull(0.22, 2.5, 36.0);
        assert!(good.care > 0.85 && (6.0..14.0).contains(&seconds), "{good:?} in {seconds}");
        let (coarse, quick) = pull(0.8, 2.5, 36.0);
        assert!(coarse.care < 0.45 && quick < seconds, "{coarse:?} in {quick}");
        let (_, slow) = pull(0.0, 4.0, 36.0);
        assert!(slow > 1.5 * seconds, "{slow}");
    }

    #[test]
    fn a_small_pot_rises_three_times_when_it_is_lifted_in_time() {
        let mut pot = Pot { charge: Some(charge(0.0, 1.0)), ..default_pot(65.0) };
        let (mut time, mut lowered) = (0.0, true);
        while pot.rises < 3 && time < 60.0 {
            lowered = if lowered { pot.foam < 0.85 } else { pot.foam < 0.3 };
            pot.advance(DT, lowered);
            time += DT;
        }
        assert!(pot.rises == 3 && pot.spilled == 0 && pot.boiled < 0.5, "{} rises, {} spilled, {} boiled in {time}", pot.rises, pot.spilled, pot.boiled);
        assert!((8.0..32.0).contains(&time), "{time}");
        let mut careless = Pot { charge: Some(charge(0.0, 1.0)), ..default_pot(65.0) };
        (0..(20.0 / DT) as usize).for_each(|_| _ = careless.advance(DT, true));
        assert!(careless.spilled >= 1 && careless.finish().is_none_or(|b| b.care < 0.75));
    }

    fn default_pot(water: f32) -> Pot {
        Pot { water, ..Default::default() }
    }

    #[test]
    fn coarse_coffee_boils_without_a_head() {
        let mut pot = Pot { charge: Some(charge(0.9, 2.5)), ..default_pot(150.0) };
        let mut time = 0.0;
        while pot.boiled < 4.0 && time < 60.0 {
            pot.advance(DT, true);
            time += DT;
        }
        assert!(pot.rises == 0 && pot.spilled == 0 && time < 26.0, "{time}");
    }

    #[test]
    fn circles_wash_the_coffee_evenly_and_one_hole_does_not() {
        let brew = |path: fn(f32) -> (f32, f32)| {
            let mut filter = Filter::new(charge(0.5, 2.3));
            let mut time = 0.0;
            while filter.poured < 165.0 {
                filter.advance(DT, Some(path(time)));
                time += DT;
            }
            (0..180).for_each(|_| filter.advance(DT, None));
            filter.finish().unwrap()
        };
        let circles = brew(|t| {
            let radius = 0.42 + 0.38 * (t * 0.9).sin();
            (radius * (t * 5.0).cos(), radius * (t * 5.0).sin())
        });
        let hole = brew(|_| (0.1, 0.0));
        assert!(circles.care > 0.85, "{circles:?}");
        assert!(hole.care < 0.45, "{hole:?}");
    }

    #[test]
    fn air_first_and_spin_later_makes_silky_milk() {
        let steam = |air: f32| {
            let mut milk = Milk::default();
            let mut time = 0.0;
            while milk.heat < 62.0 {
                milk.steam(DT, time < air);
                time += DT;
            }
            milk
        };
        let (latte, cappuccino) = (steam(2.2), steam(4.6));
        assert!((0.24..0.34).contains(&latte.foam) && latte.care() > 0.9, "{latte:?}");
        assert!((0.52..0.68).contains(&cappuccino.foam) && cappuccino.care() > 0.85, "{cappuccino:?}");
    }

    #[test]
    fn a_high_pull_that_is_caught_froths_in_a_few_goes() {
        let mut pull = Pull::new(0.0, &mut Rng::new(5));
        let (mut time, mut raised) = (0.0, true);
        while pull.pulls < 4 && time < 40.0 {
            raised = if pull.left > 0.0 { raised || pull.height < 0.1 } else { false };
            let follow = pull.jug + (pull.stream - pull.jug) * 0.15;
            pull.advance(DT, raised, follow);
            time += DT;
        }
        assert!(pull.froth > 0.6 && pull.lost < 0.05, "froth {} lost {} in {time}", pull.froth, pull.lost);
    }
}
