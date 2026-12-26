//! Everything that is saved, and the rules for changing it.

use coffee_text::{self as text};
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    boons::Boon,
    beans::{Beans, Form, Pantry, RoastLevel, Variety},
    belts::{self, Belt, Line},
    decor::{self, Kind, Piece},
    errands::{BOARD, ERRANDS, FINE_CUP, Want},
    farm::{Air, Bed, Bush, Plot, RIPE},
    gear::{Gear, Part, evenness},
    guests::{Coffee, GIFT_LEVEL, GIFTS, Gift, Table, Taste, VILLAGERS, Verdict, Villager, judge},
    latte::Star,
    look::Look,
    material::Material,
    matter::{Fire, Loose},
    pack::Packed,
    pastimes::Bather,
    pottery::{Body, CLAY_PER_POT, COALING, Glaze, Kiln, Vessel, WOOD_PER_FIRING},
    recipes::{Drink, RECIPES, Recipe, Source},
    brew::{Charge, Cup, Extra},
    rng::Rng,
    share::Companion,
    skills::{Growth, Perk, Skill, Stat, Which},
    stash::{Cask, Emptied},
    story::Wish,
    weather::Omens,
};

pub const MILK_PRICE: u32 = 2;
pub const BATCH: u32 = 12;
const WAKE_UP: f32 = 6.0;
const MIDNIGHT: f32 = 24.0;
/// Which page lies in which hiding place on the map.
pub const HIDDEN: [Drink; 6] = [Drink::Qishr, Drink::GreenLantern, Drink::ForestFog, Drink::LanternCoffee, Drink::LanternCoffee, Drink::LanternCoffee];
const WILD_DAYS: u8 = 3;
const HELPER_QUALITY: f32 = 0.65;
/// Nights until a felled tree or an opened rock can be worked again.
const TREE_DAYS: u8 = 4;
const ROCK_DAYS: u8 = 3;
const CRYSTAL_DAYS: u8 = 7;
const LAST_ORDER: f32 = 18.5;
/// How likely a bush with compost grows twice in a night, and for how many nights compost and ash last.
const RICH: f32 = 0.6;
const FOOD: [(Material, u8); 2] = [(Material::Compost, 4), (Material::Ash, 2)];
/// Compost that comes of one cherry, one roasted portion of beans and one cup.
const PULP: f32 = 0.17;
const CHAFF: f32 = 0.05;
const GROUNDS: f32 = 0.25;
/// Burnt portions of beans that make a piece of charcoal.
const BURNT: u32 = 4;
/// Nobody can fall asleep before this hour.
pub const BEDTIME: f32 = 19.0;
const ERRAND_FRIENDSHIP: u32 = 15;
/// From this quality on a cup counts as really good.
const GOOD_CUP: f32 = 0.75;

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
    Pot,
    Filter,
    Jugs,
    Mirror,
}

impl Upgrade {
    pub const ALL: [Self; 14] = [
        Self::Pot, Self::Filter, Self::Jugs, Self::WideCan, Self::SecondBed, Self::SecondRow, Self::PreciseGrinder, Self::ThirdRow, Self::ThirdBed, Self::Mirror, Self::Sprinkler,
        Self::AutoRake, Self::AutoMill, Self::AutoRoaster,
    ];

    pub fn name(self) -> &'static str {
        text::name("upgrade", self)
    }


    pub fn about(self) -> &'static str {
        text::said("upgrade", self, "about")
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
            Self::Pot => 45,
            Self::Filter => 60,
            Self::Jugs => 40,
            Self::Mirror => 120,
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
    Material(Material),
    Upgrade(Upgrade),
    /// A recipe page.
    Page(Drink),
    /// The market buys this cup from the shelf.
    Sell(usize),
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Today {
    pub cups: u32,
    pub earned: u32,
    pub tips: u32,
}

/// Counted over the whole game.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Record {
    pub cups: u32,
    pub best_art: u8,
    /// Best cup of each variety.
    pub best: [f32; 3],
}

/// The best cup of one kind, as your own note next to the recipe.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Best {
    pub score: f32,
    pub cup: Cup,
}

fn first_pages() -> BTreeMap<Drink, u8> {
    Drink::START.into_iter().map(|d| (d, 1)).collect()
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
    pub(crate) helper_hours: f32,
    #[serde(default)]
    pub(crate) materials: BTreeMap<Material, u32>,
    /// Forged tools and parts of machines.
    #[serde(default)]
    pub(crate) gear: BTreeMap<Part, Gear>,
    #[serde(default)]
    pub pack: Vec<Packed>,
    #[serde(default)]
    pub pockets: Vec<Material>,
    /// What lies around in the valley until somebody packs it.
    #[serde(default)]
    pub loose: Vec<Loose>,
    /// Places where something was picked up today.
    #[serde(default)]
    pub(crate) gathered: BTreeSet<usize>,
    #[serde(default)]
    pub kiln: Kiln,
    #[serde(default)]
    pub cupboard: Vec<Vessel>,
    #[serde(default = "decor::starting")]
    pub decor: Vec<Piece>,
    /// Furniture that stands nowhere yet.
    #[serde(default)]
    pub storage: Vec<Piece>,
    /// Notes on the board, as places in `ERRANDS`.
    #[serde(default)]
    pub board: Vec<usize>,
    #[serde(default)]
    pub record: Record,
    #[serde(default)]
    pub granted: BTreeSet<Wish>,
    /// Neighbours who were here today.
    #[serde(default)]
    pub visited: BTreeSet<String>,
    #[serde(default)]
    pub(crate) gifts: BTreeSet<String>,
    /// Things that have been explained once.
    #[serde(default)]
    pub(crate) known: BTreeSet<String>,
    #[serde(default)]
    pub intro_seen: bool,
    #[serde(default)]
    pub festival_seen: bool,
    /// Recipe pages that have turned up, and how many pieces of each.
    #[serde(default = "first_pages")]
    pub(crate) pages: BTreeMap<Drink, u8>,
    #[serde(default)]
    pub made: BTreeMap<Drink, Best>,
    /// Hiding places that have been looked into.
    #[serde(default)]
    pub(crate) searched: BTreeSet<usize>,
    #[serde(default)]
    pub skills: Growth,
    /// Nights until felled trees have grown back.
    #[serde(default)]
    pub(crate) stumps: BTreeMap<usize, u8>,
    #[serde(default)]
    pub(crate) rubble: BTreeMap<usize, u8>,
    #[serde(default)]
    pub belts: Vec<Belt>,
    /// Been in the hot spring today, which clears the head.
    #[serde(default)]
    pub bathed: bool,
    /// Things that were touched today, by their place on the map.
    #[serde(default)]
    pub(crate) touched: BTreeSet<usize>,
    #[serde(default)]
    pub bather: Bather,
    /// How often things were done that needed explaining at first.
    #[serde(default)]
    pub(crate) habits: BTreeMap<String, u8>,
    #[serde(default)]
    pub fires: Vec<Fire>,
    /// The number of the last thing that was dropped.
    #[serde(default)]
    pub(crate) last_id: u32,
    /// Skins, chaff and grounds that are not enough for a compost yet.
    #[serde(default)]
    pub(crate) scraps: f32,
    /// The drum of the roaster has a hole.
    #[serde(default)]
    pub leaky: bool,
    /// Crates and sacks that somebody has emptied, and beans that rest in barrels.
    #[serde(default)]
    pub(crate) emptied: Vec<Emptied>,
    #[serde(default)]
    pub(crate) casks: Vec<Cask>,
    #[serde(default)]
    pub(crate) keepsakes: BTreeSet<usize>,
    #[serde(default)]
    pub(crate) omens: Omens,
    #[serde(default)]
    pub(crate) boons: Vec<(Boon, f32)>,
    /// Stumps that have lost the axe that stuck in them.
    #[serde(default)]
    pub(crate) pulled: Vec<(i32, i32)>,
    #[serde(default)]
    pub look: Look,
    /// Everybody who has ever played along here, by the key of their computer.
    #[serde(default)]
    pub companions: BTreeMap<String, Companion>,
}

impl Game {
    /// A small shop with a head start: a few roasted beans, ripe bushes and pocket money.
    pub fn new(seed: u64) -> Self {
        let bush = |growth| Plot { bush: Some(Bush { variety: Variety::Valley, growth }), ..Plot::default() };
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
            materials: BTreeMap::new(),
            gear: BTreeMap::new(),
            pack: Vec::new(),
            pockets: Vec::new(),
            loose: Vec::new(),
            gathered: BTreeSet::new(),
            kiln: Kiln::default(),
            cupboard: Vec::new(),
            decor: decor::starting(),
            storage: Vec::new(),
            board: vec![0, 7],
            record: Record::default(),
            granted: BTreeSet::new(),
            visited: BTreeSet::new(),
            gifts: BTreeSet::new(),
            known: BTreeSet::new(),
            intro_seen: false,
            festival_seen: false,
            pages: first_pages(),
            made: BTreeMap::new(),
            searched: BTreeSet::new(),
            skills: Growth::default(),
            stumps: BTreeMap::new(),
            rubble: BTreeMap::new(),
            belts: Vec::new(),
            bathed: false,
            touched: BTreeSet::new(),
            bather: Bather::default(),
            habits: BTreeMap::new(),
            fires: Vec::new(),
            last_id: 0,
            scraps: 0.0,
            leaky: false,
            emptied: Vec::new(),
            casks: Vec::new(),
            keepsakes: BTreeSet::new(),
            omens: Omens::default(),
            boons: Vec::new(),
            pulled: Vec::new(),
            look: Look::default(),
            companions: BTreeMap::new(),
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
        if self.is_daylight() || self.knows_how(Perk::EveningSun) && (19.0..21.0).contains(&self.hour) {
            self.dry(hours);
        }
        self.kiln.pass(hours);
        self.burn_fires(hours);
        if self.rain() > 0.3 {
            self.plots.iter_mut().for_each(|p| p.watered = true);
        }
        self.live(hours);
        self.work(hours);
    }

    /// What time does to one player and not to the valley.
    pub fn live(&mut self, hours: f32) {
        self.wear_off(hours);
        if let Some(cup) = &mut self.cup {
            cup.cool(hours);
        }
        self.look_up();
    }

    /// Everything that machines do by themselves.
    fn work(&mut self, hours: f32) {
        if self.knows_how(Perk::OwnHands) {
            return;
        }
        let pace = (1.0 + self.stat(Stat::Helpers)) * if self.knows_how(Perk::Clockwork) { 2.0 } else { 1.0 };
        self.carry(hours * pace);
        self.helper_hours += hours * pace;
        while self.helper_hours >= 1.0 {
            self.helper_hours -= 1.0;
            self.help();
        }
    }

    fn helper_quality(&self) -> f32 {
        HELPER_QUALITY + (1.0 - HELPER_QUALITY) * self.stat(Stat::HelperCare).min(0.8)
    }

    /// Loads the belts, moves their crates and empties them at the other end.
    fn carry(&mut self, hours: f32) {
        let quality = self.helper_quality();
        let mut belts = std::mem::take(&mut self.belts);
        for belt in belts.iter_mut().filter(|b| b.running) {
            let free = self.beds.iter().filter(|b| b.beans.is_none()).count();
            let mut load = |form| self.pantry.stacks(|f| f == form).first().and_then(|s| self.pantry.take(s.variety, form, BATCH));
            let cargo = match belt.line {
                _ if !belt.has_room() => None,
                Line::FieldToMill => load(Form::Cherry),
                Line::MillToPatio if free > belt.crates.len() => load(Form::Washed),
                Line::MillToPatio => None,
                Line::PatioToRoaster => self.beds.iter_mut().find_map(Bed::collect),
            };
            if let Some(beans) = cargo {
                belt.load(beans);
            }
            let room = if belt.line == Line::MillToPatio { free } else { usize::MAX };
            for beans in belt.pass(hours, room) {
                match belt.line {
                    Line::FieldToMill => {
                        self.pantry.add(Beans { form: Form::Washed, quality: beans.quality * quality, ..beans });
                        self.compost(PULP * beans.amount as f32);
                    }
                    Line::MillToPatio => {
                        if let Some(bed) = self.beds.iter_mut().find(|b| b.beans.is_none()) {
                            bed.spread(beans);
                        }
                    }
                    Line::PatioToRoaster if self.upgrades.contains(&Upgrade::AutoRoaster) => {
                        let roasted = Beans { form: Form::Roasted(beans.variety.best_roast()), quality: beans.quality * (0.35 + 0.65 * quality), ..beans };
                        self.pantry.add(roasted);
                    }
                    Line::PatioToRoaster => self.pantry.add(beans),
                }
            }
        }
        self.belts = belts;
    }

    pub fn belt(&self, line: Line) -> Option<&Belt> {
        self.belts.iter().find(|b| b.line == line)
    }

    /// The mill can only wash by itself once it has its bucket ladder.
    pub fn may_lay(&self, line: Line) -> bool {
        self.belt(line).is_none() && (line != Line::FieldToMill || self.has(Upgrade::AutoMill))
    }

    /// Wood and copper that a belt along these steps takes.
    pub fn lay(&mut self, line: Line, steps: &[(f32, f32)]) -> bool {
        let path = belts::tidy(steps);
        let pieces = belts::cost(belts::length(&path));
        let ready = self.may_lay(line) && path.len() > 1 && self.take_materials(&[(Material::Wood, pieces), (Material::Copper, pieces)]);
        if ready {
            self.belts.push(Belt::new(line, path));
            self.skills.first(&line.memory(), 40.0);
        }
        ready
    }

    /// Rolls a belt up again. What lies on it goes back into the bags, and so does the material.
    pub fn roll_up(&mut self, line: Line) {
        let Some(i) = self.belts.iter().position(|b| b.line == line) else { return };
        let belt = self.belts.remove(i);
        belt.crates.iter().for_each(|c| self.pantry.add(c.beans));
        let pieces = belts::cost(belt.length());
        self.add_materials(Material::Wood, pieces);
        self.add_materials(Material::Copper, pieces);
    }

    pub fn stat(&self, stat: Stat) -> f32 {
        self.skills.stat(stat) + self.boost(stat)
    }

    pub fn knows_how(&self, perk: Perk) -> bool {
        self.skills.has(perk)
    }

    pub(crate) fn chance(&mut self, share: f32) -> bool {
        share > 0.0 && self.rng.unit() < share
    }

    /// Learns from doing something and returns how well it turned out in the end.
    pub fn practise(&mut self, skill: Skill, least: f32, most: f32, score: f32) -> f32 {
        let hollow = self.knows_how(Perk::Clockwork) && matches!(skill, Skill::Washing | Skill::Roasting);
        if !hollow {
            let fresh = if self.bathed { 1.25 } else { 1.0 } + self.boost(Stat::Wisdom);
            self.skills.practise(skill, (least + (most - least) * score) * fresh);
        }
        self.skills.polish(skill, score)
    }

    /// Whether this was the first bath of the day.
    pub fn bathe(&mut self) -> bool {
        let first = !self.bathed;
        if first {
            self.bathed = true;
            self.skills.live(6.0);
        }
        first
    }

    /// Whether this was the first visit.
    pub fn go_over_the_falls(&mut self) {
        self.skills.first("went over the waterfall", 40.0);
    }

    pub fn visit(&mut self, area: &str) -> bool {
        self.skills.first(area, 25.0)
    }

    pub fn unlearn(&mut self, which: Which, node: usize) -> bool {
        self.materials(Material::Crystal) > 0 && self.skills.give_back(which, node) && self.take_materials(&[(Material::Crystal, 1)])
    }

    pub fn last_order(&self) -> f32 {
        if self.knows_how(Perk::NightOwl) { 23.0 } else { LAST_ORDER }
    }

    pub fn can_fell(&self, tree: usize) -> bool {
        !self.stumps.contains_key(&tree)
    }

    pub fn can_open(&self, rock: usize) -> bool {
        !self.rubble.contains_key(&rock)
    }

    /// A tree came down. Returns what now lies on the ground.
    pub fn fell(&mut self, tree: usize, what: Material, score: f32) -> Vec<(Material, u32)> {
        self.stumps.insert(tree, TREE_DAYS);
        self.practise(Skill::Woodcutting, 8.0, 18.0, score);
        let wood = ((2.0 + 3.0 * score) * (1.0 + self.stat(Stat::Timber))).round() as u32;
        let mut haul = vec![(what, wood)];
        if self.knows_how(Perk::Crown) {
            haul.extend([(Material::Berry, 1), (Material::Flower, 1)]);
        }
        haul
    }

    /// A rock broke, with what fell out of it in one piece.
    pub fn open_rock(&mut self, rock: usize, what: Material, (stone, ore, crystal): (u32, u32, u32), score: f32) -> Vec<(Material, u32)> {
        self.rubble.insert(rock, if what == Material::Crystal { CRYSTAL_DAYS } else { ROCK_DAYS });
        if what == Material::Crystal {
            self.skills.first("brought down a crystal", 25.0);
        }
        self.practise(Skill::Mining, 8.0, 18.0, score);
        let more = 1.0 + self.stat(Stat::Ore);
        let haul: Vec<_> = [(Material::Stone, (stone as f32 * more).round() as u32), (what, (ore as f32 * more).round() as u32), (Material::Crystal, crystal)]
            .into_iter()
            .filter(|h| h.1 > 0)
            .collect();
        haul
    }

    fn dry(&mut self, hours: f32) {
        let rake = self.has(Upgrade::AutoRake) && !self.knows_how(Perk::OwnHands);
        let sky = self.sky();
        let air = Air {
            sun: (1.0 + self.stat(Stat::Sun)) * (1.0 - sky.rain) * (1.0 - 0.45 * sky.cloud) * (1.0 - 0.4 * sky.fog) * (1.0 + 0.7 * sky.heat + 0.4 * sky.wind),
            stillness: if self.knows_how(Perk::LazyBeans) { 0.5 } else { 1.0 } * (1.0 - sky.rain) * (1.0 - 0.75 * sky.wind),
            spoiling: (1.0 - self.stat(Stat::Fresh).min(0.9)) * (1.0 + 0.5 * sky.heat),
        };
        for bed in &mut self.beds {
            if rake && bed.wants_turning() {
                bed.turn();
            }
            bed.dry(hours, air);
        }
    }

    fn help(&mut self) {
        let handful = |form| move |f: Form| f == form;
        if self.has(Upgrade::AutoMill)
            && let Some(stack) = self.pantry.stacks(handful(Form::Cherry)).first()
        {
            self.wash_beans(stack.variety, 3, self.helper_quality());
        }
        if self.has(Upgrade::AutoRoaster)
            && let Some(stack) = self.pantry.stacks(handful(Form::Green)).first()
        {
            self.roast_beans(stack.variety, 3, stack.variety.best_roast(), self.helper_quality());
        }
    }

    pub fn can_sleep(&self) -> bool {
        self.hour >= BEDTIME
    }

    pub fn sleep(&mut self) {
        self.wake();
        self.night();
    }

    /// What a night does to one player.
    pub fn wake(&mut self) {
        self.skills.live(12.0);
        self.bathed = false;
        self.cup = None;
        self.boons.clear();
        self.bather.wake();
    }

    /// What it does to the valley.
    pub fn night(&mut self) {
        let wake_up = if self.knows_how(Perk::NightOwl) { 9.0 } else { WAKE_UP };
        self.kiln.pass(MIDNIGHT - self.hour + wake_up);
        if self.knows_how(Perk::NightShift) {
            self.work(4.0);
        }
        self.day += 1;
        self.hour = wake_up;
        self.open = false;
        self.today = Today::default();
        self.grow();
        self.tend_fires();
        if self.has(Upgrade::Sprinkler) || self.knows_how(Perk::RainDance) && self.day.is_multiple_of(2) {
            self.plots.iter_mut().for_each(|p| p.watered = true);
        }
        let wild = if self.knows_how(Perk::WildHeart) { WILD_DAYS } else { 1 };
        self.wild.iter_mut().for_each(|days| *days = days.saturating_sub(wild));
        for healing in [&mut self.stumps, &mut self.rubble] {
            healing.retain(|_, days| {
                *days -= 1;
                *days > 0
            });
        }
        self.gathered.clear();
        self.touched.clear();
        self.visited.clear();
        if self.board.len() < BOARD {
            let new: Vec<usize> = (0..ERRANDS.len()).filter(|i| self.board.iter().all(|&j| ERRANDS[j].who != ERRANDS[*i].who)).collect();
            self.board.push(self.rng.choose(&new));
        }
    }

    fn grow(&mut self) {
        let (deep, twice, dew) = (self.knows_how(Perk::DryFarming), self.stat(Stat::Growth), self.stat(Stat::Dew));
        for i in 0..self.plots.len() {
            let wet = self.plots[i].watered || deep;
            self.plots[i].watered = wet;
            self.plots[i].night();
            let rich = self.plots[i].rich > 0 && self.chance(RICH);
            self.plots[i].rich = self.plots[i].rich.saturating_sub(1);
            if wet && (rich || self.chance(twice)) {
                self.plots[i].watered = true;
                self.plots[i].night();
            }
            self.plots[i].watered = wet && self.chance(dew);
        }
    }

    pub fn is_lying_there(&self, place: usize, material: Material) -> bool {
        (self.knows_how(Perk::EverySeason) || self.blows_in(material) || material.turns_up(place, self.day, self.stat(Stat::Finds))) && !self.gathered.contains(&place)
    }

    pub fn gather(&mut self, place: usize, material: Material) -> u32 {
        if !self.is_lying_there(place, material) {
            return 0;
        }
        self.gathered.insert(place);
        let more = self.chance(self.stat(Stat::Gather)) as u32 + self.knows_how(Perk::DeepPockets) as u32;
        let amount = material.found(&mut self.rng) + more;
        self.practise(Skill::Foraging, 5.0, 5.0, 1.0);
        amount
    }

    pub fn knows(&self, thing: &str) -> bool {
        self.known.contains(thing)
    }

    pub fn learn(&mut self, thing: &str) {
        self.known.insert(thing.into());
    }

    fn pot_cost(body: Body, glaze: Glaze) -> Vec<(Material, u32)> {
        [(body.material(), CLAY_PER_POT)].into_iter().chain(glaze.material().map(|m| (m, 1))).collect()
    }

    pub fn kiln_room(&self) -> usize {
        if self.knows_how(Perk::BigKiln) { 2 * Kiln::ROOM } else { Kiln::ROOM }
    }

    /// Puts a cup from the wheel into the kiln. Returns how good it is.
    pub fn shape(&mut self, vessel: Vessel) -> f32 {
        let least = if self.knows_how(Perk::Kintsugi) { 0.55 } else { 0.0 };
        let quality = self.practise(Skill::Pottery, 10.0, 24.0, vessel.quality).max(least);
        self.kiln.pots.push(Vessel { quality, ..vessel });
        quality
    }

    pub fn can_throw(&self, body: Body, glaze: Glaze) -> bool {
        self.kiln.has_room(self.kiln_room()) && Self::pot_cost(body, glaze).iter().all(|&(m, n)| self.materials(m) >= n)
    }

    pub fn take_clay(&mut self, body: Body, glaze: Glaze) -> bool {
        self.kiln.has_room(self.kiln_room()) && self.use_materials(&Self::pot_cost(body, glaze))
    }

    pub fn has_wood_for_kiln(&self) -> bool {
        self.materials(Material::Wood) >= WOOD_PER_FIRING
    }

    pub fn can_make_charcoal(&self) -> bool {
        self.kiln.pots.is_empty() && self.kiln.hours_left.is_none() && self.materials(Material::Wood) >= COALING
    }

    /// Shuts wood into the kiln without any air.
    pub fn make_charcoal(&mut self) -> bool {
        let ready = self.can_make_charcoal() && self.take_materials(&[(Material::Wood, COALING)]);
        if ready {
            self.kiln.logs = COALING;
            self.kiln.light();
        }
        ready
    }

    pub fn light_kiln(&mut self) -> bool {
        let ready = !self.kiln.pots.is_empty() && self.kiln.hours_left.is_none() && self.take_materials(&[(Material::Wood, WOOD_PER_FIRING)]);
        if ready {
            self.kiln.light();
        }
        ready
    }

    /// The cups go to the shelf, charcoal and ash into the store.
    pub fn open_kiln(&mut self) -> (Vec<Vessel>, Vec<(Material, u32)>) {
        if !self.kiln.is_finished() {
            return Default::default();
        }
        let (cups, left) = self.kiln.open();
        self.cupboard.extend(&cups);
        cups.iter().for_each(|cup| _ = self.skills.first(&cup.memory(), 8.0));
        left.into_iter().for_each(|(material, amount)| self.add_materials(material, amount));
        (cups, left.to_vec())
    }

    pub fn can_build(&self, kind: Kind) -> bool {
        kind.cost().iter().all(|&(m, n)| self.materials(m) >= n)
    }

    pub fn take_wood(&mut self, kind: Kind) -> bool {
        let ready = self.use_materials(kind.cost());
        if ready && self.knows_how(Perk::Offcuts) {
            self.add_materials(Material::Wood, 1);
        }
        ready
    }

    /// Puts a finished piece of furniture into the store room. Returns how good it is.
    pub fn build(&mut self, kind: Kind, color: u8, score: f32) -> f32 {
        let least = if self.knows_how(Perk::MasterJoint) { 0.75 } else { 0.0 };
        let quality = self.practise(Skill::Carpentry, 10.0, 24.0, score).max(least);
        self.storage.push(Piece { kind, color, quality, x: 0, y: 0 });
        quality
    }

    pub fn charm(&self) -> f32 {
        let gallery = if self.knows_how(Perk::Gallery) { self.cupboard.len().min(12) as f32 } else { 0.0 };
        decor::charm(&self.decor) * (1.0 + self.stat(Stat::Charm)) + gallery
    }

    pub fn can_fulfil(&self, note: usize) -> bool {
        let Some(&errand) = self.board.get(note) else { return false };
        match ERRANDS[errand].want {
            Want::Material(material, amount) => self.materials(material) >= amount,
            Want::Roasted(variety, level, amount) => self.pantry.stacks(|f| f == Form::Roasted(level)).iter().any(|b| b.variety == variety && b.amount >= amount),
            Want::Vessel(glaze) => self.spare_vessel(glaze).is_some(),
        }
    }

    /// The plainest cup that is still good enough to give away.
    fn spare_vessel(&self, glaze: Glaze) -> Option<usize> {
        let fine = self.cupboard.iter().enumerate().filter(|(_, v)| v.glaze == glaze && v.quality >= FINE_CUP);
        fine.min_by(|a, b| a.1.price().cmp(&b.1.price())).map(|(i, _)| i)
    }

    /// Hands over what a note asks for.
    pub fn fulfil(&mut self, note: usize) -> bool {
        if !self.can_fulfil(note) {
            return false;
        }
        let errand = &ERRANDS[self.board.remove(note)];
        match errand.want {
            Want::Material(material, amount) => _ = self.take_materials(&[(material, amount)]),
            Want::Roasted(variety, level, amount) => _ = self.pantry.take(variety, Form::Roasted(level), amount),
            Want::Vessel(glaze) => _ = self.spare_vessel(glaze).map(|i| self.cupboard.remove(i)),
        }
        self.coins += errand.coins;
        self.befriend(errand.who, ERRAND_FRIENDSHIP);
        true
    }

    pub fn hearts(&self, villager: &str) -> usize {
        Villager::friendship_level(self.friendship.get(villager).copied().unwrap_or(0))
    }

    pub fn befriend(&mut self, villager: &str, points: u32) {
        let points = points as f32 * (1.0 + self.stat(Stat::Friends));
        *self.friendship.entry(villager.into()).or_default() += points.round() as u32;
    }

    /// A present that a friend has been waiting to hand over.
    pub fn gift_from(&mut self, villager: &str) -> Option<&'static Gift> {
        if self.hearts(villager) < GIFT_LEVEL || self.gifts.contains(villager) {
            return None;
        }
        let gift = GIFTS.iter().find(|g| g.who == villager)?;
        self.gifts.insert(villager.into());
        self.storage.push(Piece { kind: gift.kind, color: gift.color, quality: 1.0, x: 0, y: 0 });
        Some(gift)
    }

    /// How far a wish has come, up to its goal.
    pub fn progress(&self, wish: Wish) -> u32 {
        let done = match wish {
            Wish::Cups => self.record.cups,
            Wish::Coffees => self.record.best.iter().filter(|q| **q >= GOOD_CUP).count() as u32,
            Wish::Star => (self.record.best_art == Star::Diamond as u8) as u32,
            Wish::Shelf => self.cupboard.len() as u32,
            Wish::Place => self.charm() as u32,
            Wish::Friends => VILLAGERS.iter().filter(|v| self.hearts(v.id) >= 3).count() as u32,
        };
        done.min(wish.goal())
    }

    /// Ticks off the next wish that has come true. It stays true from then on.
    pub fn grant(&mut self) -> Option<Wish> {
        let wish = Wish::ALL.into_iter().find(|w| !self.granted.contains(w) && self.progress(*w) >= w.goal())?;
        self.granted.insert(wish);
        Some(wish)
    }

    /// What everybody learns from a wish that has come true.
    pub fn rejoice(&mut self) {
        self.skills.live(80.0);
    }

    pub fn can_light_lanterns(&self) -> bool {
        self.granted.len() == Wish::ALL.len() && !self.festival_seen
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
        self.plots[plot].bush = Some(Bush { variety, growth: self.knows_how(Perk::Mulch) as u8 });
        self.practise(Skill::Gardening, 5.0, 5.0, 1.0);
        true
    }

    /// Waters a plot and, with the wide can, its neighbours. Returns the plots that got wet.
    pub fn water(&mut self, plot: usize) -> Vec<usize> {
        let reach = self.has(Upgrade::WideCan) as usize;
        let row = plot / 5 * 5;
        let wet: Vec<usize> = (plot.saturating_sub(reach).max(row)..=(plot + reach).min(row + 4)).filter(|&i| !self.plots[i].watered).collect();
        wet.iter().for_each(|&i| self.plots[i].watered = true);
        self.practise(Skill::Gardening, 0.0, 2.0, wet.len() as f32);
        wet
    }

    /// What the plants would get to eat.
    pub fn plant_food(&self) -> Option<Material> {
        FOOD.into_iter().map(|f| f.0).find(|&m| self.materials(m) > 0)
    }

    pub fn feed(&mut self, plot: usize) -> Option<Material> {
        let (food, nights) = FOOD.into_iter().find(|f| self.materials(f.0) > 0)?;
        self.take_materials(&[(food, 1)]);
        self.plots[plot].rich = nights;
        self.practise(Skill::Gardening, 2.0, 2.0, 1.0);
        Some(food)
    }

    /// Red cherries with their quality, and green ones, which are something else.
    pub fn harvest(&mut self, plot: usize, (red, quality): (u32, f32), green: u32) {
        let Some(bush) = self.plots[plot].bush.filter(|_| self.plots[plot].is_ripe()) else { return };
        self.plots[plot].harvested();
        self.store(bush.variety, (red, quality), green);
    }

    pub fn harvest_wild(&mut self, bush: usize, red: (u32, f32), green: u32) {
        if self.wild[bush] > 0 {
            return;
        }
        self.wild[bush] = WILD_DAYS;
        self.store(Variety::Cloud, red, green);
    }

    fn store(&mut self, variety: Variety, (red, quality): (u32, f32), green: u32) {
        let quality = if red > 0 { self.practise(Skill::Picking, 3.0, 3.0 + 1.5 * red as f32, quality) } else { quality };
        let more = self.stat(Stat::Cherries);
        let red = red + (0..red).filter(|_| self.chance(more)).count() as u32;
        let red = if self.knows_how(Perk::DryFarming) { (red as f32 * 0.75).ceil() as u32 } else { red };
        self.pantry.add(Beans { variety, form: Form::Cherry, quality, amount: red });
        self.pantry.add(Beans { variety, form: Form::Unripe, quality: 0.9, amount: green });
    }

    /// Washes a batch by hand. Returns how carefully, with everything learned so far.
    pub fn wash(&mut self, variety: Variety, care: f32) -> f32 {
        let care = self.practise(Skill::Washing, 8.0, 20.0, care);
        self.wash_beans(variety, BATCH, care);
        care
    }

    fn wash_beans(&mut self, variety: Variety, most: u32, care: f32) {
        if let Some(beans) = self.pantry.take(variety, Form::Cherry, most) {
            self.pantry.add(Beans { form: Form::Washed, quality: beans.quality * care, ..beans });
            self.compost(PULP * beans.amount as f32);
        }
    }

    pub fn spread(&mut self, bed: usize, variety: Variety) -> bool {
        let Some(beans) = self.pantry.take(variety, Form::Washed, Bed::CAPACITY) else { return false };
        self.beds[bed].spread(beans);
        self.practise(Skill::Drying, 3.0, 3.0, 1.0);
        true
    }

    pub fn rake(&mut self, bed: usize) {
        self.beds[bed].turn();
        self.practise(Skill::Drying, 4.0, 4.0, 1.0);
    }

    pub fn collect(&mut self, bed: usize) -> Option<Beans> {
        let beans = self.beds[bed].collect()?;
        self.pantry.add(beans);
        self.practise(Skill::Drying, 2.0, 10.0, beans.quality);
        Some(beans)
    }

    /// Roasts a batch by hand, of which a share burned to charcoal. Returns how well, with everything learned so far.
    pub fn roast(&mut self, variety: Variety, level: RoastLevel, score: f32, burnt: f32) -> f32 {
        let score = self.practise(Skill::Roasting, 8.0, 22.0, score);
        let whole = self.pantry.stacks(|f| f == Form::Green).iter().filter(|b| b.variety == variety).map(|b| b.amount.min(BATCH)).sum::<u32>().min(BATCH);
        let burnt = (burnt * whole as f32).round() as u32;
        if let Some(lost) = self.pantry.take(variety, Form::Green, burnt) {
            self.add_materials(Material::Charcoal, lost.amount.div_ceil(BURNT));
        }
        self.roast_beans(variety, whole - burnt, level, score);
        score
    }

    fn roast_beans(&mut self, variety: Variety, most: u32, level: RoastLevel, score: f32) {
        if most > 0
            && let Some(beans) = self.pantry.take(variety, Form::Green, most)
        {
            let quality = beans.quality * (0.35 + 0.65 * score);
            self.pantry.add(Beans { form: Form::Roasted(level), quality, ..beans });
            self.compost(CHAFF * beans.amount as f32);
        }
    }

    /// Lays a piece of fuel into the roaster.
    pub fn stoke(&mut self, fuel: Material) -> bool {
        self.take_materials(&[(fuel, 1)])
    }

    /// Sweeps out the hearth of the roaster: whole pieces that burned, and those that are left.
    pub fn sweep_roaster(&mut self, burned: u32, left: u32) {
        self.add_materials(Material::Ash, burned);
        self.add_materials(Material::Charcoal, left);
    }

    /// The drum gave way. A forged one runs into the ash and can be picked up as metal, the old zinc one stays with a hole.
    pub fn melt_drum(&mut self) -> Option<Gear> {
        let gear = self.gear.remove(&Part::Drum);
        match gear {
            Some(gear) => self.melt_down(Part::Drum, gear.metal),
            None => self.leaky = true,
        }
        gear
    }

    /// What closes the hole in the old drum.
    pub fn patch(&self) -> Option<Material> {
        [Material::Brick, Material::Clay, Material::Kaolin, Material::Stone].into_iter().find(|&m| self.materials(m) > 0)
    }

    pub fn mend_drum(&mut self) -> Option<Material> {
        let patch = self.patch()?;
        self.leaky = !self.take_materials(&[(patch, 1)]);
        Some(patch)
    }

    /// Puts one portion of beans into the grinder, or a handful of cherries into the pot.
    pub fn take_charge(&mut self, variety: Variety, form: Form) -> Option<Charge> {
        let beans = self.pantry.take(variety, form, 1)?;
        let again = self.stat(Stat::Frugal) + if self.knows_how(Perk::SecondPortion) { 0.25 } else { 0.0 };
        if self.chance(again) {
            self.pantry.add(beans);
        }
        self.compost(GROUNDS);
        let spoons = if matches!(form, Form::Cherry | Form::Unripe) { 2.0 } else { 0.0 };
        let even = if spoons > 0.0 { 1.0 } else { evenness(self.gear(Part::Burrs)) };
        Some(Charge { variety, form, quality: beans.quality, size: 0.0, spoons, even })
    }

    /// Sugar, cinnamon, ice and water are always there. The rest comes from the bags.
    pub fn has_extra(&self, extra: Extra) -> bool {
        match extra {
            Extra::SweetMilk => self.milk > 0,
            Extra::Berry => self.materials(Material::Berry) > 0,
            Extra::Flower => self.materials(Material::Flower) > 0,
            Extra::Glowcap => self.materials(Material::Glowcap) > 0,
            _ => true,
        }
    }

    pub fn take_extra(&mut self, extra: Extra) -> bool {
        match extra {
            Extra::SweetMilk => self.take_milk(),
            Extra::Berry => self.take_materials(&[(Material::Berry, 1)]),
            Extra::Flower => self.take_materials(&[(Material::Flower, 1)]),
            Extra::Glowcap => self.take_materials(&[(Material::Glowcap, 1)]),
            _ => true,
        }
    }

    /// Puts something back that was taken for nothing.
    pub fn return_extra(&mut self, extra: Extra) {
        match extra {
            Extra::SweetMilk => self.milk += 1,
            Extra::Berry => self.add_materials(Material::Berry, 1),
            Extra::Flower => self.add_materials(Material::Flower, 1),
            Extra::Glowcap => self.add_materials(Material::Glowcap, 1),
            _ => {}
        }
    }

    pub fn take_milk(&mut self) -> bool {
        let enough = self.milk > 0;
        self.milk -= (enough && !self.chance(self.stat(Stat::Frugal))) as u32;
        enough
    }

    /// Takes the finished cup off the bench. Tells what it is and whether it is the first of its kind.
    pub fn finish(&mut self, cup: Cup) -> Option<(Coffee, bool)> {
        let brewed = cup.coffee?;
        let (drink, score) = cup.name();
        let score = self.practise(Skill::Brewing, 5.0, 16.0, score);
        if drink != Drink::House {
            self.skills.first(&drink.memory(), 40.0);
        }
        let charge = brewed.charge;
        let coffee = Coffee { drink, variety: charge.variety, roast: charge.roast(), beans: charge.quality, shot: score, art: cup.art.0, heat: cup.heat() };
        let new = drink != Drink::House && !self.made.contains_key(&drink);
        if drink != Drink::House && self.made.get(&drink).is_none_or(|best| best.score < score) {
            self.made.insert(drink, Best { score, cup });
        }
        self.cup = Some(coffee);
        Some((coffee, new))
    }

    pub fn has_page(&self, recipe: &Recipe) -> bool {
        self.pages.get(&recipe.drink).is_some_and(|&n| n >= recipe.pieces())
    }

    pub fn pieces(&self, drink: Drink) -> u8 {
        self.pages.get(&drink).copied().unwrap_or(0)
    }

    pub fn add_page(&mut self, drink: Drink) {
        *self.pages.entry(drink).or_default() += 1;
    }

    /// What guests may ask for: what you have made before, and what everybody expects of a cafe.
    pub fn menu(&self) -> Vec<Drink> {
        RECIPES.iter().map(|r| r.drink).filter(|d| Drink::START.contains(d) || self.made.contains_key(d)).collect()
    }

    /// A recipe that this friend is ready to share.
    pub fn told_by_friend(&mut self, villager: &str) -> Option<&'static Recipe> {
        let hearts = self.hearts(villager);
        let recipe = RECIPES.iter().find(|r| matches!(r.source, Source::Friend(who, level) if who == villager && hearts >= level) && !self.has_page(r))?;
        self.add_page(recipe.drink);
        Some(recipe)
    }

    pub fn told_by_traveller(&mut self) -> Option<&'static Recipe> {
        let unknown: Vec<&Recipe> = RECIPES.iter().filter(|r| r.source == Source::Traveller && !self.has_page(r)).collect();
        if unknown.is_empty() || self.rng.unit() > 0.45 {
            return None;
        }
        let recipe = self.rng.choose(&unknown);
        self.add_page(recipe.drink);
        Some(recipe)
    }

    pub fn is_hidden(&self, place: usize) -> bool {
        place < HIDDEN.len() && !self.searched.contains(&place)
    }

    /// Looks into a hiding place.
    pub fn search(&mut self, place: usize) -> Option<&'static Recipe> {
        if !self.is_hidden(place) {
            return None;
        }
        self.searched.insert(place);
        self.skills.live(20.0);
        self.add_page(HIDDEN[place]);
        HIDDEN[place].recipe()
    }

    /// The cup from the shelf that this guest would enjoy most.
    fn best_vessel(&self, drink: Drink, taste: &Taste) -> Option<Vessel> {
        let joy = |v: &Vessel| v.delight(drink) + if Some(v.glaze) == taste.glaze { 0.8 } else { 0.0 };
        self.cupboard.iter().max_by(|a, b| joy(a).total_cmp(&joy(b))).copied()
    }

    /// Hands the cup to a guest and takes the money.
    pub fn serve(&mut self, taste: &Taste, waited: f32, villager: Option<&str>) -> Option<(Verdict, Option<Vessel>)> {
        let cup = self.cup.take()?;
        let vessel = self.best_vessel(cup.drink, taste);
        let waited = match () {
            _ if self.knows_how(Perk::SlowCoffee) => 0.0,
            _ if self.knows_how(Perk::WarmWelcome) => (waited - 60.0).max(0.0),
            _ => waited,
        } * (1.0 - self.stat(Stat::Patience).min(0.8));
        let mut verdict = judge(&cup, taste, waited, Table { vessel, charm: self.charm() });
        self.settle(&mut verdict, &cup, taste);
        self.practise(Skill::Hosting, 6.0, 14.0, verdict.joy);
        self.coins += verdict.price + verdict.tip;
        self.today.cups += 1;
        self.today.earned += verdict.price;
        self.today.tips += verdict.tip;
        self.record.cups += 1;
        self.record.best_art = self.record.best_art.max(cup.art as u8);
        let best = &mut self.record.best[cup.variety as usize];
        *best = best.max((cup.beans + cup.shot) / 2.0);
        if let Some(id) = villager {
            self.befriend(id, verdict.friendship);
        }
        Some((verdict, vessel))
    }

    /// What has been learned about prices, tips and friends.
    fn settle(&self, verdict: &mut Verdict, cup: &Coffee, taste: &Taste) {
        let mut price = 1.0 + self.stat(Stat::Price);
        let mut tip = 1.0 + self.stat(Stat::Tips);
        let mut friends = 1;
        if self.knows_how(Perk::Purist) {
            price *= if cup.drink.takes_milk() { 0.67 } else { 1.33 };
        }
        if self.knows_how(Perk::HouseSpecial) && !Drink::START.contains(&cup.drink) {
            price *= 1.2;
        }
        if self.knows_how(Perk::SlowCoffee) {
            tip *= 1.5;
        }
        if self.knows_how(Perk::NightOwl) && self.hour >= 19.0 {
            tip *= 2.0;
        }
        if self.knows_how(Perk::Regulars) && cup.drink == taste.drink {
            friends *= 2;
        }
        if self.knows_how(Perk::OnTheHouse) && (self.record.cups + 1).is_multiple_of(5) {
            (price, tip, friends) = (0.0, 0.0, friends * 4);
        }
        verdict.price = (verdict.price as f32 * price).round() as u32;
        verdict.tip = (verdict.tip as f32 * tip).round() as u32;
        verdict.friendship *= friends;
    }

    pub fn price(&self, ware: Ware) -> u32 {
        let full = self.full_price(ware);
        let off = match ware {
            Ware::Sell(_) => 0.0,
            Ware::Upgrade(_) if self.knows_how(Perk::Tinker) => 0.25 + self.stat(Stat::Haggle),
            _ => self.stat(Stat::Haggle),
        };
        (full as f32 * (1.0 - off)).ceil() as u32
    }

    fn full_price(&self, ware: Ware) -> u32 {
        match ware {
            Ware::Milk => MILK_PRICE,
            Ware::Seed(variety) => variety.seed_price(),
            Ware::Material(material) => if material == Material::Wood { 4 } else { 5 },
            Ware::Upgrade(upgrade) => upgrade.price(),
            Ware::Page(drink) => drink.recipe().map_or(0, |r| if let Source::Market(price) = r.source { price } else { 0 }),
            Ware::Sell(i) => self.cupboard.get(i).map_or(0, Vessel::price),
        }
    }

    pub fn wares(&self) -> Vec<Ware> {
        let seeds = Variety::ALL.map(Ware::Seed);
        let upgrades = Upgrade::ALL.into_iter().filter(|&u| !self.has(u) && u.requires().is_none_or(|r| self.has(r)));
        let materials = [Material::Wood, Material::Stone].map(Ware::Material);
        let pages = RECIPES.iter().filter(|r| matches!(r.source, Source::Market(_)) && !self.has_page(r)).map(|r| Ware::Page(r.drink));
        [Ware::Milk].into_iter().chain(seeds).chain(materials).chain(pages).chain(upgrades.map(Ware::Upgrade)).chain((0..self.cupboard.len()).map(Ware::Sell)).collect()
    }

    pub fn trade(&mut self, ware: Ware) -> bool {
        let price = self.price(ware);
        if let Ware::Sell(i) = ware {
            self.cupboard.remove(i);
            self.coins += price;
            return true;
        }
        if self.coins < price || matches!(ware, Ware::Upgrade(u) if self.has(u)) {
            return false;
        }
        self.coins -= price;
        match ware {
            Ware::Milk => self.milk += 1,
            Ware::Seed(variety) => *self.seeds.entry(variety as u8).or_default() += 1,
            Ware::Material(material) => self.add_materials(material, 1),
            Ware::Upgrade(upgrade) => {
                self.upgrades.insert(upgrade);
                match upgrade {
                    Upgrade::SecondRow | Upgrade::ThirdRow => self.plots.extend([Plot::default(); 5]),
                    Upgrade::SecondBed | Upgrade::ThirdBed => self.beds.push(Bed::default()),
                    _ => {}
                }
            }
            Ware::Page(drink) => self.add_page(drink),
            Ware::Sell(_) => {}
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{brew::{Brewed, Brewer}, guests::Visitor, pottery::Shape};

    fn cup() -> Coffee {
        Coffee { drink: Drink::Latte, variety: Variety::Valley, roast: RoastLevel::Medium, beans: 0.9, shot: 0.9, art: Star::Gold, heat: Coffee::fresh() }
    }

    #[test]
    fn cherries_become_a_paid_cup() {
        let mut game = Game::new(1);
        game.pantry = Pantry::default();
        game.harvest(0, (10, 0.95), 2);
        game.wash(Variety::Valley, 1.0);
        assert!(game.spread(0, Variety::Valley));
        while !game.beds[0].is_dry() {
            game.pass(0.25);
            if game.beds[0].wants_turning() {
                game.beds[0].turn();
            }
        }
        assert!(game.hour < 19.0, "a morning harvest dries the same day");
        game.collect(0).unwrap();
        game.roast(Variety::Valley, RoastLevel::Medium, 1.0, 0.0);
        let mut charge = game.take_charge(Variety::Valley, Form::Roasted(RoastLevel::Medium)).unwrap();
        assert!(charge.quality > 0.85);
        (charge.size, charge.spoons) = (0.2, 2.5);
        let mut mug = Cup::default();
        mug.pour_in(Brewed { charge, brewer: Brewer::Machine, ml: 36.0, care: 0.9, rises: 0, boiled: 0.0, steeped: 0.0, extras: Default::default() });
        let (coffee, new) = game.finish(mug).unwrap();
        assert!(coffee.drink == Drink::Espresso && new && !game.finish(mug).unwrap().1);
        let menu = game.menu();
        let guest = Visitor::random(&mut game.rng, &menu);
        let coins = game.coins;
        game.serve(&guest.taste, 0.0, None).unwrap();
        assert!(game.coins > coins + 10 && game.cup.is_none());
        assert_eq!(game.pantry.count(|f| matches!(f, Form::Roasted(_))), 9);
        assert_eq!(game.pantry.count(|f| f == Form::Unripe), 2);
    }

    #[test]
    fn upgrades_unlock_in_order_and_only_once() {
        let mut game = Game::new(1);
        game.coins = 1000;
        let row = |g: &Game, u| g.wares().contains(&Ware::Upgrade(u));
        assert!(!row(&game, Upgrade::ThirdRow));
        assert!(game.trade(Ware::Upgrade(Upgrade::SecondRow)));
        assert!(row(&game, Upgrade::ThirdRow) && !row(&game, Upgrade::SecondRow));
        assert!(!game.trade(Ware::Upgrade(Upgrade::SecondRow)));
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
        game.trade(Ware::Upgrade(Upgrade::SecondRow));
        game.trade(Ware::Upgrade(Upgrade::WideCan));
        assert_eq!(game.water(4), [3, 4]);
        assert_eq!(game.water(5), [5, 6]);
    }

    #[test]
    fn clay_becomes_a_cup_on_the_shelf_overnight() {
        let mut game = Game::new(1);
        game.add_materials(Material::Clay, 2);
        game.add_materials(Material::Berry, 1);
        assert!(!game.take_clay(Body::Porcelain, Glaze::Rose) && game.take_clay(Body::Earthenware, Glaze::Rose));
        assert_eq!(game.materials(Material::Berry), 0);
        game.kiln.pots.push(Vessel { shape: Shape::Bowl, body: Body::Earthenware, glaze: Glaze::Rose, quality: 0.8 });
        assert!(!game.light_kiln());
        game.add_materials(Material::Wood, 2);
        assert!(game.light_kiln() && game.open_kiln().0.is_empty());
        game.hour = 22.0;
        game.sleep();
        assert_eq!(game.open_kiln().0.len(), 1);
        assert_eq!((game.materials(Material::Charcoal), game.materials(Material::Ash)), (1, 1));
        assert_eq!(game.progress(Wish::Shelf), 1);
    }

    #[test]
    fn finds_are_gone_until_tomorrow() {
        let mut game = Game::new(1);
        assert!(game.gather(9, Material::Clay) >= 2);
        assert_eq!(game.gather(9, Material::Clay), 0);
        game.sleep();
        assert!(game.gather(9, Material::Clay) >= 2);
        let days = (1..200).filter(|&day| Material::Flower.turns_up(3, day, 0.0)).count();
        assert!((80..140).contains(&days), "{days}");
    }

    #[test]
    fn a_favour_pays_and_makes_friends() {
        let mut game = Game::new(1);
        assert!(!game.fulfil(0));
        game.add_materials(Material::Berry, 6);
        let coins = game.coins;
        assert!(game.fulfil(0));
        assert_eq!((game.materials(Material::Berry), game.board.len()), (2, 1));
        assert!(game.coins > coins && game.friendship["tobi"] > 0);
        assert!(game.gift_from("tobi").is_none());
        game.befriend("tobi", 100);
        assert_eq!(game.gift_from("tobi").unwrap().kind, Kind::SquareTable);
        assert!(game.gift_from("tobi").is_none() && game.storage.len() == 1);
    }

    #[test]
    fn six_wishes_bring_the_lanterns_back() {
        let mut game = Game::new(1);
        game.record = Record { cups: 60, best_art: Star::Diamond as u8, best: [0.8; 3] };
        assert_eq!([game.grant(), game.grant(), game.grant(), game.grant()], [Some(Wish::Cups), Some(Wish::Coffees), Some(Wish::Star), None]);
        assert!(!game.can_light_lanterns());
        game.granted.extend(Wish::ALL);
        assert!(game.can_light_lanterns());
    }

    #[test]
    fn every_recipe_can_be_found_and_torn_pages_need_all_their_pieces() {
        let mut game = Game::new(1);
        game.coins = 1000;
        VILLAGERS.iter().for_each(|v| {
            assert!(game.told_by_friend(v.id).is_none());
            game.befriend(v.id, 1000);
            assert!(game.told_by_friend(v.id).is_some());
            while game.told_by_friend(v.id).is_some() {}
        });
        (0..200).for_each(|_| _ = game.told_by_traveller());
        while let Some(page) = game.wares().into_iter().find(|w| matches!(w, Ware::Page(_))) {
            assert!(game.trade(page));
        }
        let lantern = Drink::LanternCoffee.recipe().unwrap();
        for place in 0..HIDDEN.len() {
            assert!(!game.has_page(lantern) && game.search(place).is_some() && game.search(place).is_none());
        }
        assert!(RECIPES.iter().all(|r| game.has_page(r)));
        assert_eq!(game.menu(), Drink::START);
    }

    #[test]
    fn belts_carry_a_harvest_to_the_roaster_without_anybody() {
        let mut game = Game::new(1);
        game.pantry = Pantry::default();
        game.pantry.add(Beans { variety: Variety::Valley, form: Form::Cherry, quality: 0.9, amount: 12 });
        game.add_materials(Material::Wood, 30);
        game.add_materials(Material::Copper, 30);
        let way = [(0.0, 0.0), (400.0, 0.0)];
        assert!(!game.lay(Line::FieldToMill, &way), "the mill does not wash by itself yet");
        game.upgrades.extend([Upgrade::AutoMill, Upgrade::AutoRoaster, Upgrade::AutoRake]);
        assert!(Line::ALL.into_iter().all(|line| game.lay(line, &way)) && !game.lay(Line::MillToPatio, &way));
        assert_eq!(game.materials(Material::Copper), 18);
        (0..200).for_each(|_| game.pass(0.05));
        assert_eq!(game.pantry.count(|f| matches!(f, Form::Roasted(_))), 12);
        game.roll_up(Line::MillToPatio);
        assert_eq!(game.materials(Material::Copper), 22);
    }

    #[test]
    fn trees_grow_back_and_what_was_learned_shows() {
        let mut game = Game::new(1);
        let wood = |haul: Vec<(Material, u32)>| haul[0].1;
        assert_eq!(wood(game.fell(3, Material::Wood, 1.0)), 5);
        assert!(!game.can_fell(3));
        (0..TREE_DAYS).for_each(|_| game.sleep());
        assert!(game.can_fell(3));
        let trade = Which::Of(Skill::Woodcutting);
        while game.skills.points(trade) < 3 {
            game.fell(3, Material::Wood, 1.0);
        }
        [0, 1, 2].into_iter().for_each(|i| assert!(game.skills.take(trade, i)));
        assert!(wood(game.fell(3, Material::Wood, 1.0)) > 5);
        assert!(!game.unlearn(trade, 2));
        assert_eq!(game.open_rock(0, Material::Copper, (2, 1, 1), 1.0).len(), 3);
        game.add_materials(Material::Crystal, 1);
        assert!(game.unlearn(trade, 2) && game.materials(Material::Crystal) == 0);
    }

    #[test]
    fn a_drum_that_melts_gives_its_metal_back_and_the_old_one_can_be_mended() {
        let mut game = Game::new(1);
        game.gear.insert(Part::Drum, Gear { metal: crate::gear::Metal::Copper, quality: 1.0 });
        assert!(game.melt_drum().is_some() && !game.leaky);
        assert_eq!(game.materials(Material::Copper), 5);
        assert!(game.melt_drum().is_none() && game.leaky);
        assert_eq!(game.mend_drum(), Some(Material::Stone));
        assert!(!game.leaky);
    }

    #[test]
    fn burnt_beans_become_charcoal_and_the_rest_is_roasted() {
        let mut game = Game::new(1);
        game.pantry = Pantry::default();
        game.pantry.add(Beans { variety: Variety::Valley, form: Form::Green, quality: 0.9, amount: 12 });
        game.roast(Variety::Valley, RoastLevel::Dark, 0.4, 0.5);
        assert_eq!((game.pantry.count(|f| matches!(f, Form::Roasted(_))), game.materials(Material::Charcoal)), (6, 2));
    }

    /// The first version of the game knew nothing about materials, furniture and wishes.
    #[test]
    fn a_first_version_save_still_loads() {
        let game = Game::new(3);
        let mut old = serde_json::to_value(&game).unwrap();
        for new in ["materials", "gathered", "kiln", "cupboard", "decor", "storage", "board", "record", "granted", "visited", "gifts", "known", "intro_seen", "festival_seen", "pages", "made", "searched", "skills", "stumps", "rubble", "belts", "bathed", "gear", "pack", "pockets", "loose", "bather", "fires", "last_id", "scraps", "leaky"] {
            assert!(old.as_object_mut().unwrap().remove(new).is_some());
        }
        let mut loaded: Game = serde_json::from_value(old).unwrap();
        assert_eq!(loaded.decor, decor::starting());
        loaded.sleep();
        assert_eq!((loaded.day, loaded.board.len()), (2, 1));
    }

    #[test]
    fn a_save_survives_the_round_trip() {
        let mut game = Game::new(3);
        game.find(Material::Clay, 3, (40.0, 60.5));
        game.find(Material::Berry, 2, (40.0, 60.5));
        game.cup = Some(cup());
        game.serve(&VILLAGERS[4].taste, 0.0, Some("marlo")).unwrap();
        game.cupboard.push(Vessel { shape: Shape::Mug, body: Body::Porcelain, glaze: Glaze::Sky, quality: 0.7 });
        let saved = serde_json::to_string(&game).unwrap();
        let loaded: Game = serde_json::from_str(&saved).unwrap();
        assert_eq!(serde_json::to_string(&loaded).unwrap(), saved);
    }
}
