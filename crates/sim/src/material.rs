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
    Copper,
    Crystal,
    Ironbark,
    Moonwood,
    Iron,
    Skystone,
}

impl Material {
    pub const ALL: [Self; 13] = [
        Self::Wood, Self::Ironbark, Self::Moonwood, Self::Stone, Self::Copper, Self::Iron, Self::Skystone, Self::Crystal, Self::Flower, Self::Berry, Self::Glowcap, Self::Clay,
        Self::Kaolin,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Wood => "wood",
            Self::Stone => "stone",
            Self::Flower => "flower",
            Self::Berry => "berry",
            Self::Glowcap => "glowcap",
            Self::Clay => "clay",
            Self::Kaolin => "kaolin",
            Self::Copper => "copper",
            Self::Crystal => "crystal",
            Self::Ironbark => "ironbark",
            Self::Moonwood => "moonwood",
            Self::Iron => "iron",
            Self::Skystone => "skystone",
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
            Self::Copper => "Copper ore",
            Self::Crystal => "Crystals",
            Self::Ironbark => "Ironbark",
            Self::Moonwood => "Moonwood",
            Self::Iron => "Iron ore",
            Self::Skystone => "Skystone",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Self::Wood => "For furniture at the carpenter's bench, and to heat the kiln and the forge.",
            Self::Stone => "For lamps, bird baths and other solid things at the carpenter's bench.",
            Self::Flower => "For planters and hedges, and for a sunny yellow glaze. Some people drink them.",
            Self::Berry => "Makes a rose glaze for your cups. Also goes with coffee, if you know how.",
            Self::Glowcap => "Makes a sky blue glaze for your cups. Alma kept a jar of them next to the sugar.",
            Self::Clay => "Shape it into cups on the potter's wheel.",
            Self::Kaolin => "Turns into fine porcelain on the potter's wheel. Trickier, but worth more.",
            Self::Copper => "Soft and red. It takes any shape over a wood fire at the forge. Also for the rollers of belts.",
            Self::Crystal => "Clears the head. At the six stones, one crystal lets you take back something you learned.",
            Self::Ironbark => "Dark and heavy. It burns much hotter than any other wood around here.",
            Self::Moonwood => "It glows a little at night. Alma wrote that it burns white.",
            Self::Iron => "Grey and stubborn. In a fire of ordinary wood it turns red, and no brighter.",
            Self::Skystone => "It fell from the sky and is still a bit offended. No smith in the village has ever seen it glow.",
        }
    }

    /// Fits into a coat pocket.
    pub fn is_small(self) -> bool {
        matches!(self, Self::Flower | Self::Berry | Self::Glowcap | Self::Crystal)
    }

    pub fn found(self, rng: &mut Rng) -> u32 {
        match self {
            Self::Clay | Self::Kaolin | Self::Wood => 2 + rng.index(2) as u32,
            _ => 1 + rng.index(2) as u32,
        }
    }

    /// Clay is always there. Everything else turns up on some mornings, more often for keen eyes.
    pub fn turns_up(self, place: usize, day: u32, luck: f32) -> bool {
        let mix = (place as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (day as u64).wrapping_mul(0xd1b5_4a32_d192_ed03);
        matches!(self, Self::Clay | Self::Kaolin) || Rng::new(mix ^ mix >> 29).index(100) < 55 + (45.0 * luck.min(1.0)) as usize
    }
}
