//! Who comes for coffee, what they like, and what they say about it.

use coffee_text::{self as text, tr};
use serde::{Deserialize, Serialize};

use crate::{
    beans::{RoastLevel, Variety},
    latte::Star,
    pottery::{Glaze, Vessel},
    recipes::Drink,
    rng::Rng,
};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Coffee {
    pub drink: Drink,
    pub variety: Variety,
    pub roast: RoastLevel,
    pub beans: f32,
    pub shot: f32,
    pub art: Star,
    /// In °C.
    #[serde(default = "Coffee::fresh")]
    pub heat: f32,
}

/// Outside.
const AIR: f32 = 20.0;
/// Hours in which a cup loses two thirds of its heat.
const COOLS: f32 = 2.6;

impl Coffee {
    pub fn fresh() -> f32 {
        72.0
    }

    pub fn cool(&mut self, hours: f32) {
        self.heat += (AIR - self.heat) * (1.0 - (-hours / COOLS).exp());
    }

    pub fn is_steaming(&self) -> bool {
        self.heat > 50.0
    }

    /// How much of the joy is left, from 0 for a cup that has the wrong temperature.
    pub fn freshness(&self) -> f32 {
        if self.drink == Drink::IcedPhin { ((AIR - 1.0 - self.heat) / 9.0).clamp(0.0, 1.0) } else { ((self.heat - 30.0) / 16.0).clamp(0.0, 1.0) }
    }

    /// From 0 to 1, as shown in stars.
    pub fn quality(&self) -> f32 {
        let art = if self.drink.takes_milk() { 0.15 * self.art as u8 as f32 / 4.0 } else { 0.15 * self.shot };
        0.3 * self.beans + 0.55 * self.shot + art
    }

    pub fn name(&self) -> String {
        if self.drink.has_roast() {
            tr!("cup-roasted", drink = self.drink.name(), variety = self.variety.name(), roast = self.roast.name())
        } else {
            tr!("cup-fruit", drink = self.drink.name(), variety = self.variety.name())
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct Taste {
    pub drink: Drink,
    /// What they switch to once you can make it.
    pub other: Drink,
    pub roast: RoastLevel,
    pub favourite: Option<Variety>,
    pub glaze: Option<Glaze>,
    /// 0 does not notice latte art, 1 comes for it.
    pub art: f32,
    /// How much waiting bothers them.
    pub hurry: f32,
    pub generous: f32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mood {
    Polite,
    Pleased,
    Delighted,
}

#[derive(Clone, Copy, Debug)]
pub struct Verdict {
    pub joy: f32,
    pub mood: Mood,
    pub price: u32,
    pub tip: u32,
    pub friendship: u32,
}

/// What a coffee is served in and where.
#[derive(Clone, Copy, Debug, Default)]
pub struct Table {
    pub vessel: Option<Vessel>,
    pub charm: f32,
}

/// Nobody leaves angry. A coffee that misses their taste just earns less.
pub fn judge(coffee: &Coffee, taste: &Taste, waited: f32, table: Table) -> Verdict {
    let mut parts = vec![
        (0.3, if coffee.drink.has_roast() { coffee.roast.closeness(taste.roast) } else { 1.0 }),
        (0.2, coffee.beans),
        (0.35, coffee.shot),
    ];
    if coffee.drink == taste.drink && coffee.drink.takes_milk() {
        parts.push((0.4 * taste.art, coffee.art as u8 as f32 / 4.0));
    }
    let weight: f32 = parts.iter().map(|p| p.0).sum();
    let mut joy = parts.iter().map(|(w, v)| w * v).sum::<f32>() / weight;
    if taste.favourite == Some(coffee.variety) {
        joy += 0.12;
    }
    if coffee.drink != taste.drink {
        joy *= 0.5;
    }
    let delight = table.vessel.map_or(0.0, |v| v.delight(coffee.drink));
    joy += 0.1 * delight + table.charm.min(100.0) * 0.001;
    if table.vessel.is_some_and(|v| Some(v.glaze) == taste.glaze) {
        joy += 0.08;
    }
    joy *= 0.82 + 0.18 * coffee.freshness();
    joy = (joy - taste.hurry * (waited / 90.0).min(1.0) * 0.25).clamp(0.05, 1.0);
    let mood = match joy {
        j if j < 0.5 => Mood::Polite,
        j if j < 0.78 => Mood::Pleased,
        _ => Mood::Delighted,
    };
    let craft = 0.7 + 0.35 * coffee.beans + 0.35 * coffee.shot + 0.15 * coffee.art as u8 as f32;
    let price = coffee.drink.worth() * coffee.variety.value() * craft * (1.0 + 0.2 * delight);
    let tip = price * ((joy - 0.45).max(0.0) * 1.1 * taste.generous) * (1.0 + table.charm / 120.0);
    Verdict {
        joy,
        mood,
        price: price.round() as u32,
        tip: tip.round() as u32,
        friendship: 4 + (joy * 16.0) as u32,
    }
}

pub struct Villager {
    pub id: &'static str,
    pub taste: Taste,
    /// Usual hour of the visit.
    pub hour: f32,
}

impl Villager {
    pub fn friendship_level(points: u32) -> usize {
        (points / 40).min(5) as usize
    }

    pub fn name(&self) -> &'static str {
        text::name("villager", self.id)
    }

    pub fn role(&self) -> &'static str {
        text::said("villager", self.id, "role")
    }

    pub fn order(&self, rng: &mut Rng) -> &'static str {
        rng.choose(&text::lines("villager", self.id, "order"))
    }

    /// How they ask for their other drink.
    pub fn other_order(&self) -> &'static str {
        text::said("villager", self.id, "other-order")
    }

    pub fn reaction(&self, mood: Mood) -> &'static str {
        text::lines("villager", self.id, "reactions")[mood as usize]
    }

    /// Small talk, by growing friendship.
    pub fn line(&self, points: u32, rng: &mut Rng) -> &'static str {
        let talk = ["talk-new", "talk-known", "talk-close"][(Self::friendship_level(points) / 2).min(2)];
        rng.choose(&text::lines("villager", self.id, talk))
    }
}

const fn taste(drink: Drink, other: Drink, roast: RoastLevel, favourite: Variety, glaze: Glaze, art: f32, hurry: f32, generous: f32) -> Taste {
    Taste { drink, other, roast, favourite: Some(favourite), glaze: Some(glaze), art, hurry, generous }
}

pub const VILLAGERS: [Villager; 6] = [
    Villager {
        id: "tobi",
        taste: taste(Drink::Latte, Drink::Cappuccino, RoastLevel::Medium, Variety::Valley, Glaze::Sun, 0.4, 0.3, 1.0),
        hour: 7.4,
    },
    Villager {
        id: "juno",
        taste: taste(Drink::Espresso, Drink::Ristretto, RoastLevel::Medium, Variety::Ember, Glaze::Natural, 0.0, 1.0, 1.5),
        hour: 9.0,
    },
    Villager {
        id: "ilse",
        taste: taste(Drink::Espresso, Drink::Buna, RoastLevel::Light, Variety::Cloud, Glaze::Sky, 0.0, 0.0, 1.0),
        hour: 10.6,
    },
    Villager {
        id: "wren",
        taste: taste(Drink::Latte, Drink::Cortado, RoastLevel::Light, Variety::Cloud, Glaze::Sky, 1.0, 0.0, 1.2),
        hour: 13.0,
    },
    Villager {
        id: "marlo",
        taste: taste(Drink::Espresso, Drink::SandCoffee, RoastLevel::Dark, Variety::Ember, Glaze::Natural, 0.0, 0.1, 0.8),
        hour: 15.2,
    },
    Villager {
        id: "pia",
        taste: taste(Drink::Latte, Drink::CafeDeOlla, RoastLevel::Dark, Variety::Ember, Glaze::Rose, 0.5, 0.2, 1.3),
        hour: 16.6,
    },
];

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Temper {
    Chatty,
    Hurried,
    Generous,
    Picky,
    Dreamy,
}

/// Someone passing through once.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Visitor {
    /// One of `NAMES`.
    named: usize,
    pub look: usize,
    pub temper: Temper,
    pub taste: Taste,
}

pub const LOOKS: usize = 8;
const NAMES: [&str; 24] = [
    "Ada", "Bruno", "Cleo", "Dario", "Enni", "Fritz", "Greta", "Hugo", "Isla", "Jonte", "Kaya", "Leif", "Mina", "Nils", "Oda", "Pepe", "Quinn", "Rosa",
    "Sami", "Thea", "Umi", "Viktor", "Yara", "Zeno",
];

impl Visitor {
    /// Somebody who would like one of these drinks.
    pub fn random(rng: &mut Rng, drinks: &[Drink]) -> Self {
        let temper = rng.choose(&[Temper::Chatty, Temper::Hurried, Temper::Generous, Temper::Picky, Temper::Dreamy]);
        let drink = rng.choose(drinks);
        let taste = Taste {
            drink,
            other: drink,
            roast: rng.choose(&[RoastLevel::Light, RoastLevel::Medium, RoastLevel::Medium, RoastLevel::Dark]),
            favourite: None,
            glaze: None,
            art: if temper == Temper::Dreamy { 1.0 } else { 0.4 },
            hurry: if temper == Temper::Hurried { 1.0 } else { 0.2 },
            generous: match temper {
                Temper::Generous => 1.8,
                Temper::Picky => 0.6,
                _ => 1.0,
            },
        };
        Self { named: rng.index(NAMES.len()), look: rng.index(LOOKS), temper, taste }
    }

    pub fn name(&self) -> &'static str {
        NAMES[self.named % NAMES.len()]
    }

    pub fn order(&self) -> String {
        let drink = self.taste.drink;
        let coffee = if drink.has_roast() { tr!("order-roasted", drink = drink.name(), roast = self.taste.roast.name()) } else { drink.name().into() };
        text::phrase(&format!("visitor-{}.order", format!("{:?}", self.temper).to_lowercase()), &[("coffee", coffee.into())])
    }

    pub fn reaction(&self, mood: Mood) -> &'static str {
        text::lines("visitor", self.temper, "reactions")[mood as usize]
    }

    pub fn talk(&self) -> &'static str {
        text::said("visitor", self.temper, "talk")
    }
}

/// What each neighbour gives you once you are friends.
pub struct Gift {
    pub who: &'static str,
    pub kind: crate::decor::Kind,
    pub color: u8,
}

impl Gift {
    pub fn text(&self) -> &'static str {
        text::said("villager", self.who, "gift")
    }
}

/// Friendship level at which the gift comes.
pub const GIFT_LEVEL: usize = 2;

pub const GIFTS: [Gift; 6] = {
    use crate::decor::Kind;
    const fn gift(who: &'static str, kind: Kind, color: u8) -> Gift {
        Gift { who, kind, color }
    }
    [
        gift("tobi", Kind::SquareTable, 3),
        gift("juno", Kind::Phonograph, 0),
        gift("ilse", Kind::PottedPlant, 1),
        gift("wren", Kind::Rug, 2),
        gift("marlo", Kind::Lamp, 2),
        gift("pia", Kind::Bookshelf, 0),
    ]
};

#[cfg(test)]
mod tests {
    use super::*;

    fn villager(id: &str) -> &'static Villager {
        VILLAGERS.iter().find(|v| v.id == id).unwrap()
    }

    fn coffee(drink: Drink, roast: RoastLevel, art: Star) -> Coffee {
        Coffee { drink, variety: Variety::Valley, roast, beans: 0.8, shot: 0.8, art, heat: Coffee::fresh() }
    }

    #[test]
    fn the_same_cup_pleases_people_differently() {
        let dark = coffee(Drink::Espresso, RoastLevel::Dark, Star::None);
        assert_eq!(judge(&dark, &villager("marlo").taste, 0.0, Table::default()).mood, Mood::Delighted);
        assert!(judge(&dark, &villager("ilse").taste, 0.0, Table::default()).mood < Mood::Delighted);

        let plain = judge(&coffee(Drink::Latte, RoastLevel::Light, Star::None), &villager("wren").taste, 0.0, Table::default());
        let tulip = judge(&coffee(Drink::Latte, RoastLevel::Light, Star::Diamond), &villager("wren").taste, 0.0, Table::default());
        assert!(tulip.joy > plain.joy + 0.2 && tulip.price > plain.price);
    }

    #[test]
    fn waiting_only_bothers_people_in_a_hurry() {
        let cup = coffee(Drink::Espresso, RoastLevel::Medium, Star::None);
        let lost = |id| judge(&cup, &villager(id).taste, 0.0, Table::default()).joy - judge(&cup, &villager(id).taste, 120.0, Table::default()).joy;
        assert!(lost("juno") > 0.2);
        assert_eq!(lost("ilse"), 0.0);
    }

    #[test]
    fn a_fine_cup_in_a_fine_place_is_worth_more() {
        use crate::pottery::{Body, Shape};
        let latte = coffee(Drink::Latte, RoastLevel::Dark, Star::Silver);
        let pia = &villager("pia").taste;
        let bowl = |glaze| Some(Vessel { shape: Shape::Bowl, body: Body::Porcelain, glaze, quality: 0.9 });
        let plain = judge(&latte, pia, 0.0, Table::default());
        let sky = judge(&latte, pia, 0.0, Table { vessel: bowl(Glaze::Sky), charm: 0.0 });
        let rose = judge(&latte, pia, 0.0, Table { vessel: bowl(Glaze::Rose), charm: 60.0 });
        assert!(plain.price < sky.price && plain.joy < sky.joy && sky.joy < rose.joy && sky.tip < rose.tip);
    }

    #[test]
    fn coffee_gets_cold_on_the_way() {
        let mut cup = coffee(Drink::Latte, RoastLevel::Dark, Star::Gold);
        let pia = &villager("pia").taste;
        let warm = judge(&cup, pia, 0.0, Table::default());
        cup.cool(0.8);
        assert!(cup.is_steaming() && cup.freshness() == 1.0);
        cup.cool(4.0);
        let cold = judge(&cup, pia, 0.0, Table::default());
        assert!(cup.freshness() < 0.2 && cold.joy < warm.joy && cold.price == warm.price);
    }

    #[test]
    fn even_a_bad_cup_gets_paid() {
        let bad = Coffee { beans: 0.1, shot: 0.0, ..coffee(Drink::Latte, RoastLevel::Dark, Star::None) };
        assert!(judge(&bad, &villager("ilse").taste, 300.0, Table::default()).price >= 5);
    }
}
