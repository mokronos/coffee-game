//! Everything that is saved, and the rules for changing it.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    beans::{Beans, Form, Pantry, RoastLevel, Variety},
    decor::{self, Kind, Piece},
    errands::{BOARD, ERRANDS, FINE_CUP, Want},
    farm::{Bed, Bush, Plot, RIPE},
    guests::{Coffee, GIFT_LEVEL, GIFTS, Gift, Table, Taste, VILLAGERS, Verdict, Villager, judge},
    latte::Star,
    material::Material,
    pottery::{Body, CLAY_PER_POT, Glaze, Kiln, Vessel, WOOD_PER_FIRING},
    recipes::{Drink, RECIPES, Recipe, Source},
    brew::{Charge, Cup, Extra},
    rng::Rng,
    story::Wish,
};

pub const MILK_PRICE: u32 = 2;
pub const BATCH: u32 = 12;
const WAKE_UP: f32 = 6.0;
const MIDNIGHT: f32 = 24.0;
/// Which page lies in which hiding place on the map.
pub const HIDDEN: [Drink; 6] = [Drink::Qishr, Drink::GreenLantern, Drink::ForestFog, Drink::LanternCoffee, Drink::LanternCoffee, Drink::LanternCoffee];
const WILD_DAYS: u8 = 3;
const HELPER_QUALITY: f32 = 0.65;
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
}

impl Upgrade {
    pub const ALL: [Self; 13] = [
        Self::Pot, Self::Filter, Self::Jugs, Self::WideCan, Self::SecondBed, Self::SecondRow, Self::PreciseGrinder, Self::ThirdRow, Self::ThirdBed, Self::Sprinkler, Self::AutoRake,
        Self::AutoMill, Self::AutoRoaster,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::WideCan => "Three-nosed can",
            Self::PreciseGrinder => "Counterweight scale",
            Self::SecondBed => "Second drying bed",
            Self::SecondRow => "Second field row",
            Self::ThirdBed => "Third drying bed",
            Self::ThirdRow => "Third field row",
            Self::Sprinkler => "Wind pump",
            Self::AutoRake => "Rake beetle",
            Self::AutoMill => "Bucket ladder",
            Self::AutoRoaster => "Damper balloon",
            Self::Pot => "Copper pot and hot sand",
            Self::Filter => "Cloth filter and kettle",
            Self::Jugs => "Two tin jugs",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Self::WideCan => "Three spouts, three plots at once.",
            Self::PreciseGrinder => "Stands under the grinder and shows to a tenth of a spoon how much is in the jar.",
            Self::SecondBed | Self::ThirdBed => "Dry another batch at the same time.",
            Self::SecondRow | Self::ThirdRow => "Five more plots.",
            Self::Sprinkler => "The wind lifts water from the well and rains it on every plot at dawn.",
            Self::AutoRake => "Wind it up once. It walks along the beds and turns the beans.",
            Self::AutoMill => "The mill wheel hauls cherries up by itself, a handful an hour. A bit rough with them.",
            Self::AutoRoaster => "Too hot, and the balloon rises and shuts the vent. Roasts a handful an hour, roughly right.",
            Self::Pot => "For your coffee bench. Everything that is cooked rather than pressed starts in here.",
            Self::Filter => "For your coffee bench. Water, coffee, a piece of cloth and a calm hand.",
            Self::Jugs => "For your coffee bench. Throw coffee from one into the other, as far apart as you dare.",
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
            Self::Pot => 45,
            Self::Filter => 60,
            Self::Jugs => 40,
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

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default)]
pub struct Today {
    pub cups: u32,
    pub earned: u32,
    pub tips: u32,
}

/// Counted over the whole game.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default)]
pub struct Record {
    pub cups: u32,
    pub best_art: u8,
    /// Best cup of each variety.
    pub best: [f32; 3],
}

/// The best cup of one kind, as your own note next to the recipe.
#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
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
    helper_hours: f32,
    #[serde(default)]
    materials: BTreeMap<Material, u32>,
    /// Places where something was picked up today.
    #[serde(default)]
    gathered: BTreeSet<usize>,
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
    gifts: BTreeSet<String>,
    /// Things that have been explained once.
    #[serde(default)]
    known: BTreeSet<String>,
    #[serde(default)]
    pub intro_seen: bool,
    #[serde(default)]
    pub festival_seen: bool,
    /// Recipe pages that have turned up, and how many pieces of each.
    #[serde(default = "first_pages")]
    pages: BTreeMap<Drink, u8>,
    #[serde(default)]
    pub made: BTreeMap<Drink, Best>,
    /// Hiding places that have been looked into.
    #[serde(default)]
    searched: BTreeSet<usize>,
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
            materials: BTreeMap::new(),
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
        self.kiln.pass(hours);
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

    pub fn can_sleep(&self) -> bool {
        self.hour >= BEDTIME
    }

    pub fn sleep(&mut self) {
        self.kiln.pass(MIDNIGHT - self.hour + WAKE_UP);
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
        self.gathered.clear();
        self.visited.clear();
        if self.board.len() < BOARD {
            let new: Vec<usize> = (0..ERRANDS.len()).filter(|i| self.board.iter().all(|&j| ERRANDS[j].who != ERRANDS[*i].who)).collect();
            self.board.push(self.rng.choose(&new));
        }
    }

    pub fn materials(&self, material: Material) -> u32 {
        self.materials.get(&material).copied().unwrap_or(0)
    }

    pub fn add_materials(&mut self, material: Material, amount: u32) {
        *self.materials.entry(material).or_default() += amount;
    }

    fn take_materials(&mut self, cost: &[(Material, u32)]) -> bool {
        if cost.iter().any(|&(m, n)| self.materials(m) < n) {
            return false;
        }
        cost.iter().for_each(|(m, n)| *self.materials.get_mut(m).expect("there is enough") -= n);
        true
    }

    pub fn is_lying_there(&self, place: usize, material: Material) -> bool {
        material.turns_up(place, self.day) && !self.gathered.contains(&place)
    }

    pub fn gather(&mut self, place: usize, material: Material) -> u32 {
        if !self.is_lying_there(place, material) {
            return 0;
        }
        self.gathered.insert(place);
        let amount = material.found(&mut self.rng);
        self.add_materials(material, amount);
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

    pub fn can_throw(&self, body: Body, glaze: Glaze) -> bool {
        self.kiln.has_room() && Self::pot_cost(body, glaze).iter().all(|&(m, n)| self.materials(m) >= n)
    }

    pub fn take_clay(&mut self, body: Body, glaze: Glaze) -> bool {
        self.kiln.has_room() && self.take_materials(&Self::pot_cost(body, glaze))
    }

    pub fn has_wood_for_kiln(&self) -> bool {
        self.materials(Material::Wood) >= WOOD_PER_FIRING
    }

    pub fn light_kiln(&mut self) -> bool {
        let ready = !self.kiln.pots.is_empty() && self.kiln.hours_left.is_none() && self.take_materials(&[(Material::Wood, WOOD_PER_FIRING)]);
        if ready {
            self.kiln.light();
        }
        ready
    }

    pub fn open_kiln(&mut self) -> Vec<Vessel> {
        let done = if self.kiln.is_finished() { self.kiln.open() } else { Vec::new() };
        self.cupboard.extend(&done);
        done
    }

    pub fn can_build(&self, kind: Kind) -> bool {
        kind.cost().iter().all(|&(m, n)| self.materials(m) >= n)
    }

    pub fn take_wood(&mut self, kind: Kind) -> bool {
        self.take_materials(kind.cost())
    }

    pub fn charm(&self) -> f32 {
        decor::charm(&self.decor)
    }

    pub fn can_fulfil(&self, note: usize) -> bool {
        match ERRANDS[self.board[note]].want {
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
        *self.friendship.entry(villager.into()).or_default() += points;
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

    /// Red cherries with their quality, and green ones, which are something else.
    pub fn harvest(&mut self, plot: usize, (red, quality): (u32, f32), green: u32) {
        let Some(bush) = self.plots[plot].bush else { return };
        self.plots[plot].harvested();
        self.store(bush.variety, (red, quality), green);
    }

    pub fn harvest_wild(&mut self, bush: usize, red: (u32, f32), green: u32) {
        self.wild[bush] = WILD_DAYS;
        self.store(Variety::Cloud, red, green);
    }

    fn store(&mut self, variety: Variety, (red, quality): (u32, f32), green: u32) {
        self.pantry.add(Beans { variety, form: Form::Cherry, quality, amount: red });
        self.pantry.add(Beans { variety, form: Form::Unripe, quality: 0.9, amount: green });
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

    /// Puts one portion of beans into the grinder, or a handful of cherries into the pot.
    pub fn take_charge(&mut self, variety: Variety, form: Form) -> Option<Charge> {
        let beans = self.pantry.take(variety, form, 1)?;
        let spoons = if matches!(form, Form::Cherry | Form::Unripe) { 2.0 } else { 0.0 };
        Some(Charge { variety, form, quality: beans.quality, size: 0.0, spoons })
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
        self.milk -= enough as u32;
        enough
    }

    /// Takes the finished cup off the bench. Tells what it is and whether it is the first of its kind.
    pub fn finish(&mut self, cup: Cup) -> Option<(Coffee, bool)> {
        let brewed = cup.coffee?;
        let (drink, score) = cup.name();
        let charge = brewed.charge;
        let coffee = Coffee { drink, variety: charge.variety, roast: charge.roast(), beans: charge.quality, shot: score, art: cup.art.0 };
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
        let verdict = judge(&cup, taste, waited, Table { vessel, charm: self.charm() });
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

    pub fn price(&self, ware: Ware) -> u32 {
        match ware {
            Ware::Milk => MILK_PRICE,
            Ware::Seed(variety) => variety.seed_price(),
            Ware::Material(material) => if material == Material::Wood { 4 } else { 5 },
            Ware::Upgrade(upgrade) => upgrade.price(),
            Ware::Page(drink) => drink.recipe().map_or(0, |r| if let Source::Market(price) = r.source { price } else { 0 }),
            Ware::Sell(i) => self.cupboard[i].price(),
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
        Coffee { drink: Drink::Latte, variety: Variety::Valley, roast: RoastLevel::Medium, beans: 0.9, shot: 0.9, art: Star::Gold }
    }

    #[test]
    fn cherries_become_a_paid_cup() {
        let mut game = Game::new(1);
        game.pantry = Pantry::default();
        game.harvest(0, (10, 0.95), 2);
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
        assert!(game.light_kiln() && game.open_kiln().is_empty());
        game.hour = 22.0;
        game.sleep();
        assert_eq!(game.open_kiln().len(), 1);
        assert_eq!(game.progress(Wish::Shelf), 1);
    }

    #[test]
    fn finds_are_gone_until_tomorrow() {
        let mut game = Game::new(1);
        assert!(game.gather(9, Material::Clay) >= 2);
        assert_eq!(game.gather(9, Material::Clay), 0);
        game.sleep();
        assert!(game.gather(9, Material::Clay) >= 2);
        let days = (1..200).filter(|&day| Material::Flower.turns_up(3, day)).count();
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
            game.befriend(v.id, 100);
            assert!(game.told_by_friend(v.id).is_some());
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

    /// The first version of the game knew nothing about materials, furniture and wishes.
    #[test]
    fn a_first_version_save_still_loads() {
        let game = Game::new(3);
        let mut old = serde_json::to_value(&game).unwrap();
        for new in ["materials", "gathered", "kiln", "cupboard", "decor", "storage", "board", "record", "granted", "visited", "gifts", "known", "intro_seen", "festival_seen", "pages", "made", "searched"] {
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
        game.gather(9, Material::Clay);
        game.cup = Some(cup());
        game.serve(&VILLAGERS[4].taste, 0.0, Some("marlo")).unwrap();
        game.cupboard.push(Vessel { shape: Shape::Mug, body: Body::Porcelain, glaze: Glaze::Sky, quality: 0.7 });
        let saved = serde_json::to_string(&game).unwrap();
        let loaded: Game = serde_json::from_str(&saved).unwrap();
        assert_eq!(serde_json::to_string(&loaded).unwrap(), saved);
    }
}
