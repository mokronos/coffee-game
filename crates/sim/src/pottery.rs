//! Clay on the wheel, glaze, kiln, and the cups that come out of it.

use serde::{Deserialize, Serialize};

use crate::{material::Material, recipes::Drink};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Tulip,
    Mug,
    Bowl,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    Earthenware,
    Porcelain,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glaze {
    Natural,
    Rose,
    Sky,
    Sun,
}

impl Shape {
    pub const ALL: [Self; 3] = [Self::Tulip, Self::Mug, Self::Bowl];

    pub fn name(self) -> &'static str {
        match self {
            Self::Tulip => "tulip cup",
            Self::Mug => "mug",
            Self::Bowl => "latte bowl",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Self::Tulip => "Made for small, strong coffees.",
            Self::Mug => "Made for tall and iced ones, fine for all.",
            Self::Bowl => "Made for anything soft and milky.",
        }
    }

    /// Radius of the finished wall, from the foot at 0 to the rim at 1.
    pub fn radius(self, k: f32) -> f32 {
        match self {
            Self::Tulip => 0.4 + 0.3 * (k * std::f32::consts::PI * 1.25).sin().max(-0.4) + 0.26 * k * k,
            Self::Mug => 0.6 + 0.05 * (k * std::f32::consts::PI).sin(),
            Self::Bowl => 0.34 + 0.64 * k.powf(0.62),
        }
    }

    fn suits(self, drink: Drink) -> f32 {
        use Drink::*;
        match (self, drink) {
            (Self::Tulip, Espresso | Ristretto | SandCoffee | Buna | Bombon | Cortado | LanternCoffee) => 1.0,
            (Self::Bowl, Latte | Cappuccino | ForestFog | GreenLantern | Qishr) => 1.0,
            (Self::Mug, Americano | HandDrip | IcedPhin | PulledCoffee | CafeDeOlla | Shakerato) => 1.0,
            (Self::Mug, _) => 0.65,
            _ => 0.25,
        }
    }
}

impl Body {
    pub const ALL: [Self; 2] = [Self::Earthenware, Self::Porcelain];

    pub fn name(self) -> &'static str {
        match self {
            Self::Earthenware => "earthenware",
            Self::Porcelain => "porcelain",
        }
    }

    pub fn material(self) -> Material {
        match self {
            Self::Earthenware => Material::Clay,
            Self::Porcelain => Material::Kaolin,
        }
    }

    fn worth(self) -> f32 {
        match self {
            Self::Earthenware => 1.0,
            Self::Porcelain => 1.6,
        }
    }
}

impl Glaze {
    pub const ALL: [Self; 4] = [Self::Natural, Self::Rose, Self::Sky, Self::Sun];

    pub fn name(self) -> &'static str {
        match self {
            Self::Natural => "natural",
            Self::Rose => "rose",
            Self::Sky => "sky",
            Self::Sun => "sun",
        }
    }

    pub fn material(self) -> Option<Material> {
        match self {
            Self::Natural => None,
            Self::Rose => Some(Material::Berry),
            Self::Sky => Some(Material::Glowcap),
            Self::Sun => Some(Material::Flower),
        }
    }
}

/// A cup made by hand.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Vessel {
    pub shape: Shape,
    pub body: Body,
    pub glaze: Glaze,
    pub quality: f32,
}

impl Vessel {
    pub fn frame(&self) -> usize {
        self.shape as usize * 8 + self.body as usize * 4 + self.glaze as usize
    }

    pub fn name(&self) -> String {
        let glaze = if self.glaze == Glaze::Natural { String::new() } else { format!("{} ", self.glaze.name()) };
        let body = if self.body == Body::Porcelain { "porcelain " } else { "" };
        format!("{glaze}{body}{}", self.shape.name())
    }

    pub fn price(&self) -> u32 {
        let glazed = if self.glaze == Glaze::Natural { 0.0 } else { 4.0 };
        ((6.0 + glazed + 14.0 * self.quality * self.quality) * self.body.worth()).round() as u32
    }

    /// What drinking from it adds, from 0 to about 1.6.
    pub fn delight(&self, drink: Drink) -> f32 {
        self.quality * self.shape.suits(drink) * self.body.worth()
    }
}

pub const CLAY_PER_POT: u32 = 2;
pub const WOOD_PER_FIRING: u32 = 2;
const FIRING_HOURS: f32 = 4.0;
/// Wood that turns to charcoal at once when the kiln is shut tight.
pub const COALING: u32 = 4;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Kiln {
    pub pots: Vec<Vessel>,
    pub hours_left: Option<f32>,
    /// Wood that turns to charcoal in there.
    #[serde(default)]
    pub logs: u32,
}

impl Kiln {
    pub const ROOM: usize = 6;

    pub fn is_burning(&self) -> bool {
        self.hours_left.is_some_and(|h| h > 0.0)
    }

    pub fn is_finished(&self) -> bool {
        self.hours_left.is_some_and(|h| h <= 0.0)
    }

    pub fn has_room(&self, room: usize) -> bool {
        self.hours_left.is_none() && self.pots.len() < room
    }

    pub fn light(&mut self) {
        self.hours_left = Some(FIRING_HOURS);
    }

    pub fn pass(&mut self, hours: f32) {
        if let Some(left) = &mut self.hours_left {
            *left = (*left - hours).max(0.0);
        }
    }

    /// The cups, and what the fire left behind.
    pub fn open(&mut self) -> (Vec<Vessel>, [(Material, u32); 2]) {
        self.hours_left = None;
        let coal = if self.logs > 0 { std::mem::take(&mut self.logs) - 1 } else { 1 };
        (std::mem::take(&mut self.pots), [(Material::Charcoal, coal), (Material::Ash, 1)])
    }
}

pub const RINGS: usize = 28;
pub const PASSES: usize = 3;
const PASS_SECONDS: f32 = 4.6;

/// A lump of clay on the turning wheel. The hands climb from foot to rim, again and again,
/// and the wall follows their width.
pub struct Wheel {
    pub shape: Shape,
    pub radius: [f32; RINGS],
    pub time: f32,
    pub width: f32,
    /// Hasty hands shake the wall. Porcelain forgives less.
    pub wobble: f32,
    fragile: f32,
}

impl Wheel {
    pub fn new(shape: Shape, body: Body) -> Self {
        let lump = |i: usize| 0.62 * (1.0 - (i as f32 / RINGS as f32).powi(4) * 0.5);
        Self { shape, radius: std::array::from_fn(lump), time: 0.0, width: 0.6, wobble: 0.0, fragile: if body == Body::Porcelain { 1.8 } else { 1.0 } }
    }

    pub fn pass(&self) -> usize {
        ((self.time / PASS_SECONDS) as usize).min(PASSES - 1)
    }

    /// Where the hands are, from the foot at 0 to the rim at 1.
    pub fn hands(&self) -> f32 {
        if self.is_done() { 1.0 } else { (self.time % PASS_SECONDS) / PASS_SECONDS }
    }

    /// The wall grows while it is pulled up. 1 is its final height.
    pub fn height(&self) -> f32 {
        0.4 + 0.6 * (self.time / (PASS_SECONDS * (PASSES as f32 - 0.5))).min(1.0)
    }

    pub fn is_done(&self) -> bool {
        self.time >= PASS_SECONDS * PASSES as f32
    }

    pub fn step(&mut self, dt: f32, width: f32) {
        if self.is_done() {
            return;
        }
        let width = width.clamp(0.2, 1.1);
        let hands = self.hands();
        let change = (width - self.width) * (1.0 - (-14.0 * dt).exp());
        self.width += change;
        // Every pull starts with a new grip, which may be anywhere.
        if hands > 0.08 {
            let haste = (change.abs() / dt.max(1e-4) - 0.7).max(0.0);
            self.wobble = (self.wobble + haste * 0.02 * self.fragile * dt).min(0.35);
        }
        for i in 0..RINGS {
            let away = (i as f32 / (RINGS - 1) as f32 - hands) / 0.055;
            let grip = (-away * away).exp();
            self.radius[i] += (self.width - self.radius[i]) * (1.0 - (-9.0 * grip * dt).exp());
        }
        self.time += dt;
    }

    fn miss(&self, i: usize) -> f32 {
        (self.radius[i] - self.shape.radius(i as f32 / (RINGS - 1) as f32)).abs()
    }

    /// How close the wall is to the shape, from 0 to 1.
    pub fn likeness(&self) -> f32 {
        let miss = (0..RINGS).map(|i| (self.miss(i) - 0.025).max(0.0)).sum::<f32>() / RINGS as f32;
        (1.0 - miss * 5.0).clamp(0.0, 1.0)
    }

    pub fn score(&self) -> f32 {
        (self.likeness() - self.wobble).clamp(0.1, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn throw(shape: Shape, body: Body, hands: impl Fn(&Wheel) -> f32) -> f32 {
        let mut wheel = Wheel::new(shape, body);
        while !wheel.is_done() {
            let width = hands(&wheel);
            wheel.step(1.0 / 60.0, width);
        }
        wheel.score()
    }

    #[test]
    fn following_the_outline_makes_a_fine_cup_and_ignoring_it_does_not() {
        for shape in Shape::ALL {
            let careful = throw(shape, Body::Porcelain, |w| shape.radius(w.hands()));
            assert!(careful > 0.9, "{shape:?}: {careful}");
            let lazy = throw(shape, Body::Earthenware, |_| 0.9);
            assert!(lazy < 0.6, "{shape:?}: {lazy}");
        }
    }

    #[test]
    fn shaky_hands_cost_more_in_porcelain() {
        let shake = |w: &Wheel| Shape::Mug.radius(w.hands()) + if (w.time * 5.0) as i32 % 2 == 0 { 0.12 } else { -0.12 };
        let clay = throw(Shape::Mug, Body::Earthenware, shake);
        let porcelain = throw(Shape::Mug, Body::Porcelain, shake);
        assert!(clay < 0.9 && porcelain < clay, "{clay} {porcelain}");
    }
}
