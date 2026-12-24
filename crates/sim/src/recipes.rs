//! Every coffee that has a name: what makes it that coffee, where its recipe turns up, and what the page says.

use coffee_text::{self as text, tr};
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
    Words,
    /// Drawn without a word: pictures, and how many of each.
    Drawing(&'static [(&'static str, u8)]),
}

pub struct Recipe {
    pub drink: Drink,
    pub icon: &'static str,
    pub source: Source,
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
        icon: "espresso",
        source: Source::Start,
        page: Page::Words,
        brewer: Brewer::Machine,
        wants: &ESPRESSO,
        worth: 8.0,
        fuss: 0.05,
    },
    Recipe {
        drink: Drink::Latte,
        icon: "latte",
        source: Source::Start,
        page: Page::Words,
        brewer: Brewer::Machine,
        wants: &espresso_and(About(Milk, 95.0, 160.0, 35.0), About(Foam, 0.18, 0.4, 0.14)),
        worth: 12.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::Cappuccino,
        icon: "cappuccino",
        source: Source::Friend("tobi", 1),
        page: Page::Drawing(&[("do_grind_fine", 1), ("do_lever", 1), ("do_foam", 3), ("do_milk", 2)]),
        brewer: Brewer::Machine,
        wants: &espresso_and(About(Milk, 80.0, 160.0, 35.0), About(Foam, 0.5, 0.78, 0.14)),
        worth: 13.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::Cortado,
        icon: "cortado",
        source: Source::Friend("wren", 1),
        page: Page::Words,
        brewer: Brewer::Machine,
        wants: &espresso_and(About(Milk, 26.0, 52.0, 18.0), About(Foam, 0.0, 0.18, 0.14)),
        worth: 12.0,
        fuss: 0.1,
    },
    Recipe {
        drink: Drink::Ristretto,
        icon: "ristretto",
        source: Source::Friend("juno", 1),
        page: Page::Words,
        brewer: Brewer::Machine,
        wants: &[About(Size, 0.0, 0.22, 0.25), About(Spoons, 2.0, 3.2, 1.0), About(Coffee, 13.0, 23.0, 7.0)],
        worth: 10.0,
        fuss: 0.2,
    },
    Recipe {
        drink: Drink::Americano,
        icon: "americano",
        source: Source::Traveller,
        page: Page::Drawing(&[("do_grind_fine", 1), ("do_lever", 1), ("do_drop", 3)]),
        brewer: Brewer::Machine,
        wants: &[ESPRESSO[0], ESPRESSO[1], ESPRESSO[2], Add(Water, 2, 3)],
        worth: 10.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::SandCoffee,
        icon: "sand_coffee",
        source: Source::Friend("marlo", 1),
        page: Page::Words,
        brewer: Brewer::Pot,
        wants: &[About(Size, 0.0, 0.1, 0.22), About(Spoons, 0.7, 1.5, 0.9), About(Coffee, 45.0, 85.0, 30.0), About(Rises, 3.0, 3.0, 2.2), About(Boiled, 0.0, 0.8, 4.0), Add(Sugar, 0, 2)],
        worth: 13.0,
        fuss: 0.1,
    },
    Recipe {
        drink: Drink::HandDrip,
        icon: "hand_drip",
        source: Source::Market(35),
        page: Page::Words,
        brewer: Brewer::Filter,
        wants: &[About(Size, 0.37, 0.63, 0.25), About(Spoons, 1.9, 2.8, 1.1), About(Coffee, 135.0, 180.0, 45.0)],
        worth: 14.0,
        fuss: 0.12,
    },
    Recipe {
        drink: Drink::IcedPhin,
        icon: "iced_phin",
        source: Source::Traveller,
        page: Page::Drawing(&[("do_sweet_milk", 1), ("do_grind_medium", 1), ("do_spoon", 3), ("do_kettle", 1), ("do_ice", 3)]),
        brewer: Brewer::Filter,
        wants: &[First(SweetMilk), Add(SweetMilk, 1, 2), About(Size, 0.4, 0.75, 0.22), About(Spoons, 2.7, 3.9, 1.0), About(Coffee, 40.0, 85.0, 30.0), Add(Ice, 2, 4)],
        worth: 15.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::PulledCoffee,
        icon: "pulled_coffee",
        source: Source::Market(50),
        page: Page::Drawing(&[("do_grind_coarse", 1), ("do_spoon", 4), ("do_kettle", 2), ("do_sweet_milk", 2), ("do_pull", 3)]),
        brewer: Brewer::Filter,
        wants: &[About(Size, 0.6, 1.0, 0.25), About(Spoons, 3.0, 5.0, 1.0), About(Coffee, 80.0, 145.0, 35.0), Add(SweetMilk, 1, 2), About(Froth, 0.55, 1.0, 0.45)],
        worth: 15.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::CafeDeOlla,
        icon: "cafe_de_olla",
        source: Source::Friend("pia", 1),
        page: Page::Words,
        brewer: Brewer::Pot,
        wants: &[About(Size, 0.75, 1.0, 0.25), About(Spoons, 1.8, 3.3, 1.0), About(Coffee, 120.0, 180.0, 40.0), Add(Cinnamon, 1, 2), Add(Sugar, 2, 3), About(Boiled, 3.0, 9.0, 4.0)],
        worth: 14.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::Buna,
        icon: "buna",
        source: Source::Friend("ilse", 1),
        page: Page::Words,
        brewer: Brewer::Pot,
        wants: &[From(Variety::Cloud), About(Size, 0.37, 0.7, 0.2), About(Spoons, 1.8, 3.3, 1.0), About(Coffee, 100.0, 180.0, 40.0), About(Boiled, 0.6, 3.0, 2.5)],
        worth: 15.0,
        fuss: 0.2,
    },
    Recipe {
        drink: Drink::Qishr,
        icon: "qishr",
        source: Source::Hidden(1),
        page: Page::Words,
        brewer: Brewer::Pot,
        wants: &[Fruit(Form::Cherry), About(Coffee, 95.0, 180.0, 40.0), Add(Cinnamon, 1, 2), Add(Sugar, 0, 1), About(Boiled, 3.0, 11.0, 4.0)],
        worth: 13.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::Shakerato,
        icon: "shakerato",
        source: Source::Traveller,
        page: Page::Drawing(&[("do_grind_fine", 1), ("do_lever", 1), ("do_sugar", 1), ("do_ice", 3), ("do_pull", 3)]),
        brewer: Brewer::Machine,
        wants: &[ESPRESSO[0], ESPRESSO[1], ESPRESSO[2], Add(Sugar, 1, 2), Add(Ice, 2, 4), About(Froth, 0.55, 1.0, 0.45)],
        worth: 15.0,
        fuss: 0.1,
    },
    Recipe {
        drink: Drink::Bombon,
        icon: "bombon",
        source: Source::Traveller,
        page: Page::Words,
        brewer: Brewer::Machine,
        wants: &[First(SweetMilk), Add(SweetMilk, 1, 2), ESPRESSO[0], ESPRESSO[1], ESPRESSO[2]],
        worth: 13.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::GreenLantern,
        icon: "green_lantern",
        source: Source::Hidden(1),
        page: Page::Words,
        brewer: Brewer::Pot,
        wants: &[Fruit(Form::Unripe), About(Coffee, 95.0, 180.0, 40.0), Add(Flower, 1, 2), About(Steeped, 6.0, 16.0, 5.0), About(Boiled, 0.0, 0.3, 1.5)],
        worth: 20.0,
        fuss: 0.0,
    },
    Recipe {
        drink: Drink::ForestFog,
        icon: "forest_fog",
        source: Source::Hidden(1),
        page: Page::Drawing(&[("do_moon", 1), ("do_glowcap", 1), ("do_grind_medium", 1), ("do_kettle", 2), ("do_foam", 3)]),
        brewer: Brewer::Filter,
        wants: &[From(Variety::Cloud), Add(Glowcap, 1, 2), About(Size, 0.37, 0.63, 0.25), About(Spoons, 1.7, 3.2, 1.0), About(Coffee, 75.0, 140.0, 35.0), About(Milk, 25.0, 90.0, 20.0), About(Foam, 0.45, 0.9, 0.2)],
        worth: 21.0,
        fuss: 0.15,
    },
    Recipe {
        drink: Drink::LanternCoffee,
        icon: "lantern_coffee",
        source: Source::Hidden(3),
        page: Page::Words,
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
        icon: "still_water",
        source: Source::Friend("wren", 3),
        page: Page::Words,
        brewer: Brewer::Filter,
        wants: &[From(Variety::Cloud), Roast(RoastLevel::Light), About(Size, 0.37, 0.63, 0.2), About(Spoons, 3.2, 4.0, 0.7), About(Coffee, 95.0, 130.0, 30.0)],
        worth: 46.0,
        fuss: 1.0,
    },
    Recipe {
        drink: Drink::BlackHoney,
        icon: "black_honey",
        source: Source::Friend("marlo", 3),
        page: Page::Words,
        brewer: Brewer::Machine,
        wants: &[About(Size, 0.0, 0.13, 0.12), About(Spoons, 3.5, 4.6, 0.6), About(Coffee, 26.0, 40.0, 9.0)],
        worth: 38.0,
        fuss: 0.6,
    },
];

impl Recipe {
    pub fn name(&self) -> &'static str {
        text::name("recipe", self.drink)
    }

    pub fn origin(&self) -> &'static str {
        text::said("recipe", self.drink, "origin")
    }

    /// What somebody says who hands the page over.
    pub fn told(&self) -> &'static str {
        text::said("recipe", self.drink, "told")
    }

    /// What somebody wrote on the page.
    pub fn words(&self) -> &'static str {
        text::said("recipe", self.drink, "page")
    }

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
        text::name("recipe", self)
    }

    /// Under which name the first cup is remembered.
    pub fn memory(self) -> String {
        format!("{self:?}")
    }

    pub fn icon(self) -> &'static str {
        self.recipe().map_or("house", |r| r.icon)
    }

    pub fn worth(self) -> f32 {
        self.recipe().map_or(6.0, |r| r.worth)
    }

    /// Coffee fruit is never roasted.
    pub fn is_iced(self) -> bool {
        matches!(self, Self::IcedPhin | Self::Shakerato)
    }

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
        let Some(coffee) = &self.coffee else { return vec![tr!("taste-empty")] };
        let Some(recipe) = drink.recipe() else { return vec![tr!("taste-nameless")] };
        let mut notes: Vec<(f32, &str)> = recipe
            .wants
            .iter()
            .filter_map(|want| {
                let About(of, lo, _, _) = *want else { return None };
                let met = self.meets(want);
                let low = self.measure(of) < lo;
                Some((met, match (of, low) {
                    (Size, true) => tr!("taste-too-fine"),
                    (Size, false) => tr!("taste-too-coarse"),
                    (Spoons, true) => tr!("taste-few-spoons"),
                    (Spoons, false) => tr!("taste-many-spoons"),
                    (Coffee, true) => tr!("taste-short"),
                    (Coffee, false) => tr!("taste-long"),
                    (Rises, _) => tr!("taste-rises"),
                    (Boiled, true) => tr!("taste-boiled-short"),
                    (Boiled, false) => tr!("taste-boiled-long"),
                    (Steeped, true) => tr!("taste-steeped-short"),
                    (Steeped, false) => tr!("taste-steeped-long"),
                    (Milk, true) => tr!("taste-little-milk"),
                    (Milk, false) => tr!("taste-much-milk"),
                    (Foam, true) => tr!("taste-little-foam"),
                    (Foam, false) => tr!("taste-much-foam"),
                    (Froth, _) => tr!("taste-froth"),
                }))
            })
            .filter(|(met, _)| *met < 0.85)
            .collect();
        if coffee.care < 0.6 {
            notes.push((coffee.care, match coffee.brewer {
                Brewer::Machine => tr!("taste-machine"),
                Brewer::Pot => tr!("taste-pot"),
                Brewer::Filter => tr!("taste-filter"),
            }));
        }
        let clear = recipe.shows(self.purity());
        if clear < 0.8 {
            notes.push((clear, if coffee.charge.even < coffee.charge.quality {
                tr!("taste-dust")
            } else {
                tr!("taste-flaws")
            }));
        }
        if self.milk > 8.0 && self.milk_care < 0.6 {
            notes.push((self.milk_care, tr!("taste-coarse-milk")));
        }
        if self.lost > 0.15 {
            notes.push((0.5, tr!("taste-spilled")));
        }
        notes.sort_by(|a, b| a.0.total_cmp(&b.0));
        notes.truncate(2);
        if notes.is_empty() { vec![tr!("taste-perfect")] } else { notes.into_iter().map(|n| n.1).collect() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brew::{Brewed, Charge, Extras};

    #[test]
    fn whoever_shares_a_recipe_has_a_story_to_it() {
        let shared: Vec<&Recipe> = RECIPES.iter().filter(|r| matches!(r.source, Source::Friend(..) | Source::Traveller)).collect();
        assert!(shared.len() > 5 && shared.iter().all(|r| !r.told().is_empty()));
    }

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
            assert!(score > 0.97, "{}: {score}", recipe.name());
            assert!(cup.volume() <= crate::brew::CUP * 1.12, "{} holds {}", recipe.name(), cup.volume());
            assert_eq!(cup.taste(drink), [tr!("taste-perfect")]);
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
