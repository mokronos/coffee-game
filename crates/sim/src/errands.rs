//! Notes on the board by the cafe: small favours for the neighbours.

use coffee_text::{self as text};
use crate::{
    beans::{RoastLevel, Variety},
    material::Material,
    pottery::Glaze,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Want {
    Material(Material, u32),
    Roasted(Variety, RoastLevel, u32),
    /// A cup in this glaze, at least fairly good.
    Vessel(Glaze),
}

pub struct Errand {
    pub who: &'static str,
    id: &'static str,
    pub want: Want,
    pub coins: u32,
}

impl Errand {
    pub fn text(&self) -> &'static str {
        text::name("errand", self.id)
    }
}

/// Notes on the board at the same time.
pub const BOARD: usize = 3;
pub const FINE_CUP: f32 = 0.5;

const fn errand(who: &'static str, id: &'static str, want: Want, coins: u32) -> Errand {
    Errand { who, id, want, coins }
}

pub const ERRANDS: [Errand; 21] = [
    errand("tobi", "tobi-berries", Want::Material(Material::Berry, 4), 26),
    errand("tobi", "tobi-wood", Want::Material(Material::Wood, 6), 24),
    errand("tobi", "tobi-cup", Want::Vessel(Glaze::Sun), 60),
    errand("juno", "juno-stones", Want::Material(Material::Stone, 4), 28),
    errand("juno", "juno-beans", Want::Roasted(Variety::Ember, RoastLevel::Medium, 4), 52),
    errand("juno", "juno-cup", Want::Vessel(Glaze::Natural), 40),
    errand("ilse", "ilse-glowcaps", Want::Material(Material::Glowcap, 4), 36),
    errand("ilse", "ilse-flowers", Want::Material(Material::Flower, 5), 28),
    errand("ilse", "ilse-beans", Want::Roasted(Variety::Cloud, RoastLevel::Light, 4), 56),
    errand("wren", "wren-clay", Want::Material(Material::Kaolin, 3), 38),
    errand("wren", "wren-berries", Want::Material(Material::Berry, 5), 30),
    errand("wren", "wren-cup", Want::Vessel(Glaze::Sky), 62),
    errand("marlo", "marlo-wood", Want::Material(Material::Wood, 7), 30),
    errand("marlo", "marlo-clay", Want::Material(Material::Clay, 5), 30),
    errand("marlo", "marlo-beans", Want::Roasted(Variety::Ember, RoastLevel::Dark, 5), 66),
    errand("pia", "pia-flowers", Want::Material(Material::Flower, 6), 34),
    errand("pia", "pia-beans", Want::Roasted(Variety::Valley, RoastLevel::Dark, 5), 46),
    errand("pia", "pia-cup", Want::Vessel(Glaze::Rose), 64),
    errand("wren", "wren-charcoal", Want::Material(Material::Charcoal, 3), 40),
    errand("ilse", "ilse-compost", Want::Material(Material::Compost, 3), 34),
    errand("tobi", "tobi-bricks", Want::Material(Material::Brick, 4), 58),
];
