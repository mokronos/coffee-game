//! Every coffee that has a name: what makes it that coffee, where its recipe turns up, and what the page says.

use serde::{Deserialize, Serialize};

use crate::{
    beans::{Form, RoastLevel, Variety},
    brew::{Brewer, Cup, Extra},
};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Drink {
    Espresso,
    Latte,
    Cappuccino,
    Cortado,
    Ristretto,
    Americano,
    SandCoffee,
    HandDrip,
    IcedPhin,
    PulledCoffee,
    CafeDeOlla,
    Buna,
    Qishr,
    Shakerato,
    Bombon,
    GreenLantern,
    ForestFog,
    LanternCoffee,
    StillWater,
    BlackHoney,
    /// Something without a name.
    House,
}

/// What can be measured in a finished cup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trait {
    Size,
    Spoons,
    Coffee,
    Rises,
    Boiled,
    Steeped,
    Milk,
    Foam,
    Froth,
}

#[derive(Clone, Copy, Debug)]
pub enum Want {
    /// The value lies between the first two numbers. The third says how far off still counts.
    About(Trait, f32, f32, f32),
    /// Between so and so many of them, wherever they went in.
    Add(Extra, u8, u8),
    /// This was in the cup before the coffee.
    First(Extra),
    Fruit(Form),
    From(Variety),
    Roast(RoastLevel),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Start,
    Market(u32),
    /// A neighbour tells you, from this many hearts on.
    Friend(&'static str, usize),
    /// Somebody passing through tells you.
    Traveller,
    /// Lies around somewhere in the valley, in this many pieces.
    Hidden(u8),
}

/// What is on the page.
#[derive(Clone, Copy, Debug)]
pub enum Page {
    Words(&'static str),
    /// Drawn without a word: pictures, and how many of each.
    Drawing(&'static [(&'static str, u8)]),
}

pub struct Recipe {
    pub drink: Drink,
    pub name: &'static str,
    pub icon: &'static str,
    pub origin: &'static str,
    pub source: Source,
    /// What somebody says who hands the page over.
    pub told: &'static str,
    pub page: Page,
    pub brewer: Brewer,
    pub wants: &'static [Want],
    pub worth: f32,
    /// How clearly every flaw of the beans and the grounds comes through. Milk and spices hide a lot.
    pub fuss: f32,
}

use Extra::*;
use Trait::*;
use Want::*;

const ESPRESSO: [Want; 3] = [About(Size, 0.1, 0.3, 0.3), About(Spoons, 2.0, 2.9, 1.2), About(Coffee, 30.0, 42.0, 13.0)];
const fn espresso_and(more: Want, another: Want) -> [Want; 5] {
    [ESPRESSO[0], ESPRESSO[1], ESPRESSO[2], more, another]
}

pub const RECIPES: [Recipe; 20] = [
    Recipe {
        drink: Drink::Espresso,
        name: "Espresso",
        icon: "espresso",
        origin: "Italy",
        source: Source::Start,
        told: "",
        page: Page::Words("Fine, but not dust. Two and a half spoons, pressed flat. Then lean on the lever until the needle sits in the green, and keep it there. Stop when the glass is not quite half full.\n\nIf it gushes, grind finer. If it only drips, you went too far. Everybody goes too far once."),
        brewer: Brewer::Machine,
        wants: &ESPRESSO,
        worth: 8.0,
        fuss: 0.05,
    },
    Recipe {
        drink: Drink::Latte,
        name: "Latte",
        icon: "latte",
        origin: "Italy",
        source: Source::Start,
        told: "",
        page: Page::Words("An espresso, and then milk up to the brim. Let the wand sip a little air at the top, only until the milk has grown by a finger. Then sink it and let it spin, until the jug is almost too hot to hold.\n\nPour with a quiet hand. The picture is optional. The quiet hand isn't."),
        brewer: Brewer::Machine,
        wants: &espresso_and(About(Milk, 95.0, 160.0, 35.0), About(Foam, 0.18, 0.4, 0.14)),
        worth: 12.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::Cappuccino,
        name: "Cappuccino",
        icon: "cappuccino",
        origin: "Italy",
        source: Source::Friend("tobi", 1),
        told: "Do you know what I'd like one day? A latte wearing a hat. A proper hat. Half of it hat. Here, I drew it on a flour bag.",
        page: Page::Drawing(&[("do_grind_fine", 1), ("do_lever", 1), ("do_foam", 3), ("do_milk", 2)]),
        brewer: Brewer::Machine,
        wants: &espresso_and(About(Milk, 80.0, 160.0, 35.0), About(Foam, 0.5, 0.78, 0.14)),
        worth: 13.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::Cortado,
        name: "Cortado",
        icon: "cortado",
        origin: "Spain",
        source: Source::Friend("wren", 1),
        told: "I once lived in Madrid for a winter. They cut their coffee there. Not with a knife. As much milk as coffee, no more, and hardly any clouds in it.",
        page: Page::Words("\"Cortado\" means cut.\n\nOne part night, one part milk, the same amount of each. No clouds. If you see clouds, it's a different painting."),
        brewer: Brewer::Machine,
        wants: &espresso_and(About(Milk, 26.0, 52.0, 18.0), About(Foam, 0.0, 0.18, 0.14)),
        worth: 12.0,
        fuss: 0.1,
    },
    Recipe {
        drink: Drink::Ristretto,
        name: "Ristretto",
        icon: "ristretto",
        origin: "Italy",
        source: Source::Friend("juno", 1),
        told: "You know what's wrong with espresso? Too long! Same coffee, half the glass, stop early! Finer, maybe! I wrote it on a parcel slip, gotta go!",
        page: Page::Words("ESPRESSO BUT FASTER!!\nsame coffee. grind = a bit finer. STOP at half of the usual. do not wait. never wait."),
        brewer: Brewer::Machine,
        wants: &[About(Size, 0.0, 0.22, 0.25), About(Spoons, 2.0, 3.2, 1.0), About(Coffee, 13.0, 23.0, 7.0)],
        worth: 10.0,
        fuss: 0.2,
    },
    Recipe {
        drink: Drink::Americano,
        name: "Americano",
        icon: "americano",
        origin: "Italy, for homesick soldiers",
        source: Source::Traveller,
        told: "My grandfather was a soldier in Italy. Their coffee was too strong for him, so he made it long. He said the trick is to do the obvious thing.",
        page: Page::Drawing(&[("do_grind_fine", 1), ("do_lever", 1), ("do_drop", 3)]),
        brewer: Brewer::Machine,
        wants: &[ESPRESSO[0], ESPRESSO[1], ESPRESSO[2], Add(Water, 2, 3)],
        worth: 10.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::SandCoffee,
        name: "Sand coffee",
        icon: "sand_coffee",
        origin: "Turkey",
        source: Source::Friend("marlo", 1),
        told: "Knew a cook from Izmir. Made coffee in hot sand. Said the foam has to look over the edge three times. If it jumps, start again.",
        page: Page::Words("Dust. Finer than you think. One spoon, one small cup of water, all in the pot together.\nInto the sand.\nIt comes up. Take it out. It calms down. Again.\nThree times. It must never jump, and it must never boil.\nSugar if you must. Before, not after."),
        brewer: Brewer::Pot,
        wants: &[About(Size, 0.0, 0.1, 0.22), About(Spoons, 0.7, 1.5, 0.9), About(Coffee, 45.0, 85.0, 30.0), About(Rises, 3.0, 3.0, 2.2), About(Boiled, 0.0, 0.8, 4.0), Add(Sugar, 0, 2)],
        worth: 13.0,
        fuss: 0.1,
    },
    Recipe {
        drink: Drink::HandDrip,
        name: "Hand drip",
        icon: "hand_drip",
        origin: "Japan",
        source: Source::Market(35),
        told: "",
        page: Page::Words("The coffee is a garden.\nWater every part of it.\nSlowly, in circles, never in one place.\n\nNeither sand nor gravel. A good two spoons. Stop before the glass is full, and before you grow impatient."),
        brewer: Brewer::Filter,
        wants: &[About(Size, 0.37, 0.63, 0.25), About(Spoons, 1.9, 2.8, 1.1), About(Coffee, 135.0, 180.0, 45.0)],
        worth: 14.0,
        fuss: 0.12,
    },
    Recipe {
        drink: Drink::IcedPhin,
        name: "Ca phe sua da",
        icon: "iced_phin",
        origin: "Vietnam",
        source: Source::Traveller,
        told: "Where I'm from it's too hot for hot coffee. We drink it upside down: sweet and white below, black above, and a lot of ice. I'll draw you the glass.",
        page: Page::Drawing(&[("do_sweet_milk", 1), ("do_grind_medium", 1), ("do_spoon", 3), ("do_kettle", 1), ("do_ice", 3)]),
        brewer: Brewer::Filter,
        wants: &[First(SweetMilk), Add(SweetMilk, 1, 2), About(Size, 0.4, 0.75, 0.22), About(Spoons, 2.7, 3.9, 1.0), About(Coffee, 40.0, 85.0, 30.0), Add(Ice, 2, 4)],
        worth: 15.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::PulledCoffee,
        name: "Kopi tarik",
        icon: "pulled_coffee",
        origin: "Malaysia",
        source: Source::Market(50),
        told: "",
        page: Page::Drawing(&[("do_grind_coarse", 1), ("do_spoon", 4), ("do_kettle", 2), ("do_sweet_milk", 2), ("do_pull", 3)]),
        brewer: Brewer::Filter,
        wants: &[About(Size, 0.6, 1.0, 0.25), About(Spoons, 3.0, 5.0, 1.0), About(Coffee, 80.0, 145.0, 35.0), Add(SweetMilk, 1, 2), About(Froth, 0.55, 1.0, 0.45)],
        worth: 15.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::CafeDeOlla,
        name: "Cafe de olla",
        icon: "cafe_de_olla",
        origin: "Mexico",
        source: Source::Friend("pia", 1),
        told: "My aunt Rosario married a Mexican. The marriage was so-so. But his coffee, amore! From the pot, with cinnamon. Here, from my recipe tin.",
        page: Page::Words("For cold mornings and for guests who stay too long.\n\nThe coarsest coffee you have, two spoons or three. A big pot of water. Cinnamon, one stick, maybe two, I'm not your mother. Sugar until it feels wrong, then stop.\n\nLet it bubble while you say one Ave Maria. Not the whole rosary!"),
        brewer: Brewer::Pot,
        wants: &[About(Size, 0.75, 1.0, 0.25), About(Spoons, 1.8, 3.3, 1.0), About(Coffee, 120.0, 180.0, 40.0), Add(Cinnamon, 1, 2), Add(Sugar, 2, 3), About(Boiled, 3.0, 9.0, 4.0)],
        worth: 14.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::Buna,
        name: "Buna",
        icon: "buna",
        origin: "Ethiopia",
        source: Source::Friend("ilse", 1),
        told: "Coffee comes from the forests of Ethiopia, dear. Wild, in the fog, like ours. They drink it there as a ceremony. I wrote down how, in ninety-one.",
        page: Page::Words("Field note. Only the wild coffee of the cloud forest will do; the others were not invited.\nCrushed in a mortar: finer than gravel, coarser than sand. Two to three spoons in a full clay pot. One waits until it has boiled, briefly, and only once. Nothing is added. One then talks for two hours.\nThe talking appears to be part of the recipe."),
        brewer: Brewer::Pot,
        wants: &[From(Variety::Cloud), About(Size, 0.37, 0.7, 0.2), About(Spoons, 1.8, 3.3, 1.0), About(Coffee, 100.0, 180.0, 40.0), About(Boiled, 0.6, 3.0, 2.5)],
        worth: 15.0,
        fuss: 0.2,
    },
    Recipe {
        drink: Drink::Qishr,
        name: "Qishr",
        icon: "qishr",
        origin: "Yemen",
        source: Source::Hidden(1),
        told: "",
        page: Page::Words("...the beans went to the merchants, and nobody wanted what was wrapped around them. So we boiled the red fruit itself, with a stick of cinnamon, for as long as it takes to mend a sandal strap. It is the colour of a fox. We kept that one for ourselves."),
        brewer: Brewer::Pot,
        wants: &[Fruit(Form::Cherry), About(Coffee, 95.0, 180.0, 40.0), Add(Cinnamon, 1, 2), Add(Sugar, 0, 1), About(Boiled, 3.0, 11.0, 4.0)],
        worth: 13.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::Shakerato,
        name: "Shakerato",
        icon: "shakerato",
        origin: "Italy, in August",
        source: Source::Traveller,
        told: "In Rimini in August, the barman throws the espresso back and forth with ice until it's a cloud. Then he winks. The wink costs extra.",
        page: Page::Drawing(&[("do_grind_fine", 1), ("do_lever", 1), ("do_sugar", 1), ("do_ice", 3), ("do_pull", 3)]),
        brewer: Brewer::Machine,
        wants: &[ESPRESSO[0], ESPRESSO[1], ESPRESSO[2], Add(Sugar, 1, 2), Add(Ice, 2, 4), About(Froth, 0.55, 1.0, 0.45)],
        worth: 15.0,
        fuss: 0.1,
    },
    Recipe {
        drink: Drink::Bombon,
        name: "Bombon",
        icon: "bombon",
        origin: "Valencia",
        source: Source::Traveller,
        told: "In Valencia the coffee sits on something sweet, and you're supposed to look at it for a while before you stir. I never manage.",
        page: Page::Words("First the sweet, then the bitter.\nNot the other way round.\nTwo colours, one small glass, and nothing else."),
        brewer: Brewer::Machine,
        wants: &[First(SweetMilk), Add(SweetMilk, 1, 2), ESPRESSO[0], ESPRESSO[1], ESPRESSO[2]],
        worth: 13.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::GreenLantern,
        name: "Green lantern",
        icon: "green_lantern",
        origin: "This valley",
        source: Source::Hidden(1),
        told: "",
        page: Page::Words("Impatient, they called me, because I picked them early.\nI am the fruit before the red. Give me a flower and a warm bath, no knife, no mill.\nLeave me in the warmth for ten slow breaths. But if I ever see a bubble, I turn bitter and forget how to glow."),
        brewer: Brewer::Pot,
        wants: &[Fruit(Form::Unripe), About(Coffee, 95.0, 180.0, 40.0), Add(Flower, 1, 2), About(Steeped, 6.0, 16.0, 5.0), About(Boiled, 0.0, 0.3, 1.5)],
        worth: 20.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::ForestFog,
        name: "Forest fog",
        icon: "forest_fog",
        origin: "This valley",
        source: Source::Hidden(1),
        told: "",
        page: Page::Drawing(&[("do_moon", 1), ("do_glowcap", 1), ("do_grind_medium", 1), ("do_kettle", 2), ("do_foam", 3)]),
        brewer: Brewer::Filter,
        wants: &[From(Variety::Cloud), Add(Glowcap, 1, 2), About(Size, 0.37, 0.63, 0.25), About(Spoons, 1.7, 3.2, 1.0), About(Coffee, 75.0, 140.0, 35.0), About(Milk, 25.0, 90.0, 20.0), About(Foam, 0.45, 0.9, 0.2)],
        worth: 21.0,
        fuss: 0.15,
    },
    Recipe {
        drink: Drink::LanternCoffee,
        name: "Alma's lantern coffee",
        icon: "lantern_coffee",
        origin: "Alma's own",
        source: Source::Hidden(3),
        told: "",
        page: Page::Words("Berries at the bottom, two, for the sweetness of being wrong. | Ember, roasted as dark as the way home, ground to dust, and risen three times in the sand. | One flower on top. For whoever comes back."),
        brewer: Brewer::Pot,
        wants: &[
            From(Variety::Ember),
            Roast(RoastLevel::Dark),
            First(Berry),
            Add(Berry, 2, 2),
            Add(Flower, 1, 1),
            About(Size, 0.0, 0.1, 0.22),
            About(Spoons, 0.7, 2.2, 0.9),
            About(Coffee, 45.0, 130.0, 30.0),
            About(Rises, 3.0, 3.0, 2.2),
            About(Boiled, 0.0, 0.8, 4.0),
        ],
        worth: 28.0,
        fuss: 0.3,
    },
    Recipe {
        drink: Drink::StillWater,
        name: "Still water",
        icon: "still_water",
        origin: "Kyoto, or a dream of it",
        source: Source::Friend("wren", 3),
        told: "I drank it once and have tried to paint it ever since. You could see the bottom of the cup. You could see the bottom of everything. I don't think it can be made. Here.",
        page: Page::Words("The wild one from the fog, hardly roasted at all.\nMore than for the garden, three spoons and a half, and as coarse as that. A small glass.\n\nIt hides nothing. One speck of dust and it is a puddle. One bad bean and it is a puddle that knows it."),
        brewer: Brewer::Filter,
        wants: &[From(Variety::Cloud), Roast(RoastLevel::Light), About(Size, 0.37, 0.63, 0.2), About(Spoons, 3.2, 4.0, 0.7), About(Coffee, 95.0, 130.0, 30.0)],
        worth: 46.0,
        fuss: 1.0,
    },
    Recipe {
        drink: Drink::BlackHoney,
        name: "Black honey",
        icon: "black_honey",
        origin: "Nobody admits it",
        source: Source::Friend("marlo", 3),
        told: "Ship's engineer made it. On the ship's boiler. Four spoons of dust, and it still ran, slow as honey. No kitchen machine holds out that long. His did.",
        page: Page::Words("Dust. Four spoons. Pressed flat.\nThen push, and keep pushing. It comes in a thread. Do not stop when it gets heavy.\nA third of a glass.\nNeeds a boiler with long breath."),
        brewer: Brewer::Machine,
        wants: &[About(Size, 0.0, 0.13, 0.12), About(Spoons, 3.5, 4.6, 0.6), About(Coffee, 26.0, 40.0, 9.0)],
        worth: 38.0,
        fuss: 0.6,
    },
];

impl Recipe {
    /// What is left of a cup when its flaws come through.
    fn shows(&self, purity: f32) -> f32 {
        purity.clamp(0.0, 1.0).powf(3.0 * self.fuss)
    }

    pub fn pieces(&self) -> u8 {
        if let Source::Hidden(pieces) = self.source { pieces } else { 1 }
    }
}

impl Drink {
    pub const START: [Self; 2] = [Self::Espresso, Self::Latte];

    pub fn recipe(self) -> Option<&'static Recipe> {
        RECIPES.iter().find(|r| r.drink == self)
    }

    pub fn name(self) -> &'static str {
        self.recipe().map_or("House blend", |r| r.name)
    }

    pub fn icon(self) -> &'static str {
        self.recipe().map_or("house", |r| r.icon)
    }

    pub fn worth(self) -> f32 {
        self.recipe().map_or(6.0, |r| r.worth)
    }

    /// Coffee fruit is never roasted.
    pub fn has_roast(self) -> bool {
        !matches!(self, Self::Qishr | Self::GreenLantern)
    }

    pub fn takes_milk(self) -> bool {
        self.recipe().is_some_and(|r| r.wants.iter().any(|w| matches!(w, About(Milk, lo, ..) if *lo > 0.0)))
    }
}

impl Cup {
    pub fn measure(&self, of: Trait) -> f32 {
        let coffee = self.coffee.as_ref();
        match of {
            Size => coffee.map_or(0.0, |c| c.charge.size),
            Spoons => coffee.map_or(0.0, |c| c.charge.spoons),
            Coffee => coffee.map_or(0.0, |c| c.ml),
            Rises => coffee.map_or(0.0, |c| c.rises as f32),
            Boiled => coffee.map_or(0.0, |c| c.boiled),
            Steeped => coffee.map_or(0.0, |c| c.steeped),
            Milk => self.milk,
            Foam => self.foam,
            Froth => self.froth,
        }
    }

    /// How well one wish is met, from 0 to 1.
    fn meets(&self, want: &Want) -> f32 {
        let Some(coffee) = &self.coffee else { return 0.0 };
        let yes = |yes: bool| yes as u8 as f32;
        match *want {
            About(of, lo, hi, slack) => {
                let value = self.measure(of);
                (1.0 - (lo - value).max(value - hi).max(0.0) / slack).max(0.0)
            }
            Add(extra, lo, hi) => yes((lo..=hi).contains(&self.count(extra))),
            First(extra) => yes(self.first[extra as usize] > 0),
            Fruit(form) => yes(coffee.charge.form == form),
            From(variety) => yes(coffee.charge.variety == variety),
            Roast(level) => yes(coffee.charge.roast() == level),
        }
    }

    /// How much this is the coffee of the recipe, or nothing if it is something else.
    fn likeness(&self, recipe: &Recipe) -> Option<f32> {
        let coffee = self.coffee.as_ref()?;
        let named = |extra| recipe.wants.iter().any(|w| matches!(w, Add(e, ..) if *e == extra));
        let asked = |of| recipe.wants.iter().any(|w| matches!(w, About(t, ..) if *t == of));
        let foreign = Extra::ALL.into_iter().any(|e| self.count(e) > 0 && !named(e))
            || (!asked(Milk) && self.milk > 8.0)
            || (!asked(Froth) && self.froth > 0.3)
            || (coffee.charge.is_fruit() && !recipe.wants.iter().any(|w| matches!(w, Fruit(_))))
            || (!asked(Boiled) && coffee.boiled > 2.0);
        if coffee.brewer != recipe.brewer || foreign {
            return None;
        }
        let met: Vec<f32> = recipe.wants.iter().map(|w| self.meets(w)).collect();
        let worst = met.iter().copied().fold(1.0, f32::min);
        (worst > 0.0).then(|| 0.5 * met.iter().sum::<f32>() / met.len() as f32 + 0.5 * worst)
    }

    /// What this is, and how well it was made.
    pub fn name(&self) -> (Drink, f32) {
        let best = RECIPES.iter().filter_map(|r| Some((r, self.likeness(r)?))).max_by(|a, b| a.1.total_cmp(&b.1));
        let care = self.care();
        best.map_or((Drink::House, 0.45 * care), |(recipe, likeness)| (recipe.drink, likeness * (0.4 + 0.6 * care) * recipe.shows(self.purity())))
    }

    fn purity(&self) -> f32 {
        self.coffee.map_or(0.0, |c| c.charge.purity())
    }

    fn care(&self) -> f32 {
        let coffee = self.coffee.map_or(0.0, |c| c.care);
        let mixed = if self.milk > 8.0 { 0.6 * coffee + 0.4 * self.milk_care } else { coffee };
        mixed * (1.0 - self.lost)
    }

    /// What somebody notices who drinks it.
    pub fn taste(&self, drink: Drink) -> Vec<&'static str> {
        let Some(coffee) = &self.coffee else { return vec!["There is no coffee in it."] };
        let Some(recipe) = drink.recipe() else { return vec!["Nobody has a name for this yet. It is drinkable, in its own way."] };
        let mut notes: Vec<(f32, &str)> = recipe
            .wants
            .iter()
            .filter_map(|want| {
                let About(of, lo, _, _) = *want else { return None };
                let met = self.meets(want);
                let low = self.measure(of) < lo;
                Some((met, match (of, low) {
                    (Size, true) => "Muddy, with a bitter edge.",
                    (Size, false) => "Thin and a little sour, as if it had run through too easily.",
                    (Spoons, true) => "It tastes of water that once met a bean.",
                    (Spoons, false) => "So strong that the spoon stands up.",
                    (Coffee, true) => "Gone in one sip.",
                    (Coffee, false) => "Stretched too long.",
                    (Rises, _) => "The foam on it is thin.",
                    (Boiled, true) => "It could have bubbled longer.",
                    (Boiled, false) => "It tastes boiled.",
                    (Steeped, true) => "Pale. It wanted more time in the warmth.",
                    (Steeped, false) => "Tired. It sat in the warmth too long.",
                    (Milk, true) => "The milk hardly gets a word in.",
                    (Milk, false) => "Mostly milk.",
                    (Foam, true) => "Flat on top.",
                    (Foam, false) => "More cloud than drink.",
                    (Froth, _) => "Not much froth.",
                }))
            })
            .filter(|(met, _)| *met < 0.85)
            .collect();
        if coffee.care < 0.6 {
            notes.push((coffee.care, match coffee.brewer {
                Brewer::Machine => "Harsh. The pressure went up and down like a goat.",
                Brewer::Pot => "Some of it ended up in the sand.",
                Brewer::Filter => "Half of the coffee never met the water.",
            }));
        }
        let clear = recipe.shows(self.purity());
        if clear < 0.8 {
            notes.push((clear, if coffee.charge.even < coffee.charge.quality {
                "Cloudy. There is dust among the grounds, and this coffee hides nothing."
            } else {
                "The beans have small flaws, and this coffee hides nothing."
            }));
        }
        if self.milk > 8.0 && self.milk_care < 0.6 {
            notes.push((self.milk_care, "The milk is coarse, or not quite warm, or too hot."));
        }
        if self.lost > 0.15 {
            notes.push((0.5, "A good part of it is on the floor."));
        }
        notes.sort_by(|a, b| a.0.total_cmp(&b.0));
        notes.truncate(2);
        if notes.is_empty() { vec!["Everything is where it belongs."] } else { notes.into_iter().map(|n| n.1).collect() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brew::{Brewed, Charge, Extras};

    /// A cup made exactly as the recipe wants it.
    fn ideal(recipe: &Recipe) -> Cup {
        let mut cup = Cup { milk_care: 1.0, ..Default::default() };
        let mut charge = Charge { variety: Variety::Valley, form: Form::Roasted(RoastLevel::Medium), quality: 1.0, size: 0.0, spoons: 2.0, even: 1.0 };
        let mut brewed = Brewed { charge, brewer: recipe.brewer, ml: 0.0, care: 1.0, rises: 0, boiled: 0.0, steeped: 0.0, extras: Extras::default() };
        for want in recipe.wants {
            match *want {
                About(of, lo, hi, _) => {
                    let middle = (lo + hi) / 2.0;
                    match of {
                        Size => charge.size = middle,
                        Spoons => charge.spoons = middle,
                        Coffee => brewed.ml = middle,
                        Rises => brewed.rises = middle as u8,
                        Boiled => brewed.boiled = middle,
                        Steeped => brewed.steeped = middle,
                        Milk => cup.milk = middle,
                        Foam => cup.foam = middle,
                        Froth => cup.froth = middle,
                    }
                }
                Add(extra, lo, _) => {
                    let first = recipe.wants.iter().any(|w| matches!(w, First(e) if *e == extra));
                    if first { cup.first[extra as usize] = lo } else { cup.extras[extra as usize] = lo }
                }
                First(_) => {}
                Fruit(form) => charge.form = form,
                From(variety) => charge.variety = variety,
                Roast(level) => charge.form = Form::Roasted(level),
            }
        }
        brewed.charge = charge;
        cup.coffee = Some(brewed);
        cup
    }

    #[test]
    fn every_recipe_makes_its_own_coffee_and_fits_into_the_cup() {
        for recipe in &RECIPES {
            let cup = ideal(recipe);
            let (drink, score) = cup.name();
            assert_eq!(drink, recipe.drink);
            assert!(score > 0.97, "{}: {score}", recipe.name);
            assert!(cup.volume() <= crate::brew::CUP * 1.12, "{} holds {}", recipe.name, cup.volume());
            assert_eq!(cup.taste(drink), ["Everything is where it belongs."]);
        }
    }

    #[test]
    fn a_wrong_step_makes_a_worse_cup_or_a_different_one() {
        let sand = ideal(Drink::SandCoffee.recipe().unwrap());
        let mut hasty = sand;
        hasty.coffee.as_mut().unwrap().rises = 1;
        assert_eq!(hasty.name().0, Drink::SandCoffee);
        assert!(hasty.name().1 < 0.7);
        let mut short = ideal(Drink::Espresso.recipe().unwrap());
        short.coffee.as_mut().unwrap().ml = 18.0;
        assert_eq!(short.name().0, Drink::Ristretto);
        let mut strange = sand;
        strange.add(Ice);
        assert_eq!(strange.name().0, Drink::House);
        let mut stirred = ideal(Drink::Bombon.recipe().unwrap());
        (stirred.first, stirred.extras) = (stirred.extras, stirred.first);
        assert_eq!(stirred.name().0, Drink::House);
    }

    #[test]
    fn a_simple_coffee_forgives_flaws_that_ruin_a_demanding_one() {
        let flawed = |drink: Drink, quality, even| {
            let mut cup = ideal(drink.recipe().unwrap());
            let charge = &mut cup.coffee.as_mut().unwrap().charge;
            (charge.quality, charge.even) = (quality, even);
            cup.name().1
        };
        assert!(flawed(Drink::Latte, 0.6, 0.7) > 0.95);
        assert!(flawed(Drink::StillWater, 0.75, 0.68) < 0.2);
        assert!(flawed(Drink::StillWater, 0.96, 0.98) > 0.8);
    }
}
