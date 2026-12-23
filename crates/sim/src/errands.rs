//! Notes on the board by the cafe: small favours for the neighbours.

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
    pub text: &'static str,
    pub want: Want,
    pub coins: u32,
}

/// Notes on the board at the same time.
pub const BOARD: usize = 3;
pub const FINE_CUP: f32 = 0.5;

const fn errand(who: &'static str, text: &'static str, want: Want, coins: u32) -> Errand {
    Errand { who, text, want, coins }
}

pub const ERRANDS: [Errand; 21] = [
    errand("tobi", "Berry buns tomorrow. I have the buns. I'm missing a word.", Want::Material(Material::Berry, 4), 26),
    errand("tobi", "The oven is hungry. Firewood, please. Any shape. It won't look at it long.", Want::Material(Material::Wood, 6), 24),
    errand("tobi", "My customers keep asking for mugs to go with the rolls. A sunny one, maybe?", Want::Vessel(Glaze::Sun), 60),
    errand("juno", "Parked on a slope. Need stones for the wheels. It's fairly urgent!", Want::Material(Material::Stone, 4), 28),
    errand("juno", "Long tour on Friday! Medium Ember beans to chew on. Yes, chew.", Want::Roasted(Variety::Ember, RoastLevel::Medium, 4), 52),
    errand("juno", "I broke the cup I borrowed. Something natural, so nobody notices?", Want::Vessel(Glaze::Natural), 40),
    errand("ilse", "Four glowcaps for the microscope, dear. Do not lick them. I shouldn't have to write this.", Want::Material(Material::Glowcap, 4), 36),
    errand("ilse", "I am pressing wildflowers. I ran out of flowers before I ran out of books.", Want::Material(Material::Flower, 5), 28),
    errand("ilse", "Light Cloud beans, a small bag. For science. The science is breakfast.", Want::Roasted(Variety::Cloud, RoastLevel::Light, 4), 56),
    errand("wren", "I need white clay for a ground. The painting kind of ground, not the other one.", Want::Material(Material::Kaolin, 3), 38),
    errand("wren", "Berries, the dark ones. That purple doesn't come in tubes.", Want::Material(Material::Berry, 5), 30),
    errand("wren", "I'd like a cup the colour of the river at noon.", Want::Vessel(Glaze::Sky), 62),
    errand("marlo", "Boat's got a hole. Wood.", Want::Material(Material::Wood, 7), 30),
    errand("marlo", "Clay. For the other hole.", Want::Material(Material::Clay, 5), 30),
    errand("marlo", "Dark beans. Ember. Winter's coming at some point.", Want::Roasted(Variety::Ember, RoastLevel::Dark, 5), 66),
    errand("pia", "Flowers for the window. The neighbour has flowers. I will have more flowers.", Want::Material(Material::Flower, 6), 34),
    errand("pia", "Good dark Valley beans, amore. My sister is visiting and she has opinions.", Want::Roasted(Variety::Valley, RoastLevel::Dark, 5), 46),
    errand("pia", "A rose cup for my granddaughter. She will drop it. Make it with love anyway.", Want::Vessel(Glaze::Rose), 64),
    errand("wren", "Charcoal. For drawing, not for grilling. Well. Mostly for drawing.", Want::Material(Material::Charcoal, 3), 40),
    errand("ilse", "My roses would like some compost. They have been dropping hints. And petals.", Want::Material(Material::Compost, 3), 34),
    errand("tobi", "A brick fell out of my oven. Then its friends followed. Four would do.", Want::Material(Material::Brick, 4), 58),
];
