//! What can be forged out of ore, and what it is good for.

use serde::{Deserialize, Serialize};

use crate::{material::Material, pack::room};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Metal {
    Copper,
    Iron,
    Star,
}

impl Metal {
    pub const ALL: [Self; 3] = [Self::Copper, Self::Iron, Self::Star];

    pub fn name(self) -> &'static str {
        ["Copper", "Iron", "Star"][self as usize]
    }

    pub fn ore(self) -> Material {
        [Material::Copper, Material::Iron, Material::Skystone][self as usize]
    }

    /// The heat at which it starts to give way under the hammer, and at which it burns.
    pub fn glow(self) -> (f32, f32) {
        [(0.32, 0.8), (0.72, 1.0), (1.08, 1.36)][self as usize]
    }

    /// What the handles and frames around it are made of.
    fn wood(self) -> Material {
        [Material::Wood, Material::Ironbark, Material::Moonwood][self as usize]
    }
}

/// From the coolest to the hottest.
pub const FUELS: [Material; 4] = [Material::Wood, Material::Charcoal, Material::Ironbark, Material::Moonwood];
pub const FUEL_PER_FIRE: u32 = 2;

/// How hot a fire of this wood gets.
pub fn fire(fuel: Material) -> f32 {
    match fuel {
        Material::Moonwood => 1.5,
        Material::Ironbark => 1.1,
        Material::Charcoal => 0.96,
        _ => 0.76,
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Part {
    Axe,
    Pick,
    Burrs,
    Drum,
    Boiler,
    Frame,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Gear {
    pub metal: Metal,
    /// How well it was forged, from 0 to 1.
    pub quality: f32,
}

impl Part {
    pub const ALL: [Self; 6] = [Self::Axe, Self::Pick, Self::Burrs, Self::Drum, Self::Boiler, Self::Frame];

    pub fn id(self) -> &'static str {
        ["axe", "pick", "burrs", "drum", "boiler", "frame"][self as usize]
    }

    pub fn name(self) -> &'static str {
        ["axe", "pickaxe", "grinder burrs", "roasting drum", "boiler", "pack frame"][self as usize]
    }

    pub fn about(self) -> &'static str {
        match self {
            Self::Axe => "Bites deeper into wood.",
            Self::Pick => "Bites deeper into stone.",
            Self::Burrs => "Cut the beans more evenly, with less dust among the grounds.",
            Self::Drum => "Spreads the heat, and stands hotter fires.",
            Self::Boiler => "Keeps up the pressure of the coffee machine for longer.",
            Self::Frame => "Holds a bigger backpack open.",
        }
    }

    pub fn cost(self, metal: Metal) -> Vec<(Material, u32)> {
        let (ore, more) = match self {
            Self::Axe | Self::Pick => (3, (metal.wood(), 1)),
            Self::Burrs => (2, (Material::Stone, 2)),
            Self::Drum => (5, (Material::Stone, 2)),
            Self::Boiler => (5, (Material::Clay, 2)),
            Self::Frame => (3, (metal.wood(), 2)),
        };
        vec![(metal.ore(), ore), more]
    }

    /// The outline to hammer it into: how thick it is along its length, from 0 to 1.
    pub fn outline(self, k: f32) -> f32 {
        let far = (2.0 * k - 1.0).abs();
        match self {
            Self::Axe => if k < 0.72 { 0.3 + 1.25 * k } else { 1.2 - 0.9 * (k - 0.72) },
            Self::Pick => 0.32 + 1.0 * (1.0 - far).powf(1.3),
            Self::Burrs => 0.45 + 0.75 * ((0.62 - far) * 7.0).clamp(0.0, 1.0),
            Self::Drum => 0.62 + 0.3 * ((far - 0.55) * 4.0).clamp(0.0, 1.0),
            Self::Boiler => 0.55 + 0.45 * far * far,
            Self::Frame => 0.45 + 0.6 * (std::f32::consts::TAU * k).sin().abs(),
        }
    }
}

impl Gear {
    /// Badly forged iron is worse than good copper.
    pub fn worth(self) -> f32 {
        [1.0, 1.6, 3.1][self.metal as usize] * (0.45 + 0.6 * self.quality)
    }
}

/// How hard a blow with it counts. The old tools of the farm count once.
pub fn edge(tool: Option<Gear>) -> f32 {
    tool.map_or(1.0, |g| 2.1 * g.worth())
}

/// How even the grounds are, from 0 to 1.
pub fn evenness(burrs: Option<Gear>) -> f32 {
    burrs.map_or(0.68, |g| [0.8, 0.9, 0.98][g.metal as usize] - 0.16 * (1.0 - g.quality))
}

/// Seconds for which the coffee machine can hold its pressure.
pub fn steam(boiler: Option<Gear>) -> f32 {
    boiler.map_or(13.0, |g| [19.0, 28.0, 42.0][g.metal as usize] * (0.6 + 0.4 * g.quality))
}

/// The heat of its wall at which a roasting drum gets soft, and at which it melts, in °C.
/// The old drum of the farm is made of zinc sheet.
pub fn limits(drum: Option<Gear>) -> (f32, f32) {
    drum.map_or((330.0, 419.0), |g| [(700.0, 1085.0), (1000.0, 1538.0), (2400.0, 3000.0)][g.metal as usize])
}

/// How well the drum spreads the heat. A drum of thin sheet is 0.
pub fn bulk(drum: Option<Gear>) -> f32 {
    drum.map_or(0.0, |g| [0.4, 0.75, 1.1][g.metal as usize] * (0.6 + 0.4 * g.quality))
}

/// What a part does right now, in a few words.
pub fn effect(part: Part, gear: Option<Gear>) -> String {
    match part {
        Part::Axe | Part::Pick => match gear {
            None => "the old one of the farm".into(),
            Some(_) => format!("bites {:.1} times as deep", edge(gear)),
        },
        Part::Burrs => format!("{:.0}% even grounds", 100.0 * evenness(gear)),
        Part::Drum => match gear {
            None => "thin zinc, melts at 419 °C".into(),
            Some(_) => format!("spreads {:.1} times the heat, melts at {:.0} °C", 1.0 + bulk(gear), limits(gear).1),
        },
        Part::Boiler => format!("{:.0} s of pressure", steam(gear)),
        Part::Frame => {
            let (width, height) = room(gear);
            format!("room for {:.0} logs", width * height / 500.0)
        }
    }
}
