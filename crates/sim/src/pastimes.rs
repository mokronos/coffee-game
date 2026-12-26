//! Small things to do with whatever stands around in the valley, and swimming.

use coffee_text::{self as text, tr};
use serde::{Deserialize, Serialize};

use crate::{
    beans::Variety,
    boons::Boon,
    game::Game,
    material::Material,
    skills::{Skill, Which},
};

/// What somebody can do with their body at a place.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    /// Sitting this high above the ground.
    Sit(f32),
    /// Dozing off, while time flies.
    Doze(f32),
    Lean,
    Swing,
    Touch,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Thing {
    Stump,
    Log,
    GiantLog,
    Boulder,
    Slab,
    Hay,
    Crate,
    Sack,
    Cart,
    Minecart,
    Boat,
    Picnic,
    Tent,
    Hammock,
    Swing,
    Tree,
    FruitTree,
    Blossom,
    HollowOak,
    Barrel,
    Woodpile,
    Sign,
    Mailbox,
    Birdhouse,
    Beehives,
    Scarecrow,
    Lantern,
    Campfire,
    Shrine,
    Cairn,
    Well,
    Fountain,
    Easel,
    FairyRing,
    Laundry,
    Mushrooms,
    Coop,
    AxeStump,
}

/// What came of touching something.
#[derive(Default, Debug, PartialEq)]
pub struct Answer {
    /// Under which name the text is remembered.
    pub key: String,
    pub text: &'static str,
    pub find: Option<Material>,
    pub coins: i32,
    pub seed: bool,
    pub boon: Option<Boon>,
}

/// What became of the axe in a stump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pull {
    /// How many buds the axe tree has, and how many it takes.
    Stuck(u32, u32),
    Out,
}

/// Hours until wet clothes are dry: next to a fire, in the sun and at night.
const BY_FIRE: f32 = 0.5;
const BY_DAY: f32 = 2.5;
const BY_NIGHT: f32 = 5.0;
/// What can be found under water in one day.
const DIVES: u8 = 4;
/// Buds of woodcutting until the arms are strong enough for the axe in the stump.
const STRONG: u32 = 5;

impl Thing {
    /// The thing on a sprite sheet of the map.
    pub fn of(sheet: &str) -> Option<Self> {
        Some(match sheet {
            "stump" => Self::Stump,
            "log" => Self::Log,
            "giant_log" => Self::GiantLog,
            "boulder" => Self::Boulder,
            "slab" => Self::Slab,
            "hay" => Self::Hay,
            "crate" => Self::Crate,
            "sack" => Self::Sack,
            "cart" => Self::Cart,
            "minecart" => Self::Minecart,
            "boat" => Self::Boat,
            "picnic" => Self::Picnic,
            "tent" => Self::Tent,
            "hammock" => Self::Hammock,
            "swing" => Self::Swing,
            "oak" | "birch" | "birch_tree" | "maple" | "pine" | "cedar" | "willow" | "moor_pine" | "poplar" | "cypress" | "snag" => Self::Tree,
            "fruit_tree" => Self::FruitTree,
            "blossom" => Self::Blossom,
            "hollow_oak" => Self::HollowOak,
            "barrel" => Self::Barrel,
            "woodpile" => Self::Woodpile,
            "sign" => Self::Sign,
            "mailbox" => Self::Mailbox,
            "birdhouse" => Self::Birdhouse,
            "beehives" => Self::Beehives,
            "scarecrow" => Self::Scarecrow,
            "lantern" | "stone_lantern" => Self::Lantern,
            "campfire" => Self::Campfire,
            "shrine" => Self::Shrine,
            "cairn" => Self::Cairn,
            "well" => Self::Well,
            "fountain" => Self::Fountain,
            "easel" => Self::Easel,
            "fairy_ring" => Self::FairyRing,
            "laundry" => Self::Laundry,
            "mushrooms" => Self::Mushrooms,
            "coop" => Self::Coop,
            "axe_stump" => Self::AxeStump,
            _ => return None,
        })
    }

    /// What one has done after touching it, for the almanac. Nothing if that is told elsewhere.
    pub fn deed(self) -> Option<&'static str> {
        (!matches!(self, Self::Campfire | Self::Barrel)).then(|| text::said("thing", self, "deed"))
    }


    /// The beginning of a hint that ends with a place.
    pub fn tease(self) -> &'static str {
        text::said("thing", self, "tease")
    }


    /// Under which name the first time is remembered.
    pub fn memory(self) -> String {
        format!("touched {self:?}")
    }

    pub fn verb(self) -> &'static str {
        text::said("thing", self, "verb")
    }


    pub fn way(self) -> Way {
        match self {
            Self::Stump | Self::Log => Way::Sit(8.0),
            Self::Crate => Way::Sit(14.0),
            Self::Slab | Self::Hay => Way::Sit(13.0),
            Self::Minecart => Way::Sit(15.0),
            Self::Cart => Way::Sit(18.0),
            Self::GiantLog => Way::Sit(23.0),
            Self::Boulder => Way::Sit(20.0),
            Self::Boat => Way::Sit(9.0),
            Self::Picnic => Way::Sit(6.0),
            Self::Tent => Way::Doze(0.0),
            Self::Hammock => Way::Doze(9.0),
            Self::Swing => Way::Swing,
            Self::Tree => Way::Lean,
            _ => Way::Touch,
        }
    }

    /// Half the width of its foot.
    pub fn half(self) -> f32 {
        match self {
            Self::GiantLog => 50.0,
            Self::Tent | Self::Hammock => 34.0,
            Self::Fountain | Self::Beehives | Self::Cairn => 30.0,
            Self::Laundry => 40.0,
            Self::Cart | Self::Woodpile | Self::Coop | Self::Picnic | Self::Boat | Self::FairyRing => 25.0,
            Self::Log | Self::Minecart | Self::Boulder | Self::Slab | Self::HollowOak => 18.0,
            Self::Campfire | Self::Shrine | Self::Well | Self::Hay => 14.0,
            Self::Crate => 12.0,
            Self::Barrel | Self::Sack => 9.0,
            _ => 6.0,
        }
    }

    fn talks(self) -> bool {
        !self.gift().is_empty() || self.boon().is_some() || matches!(self, Self::Mailbox | Self::Scarecrow | Self::Laundry)
    }

    /// What is said, once a day. Whatever is said comes with something to take along.
    fn lines(self) -> Vec<&'static str> {
        if self.talks() { text::lines("thing", self, "lines") } else { Vec::new() }
    }


    /// What turns up, once a day.
    fn gift(self) -> &'static [Material] {
        match self {
            Self::Blossom => &[Material::Flower],
            Self::HollowOak => &[Material::Glowcap, Material::Berry, Material::Flower],
            Self::Woodpile => &[Material::Wood],
            Self::Mushrooms => &[Material::Glowcap],
            Self::Birdhouse => &[Material::Copper, Material::Copper, Material::Crystal],
            Self::Cairn => &[Material::Stone, Material::Copper, Material::Flower, Material::Berry],
            Self::Coop => &[Material::Compost],
            _ => &[],
        }
    }

    /// What it does somebody good for, once a day.
    fn boon(self) -> Option<Boon> {
        Some(match self {
            Self::FruitTree => Boon::Apple,
            Self::Well => Boon::Water,
            Self::Beehives => Boon::Honey,
            Self::Shrine => Boon::Chime,
            Self::Fountain => Boon::Wish,
            Self::FairyRing => Boon::Dance,
            Self::Easel => Boon::Paint,
            _ => return None,
        })
    }
}

/// What a body feels: water, wind, sun and fire.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct Bather {
    /// How wet the clothes are, from 0 to 1.
    pub wet: f32,
    /// From 0 for frozen to 1 for warm to the bones.
    pub warmth: f32,
    dives: u8,
}

impl Default for Bather {
    fn default() -> Self {
        Self { wet: 0.0, warmth: 0.7, dives: 0 }
    }
}

/// What surrounds somebody right now.
#[derive(Clone, Copy, Default, Debug)]
pub struct Around {
    pub hour: f32,
    pub rain: f32,
    pub heat: f32,
    pub wind: f32,
    pub by_fire: bool,
    /// Up to the neck in cold water.
    pub in_river: bool,
    pub in_spring: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Feeling {
    Cold,
    Fine,
    Cosy,
}

/// Hours until a body has got used to most of a change.
const SLOW: f32 = 0.6;

impl Bather {
    pub fn feel(&mut self, hours: f32, around: Around) {
        let air = match around.hour {
            h if (8.0..18.5).contains(&h) => 0.72 - 0.15 * around.rain + 0.14 * around.heat,
            h if (6.0..21.0).contains(&h) => 0.58,
            _ => 0.44,
        };
        let wanted = match () {
            _ if around.in_spring => 1.0,
            _ if around.in_river => 0.02,
            _ if around.by_fire => 1.0,
            _ => air - (0.3 + 0.15 * around.wind) * self.wet,
        };
        self.warmth += (wanted - self.warmth) * (1.0 - (-hours / SLOW).exp());
        if around.in_river {
            self.wet = 1.0;
        } else if around.rain > 0.0 && !around.by_fire {
            self.wet = (self.wet + around.rain * hours * 0.8).min(0.9);
        } else {
            self.dry(hours * (1.0 + 0.6 * around.wind + 0.6 * around.heat), around.by_fire, around.hour);
        }
    }

    pub fn feeling(&self) -> Feeling {
        match self.warmth {
            w if w < 0.27 => Feeling::Cold,
            w if w > 0.88 => Feeling::Cosy,
            _ => Feeling::Fine,
        }
    }

    /// How fast somebody moves who feels like this.
    pub fn pace(&self) -> f32 {
        match self.feeling() {
            Feeling::Cold => 0.86,
            Feeling::Fine => 1.0,
            Feeling::Cosy => 1.06,
        }
    }

    pub fn is_dripping(&self) -> bool {
        self.wet > 0.35
    }

    pub fn soak(&mut self) {
        self.wet = 1.0;
    }

    fn dry(&mut self, hours: f32, by_fire: bool, hour: f32) {
        let whole = if by_fire {
            BY_FIRE
        } else if (8.0..18.5).contains(&hour) {
            BY_DAY
        } else {
            BY_NIGHT
        };
        self.wet = (self.wet - hours / whole).max(0.0);
    }

    pub fn wake(&mut self) {
        *self = Self::default();
    }
}

impl Game {
    /// Whether anything comes of using this today. `place` tells things of the same kind apart.
    pub fn is_good_for_something(&self, place: usize, thing: Thing) -> bool {
        match thing {
            _ if thing.way() != Way::Touch => true,
            Thing::Sign | Thing::Lantern | Thing::Campfire => true,
            Thing::Barrel | Thing::Sack | Thing::Crate => false,
            Thing::Laundry => self.bather.wet > 0.15,
            Thing::Fountain if self.coins == 0 => false,
            _ => !self.touched.contains(&place),
        }
    }

    /// Does whatever one does with this.
    pub fn touch(&mut self, place: usize, thing: Thing) -> Answer {
        if !self.is_good_for_something(place, thing) {
            return Answer::default();
        }
        self.skills.first(&thing.memory(), 4.0);
        self.touched.insert(place);
        let gifts = thing.gift();
        let lines = thing.lines();
        let nth = self.rng.index(lines.len().max(1));
        let answer = Answer {
            key: format!("{} {nth}", thing.memory()),
            text: lines.get(nth).copied().unwrap_or_default(),
            find: (!gifts.is_empty()).then(|| self.rng.choose(gifts)),
            coins: match thing {
                Thing::Fountain => -1,
                Thing::Mailbox => 3 + self.rng.index(6) as i32,
                _ => 0,
            },
            seed: thing == Thing::Scarecrow,
            boon: thing.boon(),
        };
        self.coins = self.coins.saturating_add_signed(answer.coins);
        if answer.seed {
            *self.seeds.entry(Variety::Valley as u8).or_default() += 1;
        }
        if thing == Thing::Laundry {
            self.bather.wet = 0.0;
        }
        if let Some(boon) = answer.boon {
            self.enjoy(boon);
        }
        answer
    }

    pub fn has_axe(&self, (x, y): (f32, f32)) -> bool {
        !self.pulled.contains(&(x as i32, y as i32))
    }

    /// Pulls at the axe that somebody left in a stump. It is good iron, and gives the head of a new one.
    pub fn pull_axe(&mut self, (x, y): (f32, f32)) -> Pull {
        let arms = self.skills.level(Which::Of(Skill::Woodcutting)).level;
        if arms < STRONG {
            return Pull::Stuck(arms, STRONG);
        }
        self.pulled.push((x as i32, y as i32));
        self.skills.first(&Thing::AxeStump.memory(), 25.0);
        Pull::Out
    }

    /// Looks around under water. The river only gives a few things a day.
    pub fn dive(&mut self, at: (f32, f32)) -> Answer {
        self.skills.first("dived", 10.0);
        if let Some(lost) = self.sunk_near(at) {
            return Answer { key: "dive-yours".into(), text: tr!("dive-yours"), find: Some(lost), ..Answer::default() };
        }
        if self.bather.dives >= DIVES {
            return Answer { key: "dive-nothing".into(), text: tr!("dive-nothing"), ..Answer::default() };
        }
        self.bather.dives += 1;
        match self.rng.unit() {
            r if r < 0.25 => Answer { key: "dive-trout".into(), text: tr!("dive-trout"), ..Answer::default() },
            r if r < 0.45 => {
                let coins = 2 + self.rng.index(5) as i32;
                self.coins += coins as u32;
                Answer { key: "dive-wishes".into(), text: tr!("dive-wishes"), coins, ..Answer::default() }
            }
            r => {
                let find = match r {
                    r if r < 0.65 => Material::Stone,
                    r if r < 0.82 => Material::Clay,
                    r if r < 0.92 => Material::Copper,
                    _ => Material::Crystal,
                };
                Answer { key: "dive-find".into(), text: tr!("dive-find"), find: Some(find), ..Answer::default() }
            }
        }
    }

    /// Has the coffee yourself. Warm inside and out.
    pub fn drink(&mut self) -> bool {
        let Some(cup) = self.cup.take() else { return false };
        let warm = cup.freshness() * if cup.heat > 30.0 { 0.45 } else { 0.0 };
        self.bather.warmth = (self.bather.warmth + warm).min(1.0);
        true
    }

    /// Whether this is so new that it needs words. After a few times a hint is enough.
    pub fn is_new_to(&self, habit: &str) -> bool {
        self.habits.get(habit).is_none_or(|&times| times < FAMILIAR)
    }

    pub fn get_used_to(&mut self, habit: &str) {
        let times = self.habits.entry(habit.into()).or_default();
        *times = (*times + 1).min(FAMILIAR);
    }
}

/// How often something is done before it needs no explaining.
const FAMILIAR: u8 = 3;

#[cfg(test)]
mod tests {
    use super::*;

    /// Nobody should press a key only to read a line.
    #[test]
    fn whatever_can_be_touched_gives_something_once_a_day() {
        let things = [
            Thing::FruitTree, Thing::Blossom, Thing::HollowOak, Thing::Woodpile, Thing::Mailbox, Thing::Birdhouse, Thing::Beehives, Thing::Scarecrow, Thing::Shrine, Thing::Cairn, Thing::Well,
            Thing::Fountain, Thing::Easel, Thing::FairyRing, Thing::Mushrooms, Thing::Coop,
        ];
        let mut game = Game::new(3);
        game.coins = 9;
        for (place, thing) in things.into_iter().enumerate() {
            let answer = game.touch(place, thing);
            assert!(answer.find.is_some() || answer.coins > 0 || answer.seed || answer.boon.is_some(), "{thing:?}");
            assert!(!game.is_good_for_something(place, thing) && game.touch(place, thing) == Answer::default(), "{thing:?}");
        }
        game.sleep();
        assert!(game.is_good_for_something(0, Thing::FruitTree));
    }

    #[test]
    fn a_wish_costs_a_coin_and_nothing_without_one() {
        let mut game = Game::new(3);
        game.coins = 1;
        assert_eq!(game.touch(1, Thing::Fountain).coins, -1);
        game.sleep();
        assert!(game.coins == 0 && !game.is_good_for_something(1, Thing::Fountain));
    }

    #[test]
    fn the_old_axe_waits_for_strong_arms() {
        let mut game = Game::new(3);
        assert_eq!(game.pull_axe((1.0, 2.0)), Pull::Stuck(0, STRONG));
        (0..200).for_each(|_| _ = game.practise(Skill::Woodcutting, 20.0, 20.0, 1.0));
        assert_eq!(game.pull_axe((1.0, 2.0)), Pull::Out);
        assert!(!game.has_axe((1.0, 2.0)) && game.has_axe((3.0, 2.0)));
    }

    #[test]
    fn clothes_dry_faster_by_the_fire() {
        let mut wet = Bather::default();
        wet.soak();
        let mut warm = wet;
        wet.dry(0.3, false, 12.0);
        warm.dry(0.3, true, 12.0);
        assert!(wet.is_dripping() && warm.wet < wet.wet);
        wet.dry(3.0, false, 12.0);
        assert_eq!(wet.wet, 0.0);
    }

    #[test]
    fn cold_water_chills_and_fire_and_coffee_warm() {
        let mut body = Bather::default();
        let river = Around { hour: 12.0, in_river: true, ..Around::default() };
        body.feel(0.2, river);
        assert_eq!(body.feeling(), Feeling::Fine);
        body.feel(1.0, river);
        assert_eq!(body.feeling(), Feeling::Cold);
        body.feel(1.8, Around { hour: 12.0, by_fire: true, ..Around::default() });
        assert_eq!((body.feeling(), body.is_dripping()), (Feeling::Cosy, false));
        body.feel(3.0, Around { hour: 23.0, ..Around::default() });
        assert_eq!(body.feeling(), Feeling::Fine);
    }

    #[test]
    fn the_river_runs_out_of_treasure_until_tomorrow() {
        let mut game = Game::new(5);
        (0..DIVES).for_each(|_| _ = game.dive((0.0, 0.0)));
        assert_eq!(game.dive((0.0, 0.0)).find, None);
        assert_eq!(game.dive((0.0, 0.0)).coins, 0);
        game.sleep();
        assert_ne!(game.dive((0.0, 0.0)).text, tr!("dive-nothing"));
    }
}
