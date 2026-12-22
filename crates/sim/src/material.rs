//! Things found while walking through the valley.

use serde::{Deserialize, Serialize};

use crate::rng::Rng;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Material {
    Wood,
    Stone,
    Flower,
    Berry,
    Glowcap,
    Clay,
    Kaolin,
}

impl Material {
    pub const ALL: [Self; 7] = [Self::Wood, Self::Stone, Self::Flower, Self::Berry, Self::Glowcap, Self::Clay, Self::Kaolin];

    pub fn id(self) -> &'static str {
        match self {
            Self::Wood => "wood",
            Self::Stone => "stone",
            Self::Flower => "flower",
            Self::Berry => "berry",
            Self::Glowcap => "glowcap",
            Self::Clay => "clay",
            Self::Kaolin => "kaolin",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Wood => "Wood",
            Self::Stone => "Stone",
            Self::Flower => "Wildflowers",
            Self::Berry => "Berries",
            Self::Glowcap => "Glowcaps",
            Self::Clay => "River clay",
            Self::Kaolin => "White clay",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Self::Wood => "For furniture at the carpenter's bench, and to heat the kiln.",
            Self::Stone => "For lamps, bird baths and other solid things at the carpenter's bench.",
            Self::Flower => "For planters and hedges, and for a sunny yellow glaze. Some people drink them.",
            Self::Berry => "Makes a rose glaze for your cups. Also goes with coffee, if you know how.",
            Self::Glowcap => "Makes a sky blue glaze for your cups. Alma kept a jar of them next to the sugar.",
            Self::Clay => "Shape it into cups on the potter's wheel.",
            Self::Kaolin => "Turns into fine porcelain on the potter's wheel. Trickier, but worth more.",
        }
    }

    pub fn found(self, rng: &mut Rng) -> u32 {
        match self {
            Self::Clay | Self::Kaolin | Self::Wood => 2 + rng.index(2) as u32,
            _ => 1 + rng.index(2) as u32,
        }
    }

    /// Clay is always there. Everything else turns up on some mornings.
    pub fn turns_up(self, place: usize, day: u32) -> bool {
        let mix = (place as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (day as u64).wrapping_mul(0xd1b5_4a32_d192_ed03);
        matches!(self, Self::Clay | Self::Kaolin) || Rng::new(mix ^ mix >> 29).index(100) < 55
    }
}
