//! Who comes for coffee, what they like, and what they say about it.

use serde::{Deserialize, Serialize};

use crate::{
    beans::{RoastLevel, Variety},
    latte::Star,
    pottery::{Glaze, Vessel},
    recipes::Drink,
    rng::Rng,
};

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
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
            format!("{}, {} {}", self.drink.name(), self.variety.name(), self.roast.name())
        } else {
            format!("{}, {}", self.drink.name(), self.variety.name())
        }
    }
}

#[derive(Clone, Copy, Debug)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
    pub name: &'static str,
    pub role: &'static str,
    pub taste: Taste,
    /// Usual hour of the visit.
    pub hour: f32,
    pub order: [&'static str; 2],
    /// How they ask for their other drink.
    pub other_order: &'static str,
    /// Polite, pleased, delighted.
    pub reactions: [&'static str; 3],
    /// Small talk, by growing friendship.
    pub talk: [[&'static str; 3]; 3],
}

impl Villager {
    pub fn friendship_level(points: u32) -> usize {
        (points / 40).min(5) as usize
    }

    pub fn line(&self, points: u32, rng: &mut Rng) -> &'static str {
        rng.choose(&self.talk[(Self::friendship_level(points) / 2).min(2)])
    }
}

const fn taste(drink: Drink, other: Drink, roast: RoastLevel, favourite: Variety, glaze: Glaze, art: f32, hurry: f32, generous: f32) -> Taste {
    Taste { drink, other, roast, favourite: Some(favourite), glaze: Some(glaze), art, hurry, generous }
}

pub const VILLAGERS: [Villager; 6] = [
    Villager {
        id: "tobi",
        name: "Tobi",
        role: "baker who has been up since three",
        taste: taste(Drink::Latte, Drink::Cappuccino, RoastLevel::Medium, Variety::Valley, Glaze::Sun, 0.4, 0.3, 1.0),
        hour: 7.4,
        order: ["Morning! Or is it evening? A latte, medium roast. Please.", "Big latte, medium roast. My dough is resting. I am not."],
        other_order: "Today I feel like a hat. A cappuccino, medium roast. Tall hat.",
        reactions: ["It's warm and it's coffee. That's two good things.", "Oh, that's nice. I can feel my eyebrows again.", "Marry this with a cinnamon roll and I'll cry. In a good way."],
        talk: [
            ["I've named my sourdough Gertrud. She's older than my shoes.", "If you smell burning, that's me. If you don't, also me.", "I used to sleep eight hours. I read about it once."],
            ["I tried coffee in the bread. Tried bread in the coffee. The first one wins.", "The cat on your terrace took a croissant. We've agreed on a payment plan.", "You close when it's dark, right? That's when I put my apron on."],
            ["You're the first person I talk to each day. Good choice on my part.", "My gran ran the bakery before me. She'd have liked your place.", "I'm thinking of taking a Sunday off. Say it slowly with me. Sunday."],
        ],
    },
    Villager {
        id: "juno",
        name: "Juno",
        role: "courier, always almost late",
        taste: taste(Drink::Espresso, Drink::Ristretto, RoastLevel::Medium, Variety::Ember, Glaze::Natural, 0.0, 1.0, 1.5),
        hour: 9.0,
        order: ["Espresso, medium, quick quick quick!", "One espresso! Medium! I'm parked in a hedge!"],
        other_order: "The short one! Ristretto! Medium! You remember, it's faster!",
        reactions: ["Down it goes. Next stop!", "Ha! That's got some kick. Gotta run!", "Whoa. I could deliver the MOUNTAIN right now."],
        talk: [
            ["Can't chat! Okay, a little chat!", "Three parcels, one bridge, no brakes.", "I know every shortcut here. Two of them are rivers."],
            ["Someone ordered forty rubber ducks. No name on it. I have theories.", "I timed it. Your terrace is exactly nine minutes from everywhere.", "You can dash too, huh? Race you to the bridge one day."],
            ["This is the only stop where I sit down. Don't tell the others.", "I keep your first receipt in my cap. For luck.", "One day I'll deliver something to the sea and just stay a week."],
        ],
    },
    Villager {
        id: "ilse",
        name: "Ilse",
        role: "retired botanist",
        taste: taste(Drink::Espresso, Drink::Buna, RoastLevel::Light, Variety::Cloud, Glaze::Sky, 0.0, 0.0, 1.0),
        hour: 10.6,
        order: ["An espresso, lightly roasted. One wants to taste the plant.", "Light roast, please. Espresso. I brought my own spoon."],
        other_order: "Would you make me a buna, dear? Light roast. I have two hours for the talking.",
        reactions: ["Hm. The plant tried its best.", "Bright. A little jasmine. Yes, very decent.", "There it is! Bergamot, and the hillside after rain. Remarkable."],
        talk: [
            ["Wild coffee still grows above the stairs. It likes fog and being left alone. So do I.", "Pick only the red ones, dear. Green is impatience.", "I catalogued every moss in this valley. Twice, because I enjoyed it."],
            ["Turn your drying beans. Fermentation is a guest who won't leave.", "There's a birch by the pond I consider a colleague.", "I once crossed two varieties by accident and got tenure for it."],
            ["I'm leaving my field notes to someone. I've been watching who waters properly.", "You remind me of my students. The good ones, who came late but came muddy.", "Sit a moment. The butterflies come at this hour."],
        ],
    },
    Villager {
        id: "wren",
        name: "Wren",
        role: "painter looking for the right light",
        taste: taste(Drink::Latte, Drink::Cortado, RoastLevel::Light, Variety::Cloud, Glaze::Sky, 1.0, 0.0, 1.2),
        hour: 13.0,
        order: ["A latte, light roast. And... surprise me on top?", "Light roast latte, please. I only drink things worth looking at."],
        other_order: "A cortado, light roast. I'm in a half-and-half mood.",
        reactions: ["It's a very honest brown.", "Oh, there's a shape in there. I'll let it drift a while.", "I can't drink this. I'm going to draw it first."],
        talk: [
            ["The river changed colour at noon. Did you see? Nobody ever sees.", "I'm painting the fog. It's mostly waiting.", "Your roof is exactly the green I mixed wrong last year."],
            ["I sold a painting! To Marlo. It's of Marlo. Marlo doesn't know.", "Pour from higher at first, then come down low. It's the same with ink.", "I've stopped signing things. The good ones don't need it."],
            ["I painted your terrace at dusk. You're in it, very small, carrying something.", "When I moved here I'd stopped painting. Then somebody gave me a heart in a cup.", "If you ever want a mural, I'm cheap. I work for tulips."],
        ],
    },
    Villager {
        id: "marlo",
        name: "Marlo",
        role: "ferry keeper without a ferry",
        taste: taste(Drink::Espresso, Drink::SandCoffee, RoastLevel::Dark, Variety::Ember, Glaze::Natural, 0.0, 0.1, 0.8),
        hour: 15.2,
        order: ["Espresso. Dark. Like the river in November.", "Dark one. Small cup. No flowers on it."],
        other_order: "Sand coffee. Dark. Mind the foam.",
        reactions: ["Wet. Hot. Fine.", "Hm. That'll hold a rope.", "...Don't tell anyone I smiled."],
        talk: [
            ["Used to run the ferry. Then they built the bridge. Nice bridge.", "Fish aren't biting. Suits me. I don't like fish.", "Weather's coming. It always is."],
            ["The mill wheel squeaks on the fourth paddle. I like it. Leave it.", "Wren keeps staring at me. Think I've got something on my face.", "My boat's called Second Opinion."],
            ["Kept the ferry bell. If you ever need it, it's yours.", "Quiet here. The good kind. You did that.", "Bought a painting. Fella in it looks like he knows a thing or two."],
        ],
    },
    Villager {
        id: "pia",
        name: "Pia",
        role: "grandmother of half the valley",
        taste: taste(Drink::Latte, Drink::CafeDeOlla, RoastLevel::Dark, Variety::Ember, Glaze::Rose, 0.5, 0.2, 1.3),
        hour: 16.6,
        order: ["A latte, dark roast, amore. Strong enough to argue with.", "Dark roast. With milk. And stand up straight, you're the boss here."],
        other_order: "Cafe de olla, amore. Dark roast, like Rosario's husband made it. Better than him, please.",
        reactions: ["I've had worse. At my own wedding.", "Now we're talking. Who taught you? I want to thank them.", "Mamma mia. Put this one on the wall!"],
        talk: [
            ["You're too thin. Everyone's too thin. Eat something.", "In my day we roasted in a pan and burned the curtains.", "Seven grandchildren and not one can make coffee. You see my hope in you."],
            ["Juno drives like my late husband danced. All elbows.", "I play cards on Thursdays. I cheat. Everyone knows. It's a tradition.", "Dark roast isn't burnt. Burnt is burnt. You understand the difference now."],
            ["I put you in my prayers, between the knees and the weather.", "Take my recipe tin when I'm done with it. Not yet! I'm not done.", "Come on Sunday. No excuse. There will be lasagna."],
        ],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Temper {
    Chatty,
    Hurried,
    Generous,
    Picky,
    Dreamy,
}

/// Someone passing through once.
#[derive(Clone, Debug)]
pub struct Visitor {
    pub name: &'static str,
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
        Self { name: rng.choose(&NAMES), look: rng.index(LOOKS), temper, taste }
    }

    pub fn order(&self) -> String {
        let drink = self.taste.drink.name();
        let roast = if self.taste.drink.has_roast() { format!(", {} roast", self.taste.roast.name()) } else { String::new() };
        match self.temper {
            Temper::Chatty => format!("Hi, hello, lovely place! I'd have the {drink}{roast}, if it's no trouble."),
            Temper::Hurried => format!("{drink}{roast}. My coach leaves soon!"),
            Temper::Generous => format!("The {drink}, please{roast}. And take your time."),
            Temper::Picky => format!("{drink}{roast}. I'll know if it isn't."),
            Temper::Dreamy => format!("Something pretty... {drink}, maybe{roast}?"),
        }
    }

    pub fn reaction(&self, mood: Mood) -> &'static str {
        match (self.temper, mood) {
            (Temper::Hurried, Mood::Polite) => "Fine, fine, thanks, bye!",
            (Temper::Hurried, _) => "Worth missing the coach for!",
            (Temper::Picky, Mood::Polite) => "I've made a small note of this.",
            (Temper::Picky, Mood::Pleased) => "Acceptable. I mean that warmly.",
            (Temper::Picky, Mood::Delighted) => "I have no notes. That never happens.",
            (Temper::Dreamy, Mood::Polite) => "It tastes like a Tuesday.",
            (Temper::Dreamy, _) => "It looks like the sky this morning.",
            (_, Mood::Polite) => "Thank you, that warmed me up.",
            (_, Mood::Pleased) => "Lovely! Just what I needed.",
            (_, Mood::Delighted) => "I'm telling everyone about this place!",
        }
    }

    pub fn talk(&self) -> &'static str {
        match self.temper {
            Temper::Chatty => "I only came to look at the waterfall, and now look at me, having a day!",
            Temper::Hurried => "Is that clock right? Please say no.",
            Temper::Generous => "It's good that places like this exist.",
            Temper::Picky => "That third table wobbles. I like it anyway.",
            Temper::Dreamy => "Do you think the cat knows it's a cat?",
        }
    }
}

/// What each neighbour gives you once you are friends.
pub struct Gift {
    pub who: &'static str,
    pub kind: crate::decor::Kind,
    pub color: u8,
    pub text: &'static str,
}

/// Friendship level at which the gift comes.
pub const GIFT_LEVEL: usize = 2;

pub const GIFTS: [Gift; 6] = {
    use crate::decor::Kind;
    const fn gift(who: &'static str, kind: Kind, color: u8, text: &'static str) -> Gift {
        Gift { who, kind, color, text }
    }
    [
        gift("tobi", Kind::SquareTable, 3, "This was in the bakery's cellar. It has only seen flour. Take it, it should see people."),
        gift("juno", Kind::Phonograph, 0, "Undeliverable! Three years in the van! It plays by itself in the curves. It's yours!"),
        gift("ilse", Kind::PottedPlant, 1, "A cutting from my oldest plant. Don't talk to it before nine."),
        gift("wren", Kind::Rug, 2, "I wove this when I couldn't paint. It's better than the paintings. Don't tell the paintings."),
        gift("marlo", Kind::Lamp, 2, "Lamp from the ferry. Don't need two. Didn't need one."),
        gift("pia", Kind::Bookshelf, 0, "A shelf, with books. The recipes in them are wrong. I have corrected them with a pencil."),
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
