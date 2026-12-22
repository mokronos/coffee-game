//! Everything that is saved, and the rules for changing it.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    beans::{Beans, Form, Pantry, RoastLevel, Variety},
    farm::{Bed, Bush, Plot, RIPE},
    guests::{Coffee, Drink, Verdict},
    rng::Rng,
};

pub const MILK_PRICE: u32 = 2;
pub const BATCH: u32 = 12;
const WAKE_UP: f32 = 6.0;
const MIDNIGHT: f32 = 24.0;
const WILD_DAYS: u8 = 3;
const HELPER_QUALITY: f32 = 0.65;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Upgrade {
    WideCan,
    PreciseGrinder,
    SecondBed,
    SecondRow,
    ThirdBed,
    ThirdRow,
    Sprinkler,
    AutoRake,
    AutoMill,
    AutoRoaster,
}

impl Upgrade {
    pub const ALL: [Self; 10] = [
        Self::WideCan, Self::SecondBed, Self::SecondRow, Self::PreciseGrinder, Self::ThirdRow, Self::ThirdBed, Self::Sprinkler, Self::AutoRake,
        Self::AutoMill, Self::AutoRoaster,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::WideCan => "Wide watering can",
            Self::PreciseGrinder => "Precise grinder",
            Self::SecondBed => "Second drying bed",
            Self::SecondRow => "Second field row",
            Self::ThirdBed => "Third drying bed",
            Self::ThirdRow => "Third field row",
            Self::Sprinkler => "Sprinklers",
            Self::AutoRake => "Clockwork rake",
            Self::AutoMill => "Mill helper",
            Self::AutoRoaster => "Self-stirring roaster",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Self::WideCan => "Waters the neighbours too.",
            Self::PreciseGrinder => "Slows down close to the right dose.",
            Self::SecondBed | Self::ThirdBed => "Dry another batch at the same time.",
            Self::SecondRow | Self::ThirdRow => "Five more plots.",
            Self::Sprinkler => "Waters every plot each morning.",
            Self::AutoRake => "Turns drying beans for you.",
            Self::AutoMill => "Washes one handful an hour. Not as careful as you.",
            Self::AutoRoaster => "Roasts one handful an hour. Not as careful as you.",
        }
    }

    pub fn price(self) -> u32 {
        match self {
            Self::WideCan => 60,
            Self::SecondBed => 70,
            Self::SecondRow => 90,
            Self::PreciseGrinder => 110,
            Self::ThirdBed => 150,
            Self::ThirdRow => 180,
            Self::Sprinkler => 320,
            Self::AutoRake => 260,
            Self::AutoMill => 420,
            Self::AutoRoaster => 550,
        }
    }

    pub fn requires(self) -> Option<Self> {
        match self {
            Self::ThirdBed => Some(Self::SecondBed),
            Self::ThirdRow => Some(Self::SecondRow),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ware {
    Milk,
    Seed(Variety),
    Upgrade(Upgrade),
}

impl Ware {
    pub fn price(self) -> u32 {
        match self {
            Self::Milk => MILK_PRICE,
            Self::Seed(variety) => variety.seed_price(),
            Self::Upgrade(upgrade) => upgrade.price(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default)]
pub struct Today {
    pub cups: u32,
    pub earned: u32,
    pub tips: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Game {
    pub day: u32,
    pub hour: f32,
    pub coins: u32,
    pub milk: u32,
    pub seeds: BTreeMap<u8, u32>,
    pub pantry: Pantry,
    pub plots: Vec<Plot>,
    /// Days until each wild bush is ripe again.
    pub wild: [u8; 4],
    pub beds: Vec<Bed>,
    pub upgrades: BTreeSet<Upgrade>,
    pub friendship: BTreeMap<String, u32>,
    pub open: bool,
    pub cup: Option<Coffee>,
    pub today: Today,
    pub rng: Rng,
    helper_hours: f32,
}

impl Game {
    /// A small shop with a head start: a few roasted beans, ripe bushes and pocket money.
    pub fn new(seed: u64) -> Self {
        let bush = |growth| Plot { bush: Some(Bush { variety: Variety::Valley, growth }), watered: false };
        let mut pantry = Pantry::default();
        pantry.add(Beans { variety: Variety::Valley, form: Form::Roasted(RoastLevel::Medium), quality: 0.55, amount: 5 });
        Self {
            day: 1,
            hour: WAKE_UP,
            coins: 20,
            milk: 4,
            seeds: BTreeMap::from([(Variety::Valley as u8, 1)]),
            pantry,
            plots: vec![bush(RIPE), bush(RIPE), bush(3), bush(2), Plot::default()],
            wild: [0, 0, 1, 2],
            beds: vec![Bed::default()],
            upgrades: BTreeSet::new(),
            friendship: BTreeMap::new(),
            open: false,
            cup: None,
            today: Today::default(),
            rng: Rng::new(seed),
            helper_hours: 0.0,
        }
    }

    pub fn has(&self, upgrade: Upgrade) -> bool {
        self.upgrades.contains(&upgrade)
    }

    pub fn is_daylight(&self) -> bool {
        (6.0..19.0).contains(&self.hour)
    }

    /// Moves the clock. The day waits at midnight until you go to bed.
    pub fn pass(&mut self, hours: f32) {
        let hours = hours.min(MIDNIGHT - self.hour).max(0.0);
        self.hour += hours;
        if self.is_daylight() {
            self.dry(hours);
        }
        self.helper_hours += hours;
        while self.helper_hours >= 1.0 {
            self.helper_hours -= 1.0;
            self.help();
        }
    }

    fn dry(&mut self, hours: f32) {
        let rake = self.has(Upgrade::AutoRake);
        for bed in &mut self.beds {
            if rake && bed.wants_turning() {
                bed.turn();
            }
            bed.dry(hours);
        }
    }

    fn help(&mut self) {
        let handful = |form| move |f: Form| f == form;
        if self.has(Upgrade::AutoMill)
            && let Some(stack) = self.pantry.stacks(handful(Form::Cherry)).first()
        {
            self.wash(stack.variety, 3, HELPER_QUALITY);
        }
        if self.has(Upgrade::AutoRoaster)
            && let Some(stack) = self.pantry.stacks(handful(Form::Green)).first()
        {
            self.roast(stack.variety, 3, stack.variety.best_roast(), HELPER_QUALITY);
        }
    }

    pub fn sleep(&mut self) {
        self.day += 1;
        self.hour = WAKE_UP;
        self.open = false;
        self.cup = None;
        self.today = Today::default();
        self.plots.iter_mut().for_each(Plot::night);
        if self.has(Upgrade::Sprinkler) {
            self.plots.iter_mut().for_each(|p| p.watered = true);
        }
        self.wild.iter_mut().for_each(|days| *days = days.saturating_sub(1));
    }

    pub fn seeds(&self, variety: Variety) -> u32 {
        self.seeds.get(&(variety as u8)).copied().unwrap_or(0)
    }

    pub fn plant(&mut self, plot: usize, variety: Variety) -> bool {
        let left = self.seeds(variety);
        if left == 0 || self.plots[plot].bush.is_some() {
            return false;
        }
        self.seeds.insert(variety as u8, left - 1);
        self.plots[plot].bush = Some(Bush { variety, growth: 0 });
        true
    }

    /// Waters a plot and, with the wide can, its neighbours. Returns the plots that got wet.
    pub fn water(&mut self, plot: usize) -> Vec<usize> {
        let reach = self.has(Upgrade::WideCan) as usize;
        let row = plot / 5 * 5;
        let wet: Vec<usize> = (plot.saturating_sub(reach).max(row)..=(plot + reach).min(row + 4)).filter(|&i| !self.plots[i].watered).collect();
        wet.iter().for_each(|&i| self.plots[i].watered = true);
        wet
    }

    pub fn harvest(&mut self, plot: usize, amount: u32, quality: f32) {
        let Some(bush) = self.plots[plot].bush else { return };
        self.plots[plot].harvested();
        self.pantry.add(Beans { variety: bush.variety, form: Form::Cherry, quality, amount });
    }

    pub fn harvest_wild(&mut self, bush: usize, amount: u32, quality: f32) {
        self.wild[bush] = WILD_DAYS;
        self.pantry.add(Beans { variety: Variety::Cloud, form: Form::Cherry, quality, amount });
    }

    pub fn wash(&mut self, variety: Variety, most: u32, care: f32) {
        if let Some(beans) = self.pantry.take(variety, Form::Cherry, most) {
            self.pantry.add(Beans { form: Form::Washed, quality: beans.quality * care, ..beans });
        }
    }

    pub fn spread(&mut self, bed: usize, variety: Variety) -> bool {
        let Some(beans) = self.pantry.take(variety, Form::Washed, Bed::CAPACITY) else { return false };
        self.beds[bed].spread(beans);
        true
    }

    pub fn collect(&mut self, bed: usize) -> Option<Beans> {
        let beans = self.beds[bed].collect()?;
        self.pantry.add(beans);
        Some(beans)
    }

    pub fn roast(&mut self, variety: Variety, most: u32, level: RoastLevel, score: f32) {
        if let Some(beans) = self.pantry.take(variety, Form::Green, most) {
            let quality = beans.quality * (0.35 + 0.65 * score);
            self.pantry.add(Beans { form: Form::Roasted(level), quality, ..beans });
        }
    }

    pub fn can_brew(&self, drink: Drink) -> bool {
        self.pantry.count(|f| matches!(f, Form::Roasted(_))) > 0 && (drink == Drink::Espresso || self.milk > 0)
    }

    /// Takes the ingredients for one cup and returns the quality of the beans.
    pub fn use_ingredients(&mut self, variety: Variety, roast: RoastLevel, drink: Drink) -> Option<f32> {
        if drink == Drink::Latte && self.milk == 0 {
            return None;
        }
        let beans = self.pantry.take(variety, Form::Roasted(roast), 1)?;
        if drink == Drink::Latte {
            self.milk -= 1;
        }
        Some(beans.quality)
    }

    pub fn paid(&mut self, verdict: &Verdict, villager: Option<&str>) {
        self.coins += verdict.price + verdict.tip;
        self.today.cups += 1;
        self.today.earned += verdict.price;
        self.today.tips += verdict.tip;
        if let Some(id) = villager {
            *self.friendship.entry(id.into()).or_default() += verdict.friendship;
        }
    }

    pub fn wares(&self) -> Vec<Ware> {
        let seeds = Variety::ALL.map(Ware::Seed);
        let upgrades = Upgrade::ALL.into_iter().filter(|&u| !self.has(u) && u.requires().is_none_or(|r| self.has(r)));
        [Ware::Milk].into_iter().chain(seeds).chain(upgrades.map(Ware::Upgrade)).collect()
    }

    pub fn buy(&mut self, ware: Ware) -> bool {
        if self.coins < ware.price() || matches!(ware, Ware::Upgrade(u) if self.has(u)) {
            return false;
        }
        self.coins -= ware.price();
        match ware {
            Ware::Milk => self.milk += 1,
            Ware::Seed(variety) => *self.seeds.entry(variety as u8).or_default() += 1,
            Ware::Upgrade(upgrade) => {
                self.upgrades.insert(upgrade);
                match upgrade {
                    Upgrade::SecondRow | Upgrade::ThirdRow => self.plots.extend([Plot::default(); 5]),
                    Upgrade::SecondBed | Upgrade::ThirdBed => self.beds.push(Bed::default()),
                    _ => {}
                }
            }
        }
        true
    }

    /// The most useful thing to do now, for players who are not sure.
    pub fn advice(&self) -> &'static str {
        let count = |form: Form| self.pantry.count(|f| f == form);
        let roasted = self.pantry.count(|f| matches!(f, Form::Roasted(_)));
        if self.cup.is_some() {
            return "Bring the cup to your guest.";
        }
        if self.hour >= 20.0 {
            return "It's getting late. Sleep in your cottage to start a new day.";
        }
        if !self.open && roasted > 0 && self.hour < 18.0 {
            return "You have roasted beans. Turn the sign by the terrace to open the cafe.";
        }
        if self.beds.iter().any(Bed::is_dry) {
            return "The beans on the patio are dry. Collect them.";
        }
        if self.beds.iter().any(Bed::wants_turning) && !self.has(Upgrade::AutoRake) {
            return "The drying beans want to be turned.";
        }
        if self.plots.iter().any(Plot::is_ripe) {
            return "There are ripe cherries in the field. Pick them.";
        }
        if self.plots.iter().any(Plot::is_thirsty) {
            return "Water the bushes so they grow overnight.";
        }
        if count(Form::Cherry) > 0 {
            return "Wash your cherries at the water mill by the river.";
        }
        if count(Form::Washed) > 0 && self.beds.iter().any(|b| b.beans.is_none()) {
            return "Spread the washed beans on a drying bed.";
        }
        if count(Form::Green) > 0 {
            return "Roast your green beans in the yard next to the cafe.";
        }
        if self.open && roasted > 0 {
            return "Take orders at the counter, then brew at the machine.";
        }
        if self.wild.contains(&0) {
            return "Wild coffee grows in the cloud forest, up the stairs.";
        }
        if self.beds.iter().any(|b| b.beans.is_some()) {
            return "The beans are drying. A good moment to visit the market.";
        }
        "Buy seeds at the market across the bridge."
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{guests::{Visitor, judge}, latte::Star};

    #[test]
    fn cherries_become_a_paid_cup() {
        let mut game = Game::new(1);
        game.pantry = Pantry::default();
        game.harvest(0, 10, 0.95);
        game.wash(Variety::Valley, BATCH, 1.0);
        assert!(game.spread(0, Variety::Valley));
        while !game.beds[0].is_dry() {
            game.pass(0.25);
            if game.beds[0].wants_turning() {
                game.beds[0].turn();
            }
        }
        assert!(game.hour < 19.0, "a morning harvest dries the same day");
        game.collect(0).unwrap();
        game.roast(Variety::Valley, BATCH, RoastLevel::Medium, 1.0);
        let beans = game.use_ingredients(Variety::Valley, RoastLevel::Medium, Drink::Latte).unwrap();
        assert!(beans > 0.85);
        let cup = Coffee { drink: Drink::Latte, variety: Variety::Valley, roast: RoastLevel::Medium, beans, shot: 0.9, art: Star::Gold };
        let guest = Visitor::random(&mut game.rng);
        let coins = game.coins;
        game.paid(&judge(&cup, &guest.taste, 0.0), None);
        assert!(game.coins > coins + 10);
        assert_eq!(game.pantry.count(|f| matches!(f, Form::Roasted(_))), 9);
        assert_eq!(game.milk, 3);
    }

    #[test]
    fn upgrades_unlock_in_order_and_only_once() {
        let mut game = Game::new(1);
        game.coins = 1000;
        let row = |g: &Game, u| g.wares().contains(&Ware::Upgrade(u));
        assert!(!row(&game, Upgrade::ThirdRow));
        assert!(game.buy(Ware::Upgrade(Upgrade::SecondRow)));
        assert!(row(&game, Upgrade::ThirdRow) && !row(&game, Upgrade::SecondRow));
        assert!(!game.buy(Ware::Upgrade(Upgrade::SecondRow)));
        assert_eq!(game.plots.len(), 10);
    }

    #[test]
    fn helpers_work_slowly_and_worse_than_you() {
        let mut game = Game::new(1);
        game.pantry = Pantry::default();
        game.upgrades.insert(Upgrade::AutoRoaster);
        game.pantry.add(Beans { variety: Variety::Ember, form: Form::Green, quality: 0.9, amount: 12 });
        game.pass(2.0);
        let roasted = game.pantry.stacks(|f| f == Form::Roasted(RoastLevel::Dark));
        assert_eq!(roasted[0].amount, 6);
        assert!(roasted[0].quality < 0.75);
    }

    #[test]
    fn the_wide_can_stays_in_its_row() {
        let mut game = Game::new(1);
        game.coins = 1000;
        game.buy(Ware::Upgrade(Upgrade::SecondRow));
        game.buy(Ware::Upgrade(Upgrade::WideCan));
        assert_eq!(game.water(4), [3, 4]);
        assert_eq!(game.water(5), [5, 6]);
    }

    #[test]
    fn a_save_survives_the_round_trip() {
        let mut game = Game::new(3);
        game.buy(Ware::Milk);
        game.water(0);
        game.paid(&judge(&Coffee { drink: Drink::Espresso, variety: Variety::Ember, roast: RoastLevel::Dark, beans: 1.0, shot: 1.0, art: Star::None }, &crate::guests::VILLAGERS[4].taste, 0.0), Some("marlo"));
        let saved = serde_json::to_string(&game).unwrap();
        let mut loaded: Game = serde_json::from_str(&saved).unwrap();
        assert_eq!(serde_json::to_string(&loaded).unwrap(), saved);
        loaded.sleep();
        assert_eq!(loaded.day, 2);
    }
}
