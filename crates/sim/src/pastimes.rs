//! Small things to do with whatever stands around in the valley, and swimming.

use serde::{Deserialize, Serialize};

use crate::{game::Game, material::Material};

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
    Crystal,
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
    pub text: &'static str,
    pub find: Option<Material>,
    pub coins: i32,
}

/// Hours until wet clothes are dry: next to a fire, in the sun and at night.
const BY_FIRE: f32 = 0.5;
const BY_DAY: f32 = 2.5;
const BY_NIGHT: f32 = 5.0;
/// What can be found under water in one day.
const DIVES: u8 = 4;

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
            "crystal" => Self::Crystal,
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

    pub fn verb(self) -> &'static str {
        match self {
            Self::Stump | Self::Log | Self::Slab | Self::Hay | Self::Crate | Self::Picnic | Self::Boat => "Sit",
            Self::GiantLog | Self::Boulder | Self::Cart => "Climb up",
            Self::Minecart => "Climb in",
            Self::Tent | Self::Hammock => "Doze",
            Self::Swing => "Swing",
            Self::Tree => "Lean",
            Self::FruitTree | Self::Blossom => "Shake",
            Self::HollowOak => "Look inside",
            Self::Barrel | Self::Coop => "Knock",
            Self::Woodpile | Self::Crystal => "Tap",
            Self::Sack | Self::Mushrooms => "Poke",
            Self::Sign => "Read",
            Self::Mailbox => "Open",
            Self::Birdhouse => "Peek",
            Self::Beehives => "Listen",
            Self::Scarecrow => "Greet",
            Self::Lantern => "Light",
            Self::Campfire => "Warm up",
            Self::Shrine => "Ring",
            Self::Cairn => "Add a stone",
            Self::Well => "Drink",
            Self::Fountain => "Toss a coin",
            Self::Easel => "Paint",
            Self::FairyRing => "Dance",
            Self::Laundry => "Smell",
            Self::AxeStump => "Pull",
        }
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
            Self::Campfire | Self::Shrine | Self::Crystal | Self::Well | Self::Hay => 14.0,
            _ => 6.0,
        }
    }

    fn lines(self) -> &'static [&'static str] {
        match self {
            Self::FruitTree => &["An apple! Gone in four bites.", "Two apples. One for later. No, two for now."],
            Self::Blossom => &["It snows in pink."],
            Self::HollowOak => &["Two yellow eyes look back.", "It smells of old leaves and owl.", "\"Hoo.\"", "Somebody has been tidying up in here."],
            Self::Barrel => &["Tock. Full.", "Tonk. Empty.", "Tock, tonk. Half full. Or half empty."],
            Self::Woodpile => &["Dry. It will burn well.", "A mouse runs out and is offended."],
            Self::Sack => &["Beans. Very soft beans.", "It pokes back a little."],
            Self::Mailbox => &["Nothing today.", "A spider lives here. It has no letters either.", "One leaf. No sender."],
            Self::Birdhouse => &["Three eggs. Better be quiet.", "Nobody home.", "\"Tweet!\" All right, all right."],
            Self::Beehives => &["Bzzzzzz.", "They talk about the lavender.", "Hmmmmmm. It makes you sleepy."],
            Self::Scarecrow => &["It nods. That was the wind.", "\"...\" Very polite.", "The crows like it a lot."],
            Self::Campfire => &["Your hands get warm.", "It crackles. That is all it has to say."],
            Self::Shrine => &["A clear small sound. It takes a long time to fade.", "Ding."],
            Self::Cairn => &["It holds. Just.", "One more. Somebody was here, it says.", "It wobbles, and thinks about it, and stays."],
            Self::Crystal => &["It hums. Your teeth hum too."],
            Self::Well => &["Ice cold!", "\"Hello?\" ... \"ello?\"", "It tastes of stones. In a good way."],
            Self::Fountain => &["You wished for something. It stays a secret.", "Plop. That one was heartfelt."],
            Self::Easel => &["You add a small cloud. It helps.", "One dot of red. Finished! Or is it?", "It looks like the valley now. From very far away."],
            Self::FairyRing => &["Nobody saw that. Probably.", "The mushrooms glow a bit brighter."],
            Self::Laundry => &["Sun and soap.", "Still damp. It has all day."],
            Self::Mushrooms => &["Puff!", "It is softer than it looks."],
            Self::Coop => &["\"Bok?\"", "Something rearranges its feathers."],
            Self::AxeStump => &["It does not move.", "Not a bit.", "This axe is here to stay.", "Your hands hurt. The axe is fine."],
            _ => &[""],
        }
    }

    /// How likely something turns up, once a day, and what.
    fn gift(self) -> Option<(f32, &'static [Material])> {
        match self {
            Self::Blossom => Some((0.5, &[Material::Flower])),
            Self::HollowOak => Some((0.7, &[Material::Glowcap, Material::Berry, Material::Flower])),
            Self::Woodpile => Some((0.3, &[Material::Wood])),
            Self::Mushrooms => Some((0.3, &[Material::Glowcap])),
            Self::Barrel => Some((0.12, &[Material::Berry])),
            _ => None,
        }
    }
}

/// What a body feels: water, wind, sun and fire.
#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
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
            h if (8.0..18.5).contains(&h) => 0.72 - 0.15 * around.rain,
            h if (6.0..21.0).contains(&h) => 0.58,
            _ => 0.44,
        };
        let wanted = match () {
            _ if around.in_spring => 1.0,
            _ if around.in_river => 0.02,
            _ if around.by_fire => 1.0,
            _ => air - 0.3 * self.wet,
        };
        self.warmth += (wanted - self.warmth) * (1.0 - (-hours / SLOW).exp());
        if around.in_river {
            self.wet = 1.0;
        } else if around.rain > 0.0 && !around.by_fire {
            self.wet = (self.wet + around.rain * hours * 0.8).min(0.9);
        } else {
            self.dry(hours, around.by_fire, around.hour);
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
    /// Does whatever one does with this. `place` tells things of the same kind apart.
    pub fn touch(&mut self, place: usize, thing: Thing) -> Answer {
        self.skills.first(&format!("touched {thing:?}"), 4.0);
        let text = self.rng.choose(thing.lines());
        if thing == Thing::Fountain {
            let paid = self.coins > 0;
            self.coins -= paid as u32;
            return if paid { Answer { text, coins: -1, ..Answer::default() } } else { Answer { text: "No coin to spare. The fountain understands.", ..Answer::default() } };
        }
        let fresh = self.touched.insert(place);
        let find = thing.gift().filter(|&(share, _)| fresh && self.chance(share)).map(|(_, gifts)| self.rng.choose(gifts));
        Answer { text, find, coins: 0 }
    }

    /// Looks around under water. The river only gives a few things a day.
    pub fn dive(&mut self, at: (f32, f32)) -> Answer {
        self.skills.first("dived", 10.0);
        if let Some(lost) = self.sunk_near(at) {
            return Answer { text: "That was yours!", find: Some(lost), coins: 0 };
        }
        if self.bather.dives >= DIVES {
            return Answer { text: "Only your own feet.", ..Answer::default() };
        }
        self.bather.dives += 1;
        match self.rng.unit() {
            r if r < 0.25 => Answer { text: "A trout looks at you, very surprised.", ..Answer::default() },
            r if r < 0.45 => {
                let coins = 2 + self.rng.index(5) as i32;
                self.coins += coins as u32;
                Answer { text: "Somebody's wishes!", coins, find: None }
            }
            r => {
                let find = match r {
                    r if r < 0.65 => Material::Stone,
                    r if r < 0.82 => Material::Clay,
                    r if r < 0.92 => Material::Copper,
                    _ => Material::Crystal,
                };
                Answer { text: "Something was down there!", find: Some(find), coins: 0 }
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

    #[test]
    fn a_thing_gives_something_only_once_a_day() {
        let mut game = Game::new(3);
        let finds = (0..200).filter(|_| game.touch(7, Thing::HollowOak).find.is_some()).count();
        assert!(finds <= 1);
        let trees = (0..200).filter(|&i| game.touch(100 + i, Thing::HollowOak).find.is_some()).count();
        assert!((90..190).contains(&trees));
        game.sleep();
        assert!((0..40).any(|i| game.touch(100 + i, Thing::HollowOak).find.is_some()));
    }

    #[test]
    fn a_wish_costs_a_coin_and_nothing_without_one() {
        let mut game = Game::new(3);
        game.coins = 1;
        assert_eq!(game.touch(1, Thing::Fountain).coins, -1);
        assert_eq!((game.touch(1, Thing::Fountain).coins, game.coins), (0, 0));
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
        assert_ne!(game.dive((0.0, 0.0)).text, "Only your own feet.");
    }
}
