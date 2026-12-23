//! Experience, the great tree that grows from it, and a small tree for every craft.

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    f32::consts::TAU,
    sync::LazyLock,
};

use serde::{Deserialize, Serialize};

use crate::figures::form;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Skill {
    Gardening,
    Picking,
    Washing,
    Drying,
    Roasting,
    Brewing,
    Hosting,
    Pottery,
    Carpentry,
    Foraging,
    Woodcutting,
    Mining,
}

/// Something that adds up. All of them are shares, so 0.05 is five in a hundred.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stat {
    Growth,
    Dew,
    Cherries,
    PickCare,
    MillCare,
    Sun,
    Fresh,
    RoastCare,
    BrewCare,
    Frugal,
    Tips,
    Price,
    Patience,
    Friends,
    Charm,
    ClayCare,
    JointCare,
    Thrift,
    Helpers,
    HelperCare,
    Walk,
    Finds,
    Gather,
    Timber,
    Ore,
    Strength,
    Wisdom,
    Slow,
    Haggle,
}

impl Stat {
    pub fn about(self) -> &'static str {
        match self {
            Self::Growth => "chance that a watered bush grows twice in a night",
            Self::Dew => "chance that a plot is still wet in the morning",
            Self::Cherries => "chance of an extra cherry for each one you pick",
            Self::PickCare => "of what a picked basket lacks in quality is forgiven",
            Self::MillCare => "of what washed beans lack in quality is forgiven",
            Self::Sun => "faster drying",
            Self::Fresh => "slower spoiling on the drying beds",
            Self::RoastCare => "of what a roast lacks in quality is forgiven",
            Self::BrewCare => "of what a cup lacks in quality is forgiven",
            Self::Frugal => "chance that beans and milk for a cup last for another",
            Self::Tips => "more tips",
            Self::Price => "higher prices for coffee",
            Self::Patience => "less bothered guests while they wait",
            Self::Friends => "faster friendship",
            Self::Charm => "more charm from your furniture",
            Self::ClayCare => "of what a cup from the wheel lacks is forgiven",
            Self::JointCare => "of what furniture lacks in quality is forgiven",
            Self::Thrift => "chance to keep each piece of material when building",
            Self::Helpers => "faster machines",
            Self::HelperCare => "of what machines lack in care is forgiven",
            Self::Walk => "faster walking",
            Self::Finds => "chance that something lies where nothing was",
            Self::Gather => "chance to find one more",
            Self::Timber => "more wood from trees",
            Self::Ore => "more stone and copper from rock",
            Self::Strength => "stronger swings with axe and pick",
            Self::Wisdom => "more experience",
            Self::Slow => "longer days",
            Self::Haggle => "lower prices at the market",
        }
    }
}

/// Something that changes how a thing is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Perk {
    Mulch,
    RainDance,
    LongBranch,
    NoBirds,
    Flywheel,
    FineSieve,
    EveningSun,
    LazyBeans,
    HeavyDrum,
    CoolingTray,
    SecondPortion,
    HouseSpecial,
    WarmWelcome,
    Regulars,
    BigKiln,
    Kintsugi,
    Offcuts,
    MasterJoint,
    DeepPockets,
    EverySeason,
    CleanAxe,
    Crown,
    TrueEar,
    SoftStrike,
    DryFarming,
    Clockwork,
    Purist,
    SlowCoffee,
    OwnHands,
    NightOwl,
    WildHeart,
    NightShift,
    OnTheHouse,
    Gallery,
    Tinker,
    LightFeet,
}

impl Perk {
    pub fn name(self) -> &'static str {
        match self {
            Self::Mulch => "Mulch",
            Self::RainDance => "Rain dance",
            Self::LongBranch => "Reach further",
            Self::NoBirds => "Friend of the birds",
            Self::Flywheel => "Flywheel",
            Self::FineSieve => "Fine sieve",
            Self::EveningSun => "Evening sun",
            Self::LazyBeans => "Lazy beans",
            Self::HeavyDrum => "Heavy drum",
            Self::CoolingTray => "Cooling tray",
            Self::SecondPortion => "Second portion",
            Self::HouseSpecial => "House special",
            Self::WarmWelcome => "Warm welcome",
            Self::Regulars => "The usual?",
            Self::BigKiln => "Stack them higher",
            Self::Kintsugi => "Golden cracks",
            Self::Offcuts => "Offcuts",
            Self::MasterJoint => "Hidden joints",
            Self::DeepPockets => "Deep pockets",
            Self::EverySeason => "Every season",
            Self::CleanAxe => "Oiled axe",
            Self::Crown => "Shake the crown",
            Self::TrueEar => "Hollow sound",
            Self::SoftStrike => "Velvet hammer",
            Self::DryFarming => "Deep Roots",
            Self::Clockwork => "Clockwork Heart",
            Self::Purist => "The Purist",
            Self::SlowCoffee => "Slow Coffee",
            Self::OwnHands => "Own Two Hands",
            Self::NightOwl => "Night Owl",
            Self::WildHeart => "Wild Heart",
            Self::NightShift => "Night Shift",
            Self::OnTheHouse => "On the House",
            Self::Gallery => "The Gallery",
            Self::Tinker => "Tinker",
            Self::LightFeet => "Light Feet",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Self::Mulch => "New seeds start as a small bush.",
            Self::RainDance => "On every other morning it has rained on your field.",
            Self::LongBranch => "Two more cherries hang on every branch.",
            Self::NoBirds => "The birds watch you pick and leave the cherries alone.",
            Self::Flywheel => "The mill wheel is heavier. It speeds up and slows down gently.",
            Self::FineSieve => "Skins let go of the beans and float away sooner.",
            Self::EveningSun => "Beans go on drying until nine in the evening.",
            Self::LazyBeans => "Drying beans want to be turned half as often.",
            Self::HeavyDrum => "The drum holds its heat. Fewer hot spots.",
            Self::CoolingTray => "Beans stop the moment they leave the drum. Everybody else's roast on for a breath.",
            Self::SecondPortion => "One portion of beans in four turns out to be two.",
            Self::HouseSpecial => "Coffees from found recipes cost a fifth more.",
            Self::WarmWelcome => "The first minute of waiting bothers nobody.",
            Self::Regulars => "Neighbours like you twice as fast when they get their favourite drink.",
            Self::BigKiln => "Twelve cups fit into the kiln.",
            Self::Kintsugi => "No cup is worse than three stars. You mend them with gold.",
            Self::Offcuts => "Every piece of furniture leaves one wood over.",
            Self::MasterJoint => "Everything you build is at least four stars.",
            Self::DeepPockets => "Every find is one more.",
            Self::EverySeason => "Something lies in every place, every day.",
            Self::CleanAxe => "The glint on axe and pick lasts longer, so more blows strike twice.",
            Self::Crown => "Berries and flowers fall out of every tree you fell.",
            Self::TrueEar => "Rocks that hide a crystal sparkle from afar.",
            Self::SoftStrike => "Crystals never break, whatever the last blow was like.",
            Self::DryFarming => "Bushes grow without any water. They bear a quarter fewer cherries.",
            Self::Clockwork => "Machines work twice as fast. What you wash and roast by hand teaches you nothing.",
            Self::Purist => "Coffee without milk costs a third more, coffee with milk a third less.",
            Self::SlowCoffee => "Guests never mind waiting and tip half as much again. Only half as many come.",
            Self::OwnHands => "Machines stand still. A third of what your own work lacks is forgiven.",
            Self::NightOwl => "You wake up at nine. Guests come until eleven at night, and tip double after seven.",
            Self::WildHeart => "Wild coffee is ripe again every morning.",
            Self::NightShift => "Machines go on for four hours after you fall asleep.",
            Self::OnTheHouse => "Every fifth cup is free. Its guest becomes a friend four times as fast.",
            Self::Gallery => "Every cup on your shelf adds one charm, up to twelve.",
            Self::Tinker => "Gadgets at the market cost a quarter less.",
            Self::LightFeet => "You walk a quarter faster and never dash.",
        }
    }
}

impl Skill {
    pub const ALL: [Self; 12] = [
        Self::Gardening, Self::Picking, Self::Washing, Self::Drying, Self::Roasting, Self::Brewing, Self::Hosting, Self::Pottery, Self::Carpentry, Self::Foraging, Self::Woodcutting,
        Self::Mining,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Gardening => "Gardening",
            Self::Picking => "Picking",
            Self::Washing => "Washing",
            Self::Drying => "Drying",
            Self::Roasting => "Roasting",
            Self::Brewing => "Brewing",
            Self::Hosting => "Hosting",
            Self::Pottery => "Pottery",
            Self::Carpentry => "Carpentry",
            Self::Foraging => "Foraging",
            Self::Woodcutting => "Woodcutting",
            Self::Mining => "Mining",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Gardening => "drop",
            Self::Picking => "cherry_valley",
            Self::Washing => "washed_valley",
            Self::Drying => "sun",
            Self::Roasting => "medium_valley",
            Self::Brewing => "espresso",
            Self::Hosting => "heart",
            Self::Pottery => "vase",
            Self::Carpentry => "hammer",
            Self::Foraging => "berry",
            Self::Woodcutting => "wood",
            Self::Mining => "copper",
        }
    }

    /// How you get better at it.
    pub fn grows_by(self) -> &'static str {
        match self {
            Self::Gardening => "planting and watering",
            Self::Picking => "picking cherries, the riper the better",
            Self::Washing => "washing beans at the mill",
            Self::Drying => "spreading, turning and collecting beans",
            Self::Roasting => "roasting",
            Self::Brewing => "every cup from your bench",
            Self::Hosting => "serving guests",
            Self::Pottery => "shaping cups on the wheel",
            Self::Carpentry => "building furniture",
            Self::Foraging => "picking up what lies around",
            Self::Woodcutting => "felling trees in the Whispering Timber",
            Self::Mining => "breaking rocks in Copper Hollow",
        }
    }

    fn plan(self) -> Plan {
        use Perk::*;
        use Stat::*;
        let plan = |left, right, perks, crown, more| Plan { left, right, perks, crown, more };
        match self {
            Self::Gardening => plan((Growth, 0.05), (Dew, 0.06), [Mulch, RainDance], "Green thumb", &[(Growth, 0.1), (Dew, 0.1)]),
            Self::Picking => plan((Cherries, 0.04), (PickCare, 0.08), [LongBranch, NoBirds], "Quick fingers", &[(Cherries, 0.08), (PickCare, 0.1)]),
            Self::Washing => plan((MillCare, 0.05), (HelperCare, 0.07), [Flywheel, FineSieve], "Miller", &[(MillCare, 0.1), (Helpers, 0.1)]),
            Self::Drying => plan((Sun, 0.05), (Fresh, 0.1), [EveningSun, LazyBeans], "Sunday child", &[(Sun, 0.1), (Fresh, 0.2)]),
            Self::Roasting => plan((RoastCare, 0.05), (HelperCare, 0.07), [HeavyDrum, CoolingTray], "Nose for smoke", &[(RoastCare, 0.1), (Price, 0.03)]),
            Self::Brewing => plan((BrewCare, 0.04), (Frugal, 0.04), [SecondPortion, HouseSpecial], "Barista", &[(BrewCare, 0.08), (Price, 0.04)]),
            Self::Hosting => plan((Tips, 0.05), (Friends, 0.07), [WarmWelcome, Regulars], "Good company", &[(Tips, 0.08), (Friends, 0.12)]),
            Self::Pottery => plan((ClayCare, 0.05), (Thrift, 0.05), [BigKiln, Kintsugi], "Centred", &[(ClayCare, 0.12), (Charm, 0.05)]),
            Self::Carpentry => plan((JointCare, 0.05), (Thrift, 0.05), [Offcuts, MasterJoint], "Measured twice", &[(JointCare, 0.12), (Charm, 0.05)]),
            Self::Foraging => plan((Gather, 0.07), (Finds, 0.05), [DeepPockets, EverySeason], "Nose to the ground", &[(Gather, 0.12), (Walk, 0.03)]),
            Self::Woodcutting => plan((Timber, 0.07), (Strength, 0.05), [CleanAxe, Crown], "Lumberjack", &[(Timber, 0.15), (Strength, 0.08)]),
            Self::Mining => plan((Ore, 0.07), (Strength, 0.05), [TrueEar, SoftStrike], "Old miner", &[(Ore, 0.15), (Strength, 0.08)]),
        }
    }

    fn care(self) -> Option<Stat> {
        match self {
            Self::Picking => Some(Stat::PickCare),
            Self::Washing => Some(Stat::MillCare),
            Self::Roasting => Some(Stat::RoastCare),
            Self::Brewing => Some(Stat::BrewCare),
            Self::Pottery => Some(Stat::ClayCare),
            Self::Carpentry => Some(Stat::JointCare),
            _ => None,
        }
    }
}

type Gain = (Stat, f32);

struct Plan {
    left: Gain,
    right: Gain,
    perks: [Perk; 2],
    crown: &'static str,
    more: &'static [Gain],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Bud,
    /// Stronger, with a name.
    Blossom,
    /// Changes how something is done, often at a price.
    Lantern,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub id: u16,
    pub at: (f32, f32),
    pub size: Size,
    /// Which of the six great branches it grows on. Nodes between two belong to the first.
    pub branch: usize,
    pub name: &'static str,
    pub gains: Vec<Gain>,
    pub perk: Option<Perk>,
}

impl Node {
    pub fn lines(&self) -> Vec<String> {
        let gains = self.gains.iter().map(|(stat, by)| format!("{}% {}", (by * 100.0).round(), stat.about()));
        gains.chain(self.perk.map(|p| p.about().to_string())).collect()
    }
}

#[derive(Default)]
pub struct Tree {
    pub nodes: Vec<Node>,
    /// Pairs of places in `nodes`.
    pub twigs: Vec<(usize, usize)>,
    /// Nodes that can be taken first.
    pub roots: Vec<usize>,
    /// How much the twigs bend.
    pub curl: f32,
}

impl Tree {
    fn grow(&mut self, id: u16, at: (f32, f32), branch: usize, size: Size, name: &'static str, gains: &[Gain], perk: Option<Perk>) -> usize {
        self.nodes.push(Node { id, at, size, branch, name, gains: gains.to_vec(), perk });
        self.nodes.len() - 1
    }

    pub fn find(&self, id: u16) -> Option<usize> {
        self.nodes.iter().position(|n| n.id == id)
    }

    fn beside(&self, i: usize) -> impl Iterator<Item = usize> {
        self.twigs.iter().filter_map(move |&(a, b)| if a == i { Some(b) } else if b == i { Some(a) } else { None })
    }

    pub fn can_take(&self, i: usize, taken: &BTreeSet<u16>) -> bool {
        !taken.contains(&self.nodes[i].id) && (self.roots.contains(&i) || self.beside(i).any(|j| taken.contains(&self.nodes[j].id)))
    }

    /// The cheapest way from what has grown to this node. It starts with the taken node it leaves from, if there is one.
    pub fn way(&self, to: usize, taken: &BTreeSet<u16>) -> Vec<usize> {
        let has = |i: usize| taken.contains(&self.nodes[i].id);
        let mut before: Vec<Option<usize>> = vec![None; self.nodes.len()];
        let starts = (0..self.nodes.len()).filter(|&i| has(i)).chain(self.roots.iter().copied().filter(|&i| !has(i)));
        let mut next: VecDeque<usize> = starts.collect();
        let mut seen: BTreeSet<usize> = next.iter().copied().collect();
        while let Some(i) = next.pop_front() {
            if i == to {
                break;
            }
            for j in self.beside(i) {
                if seen.insert(j) {
                    before[j] = Some(i);
                    next.push_back(j);
                }
            }
        }
        let mut way: Vec<usize> = std::iter::successors(Some(to), |&i| before[i]).collect();
        way.reverse();
        way
    }

    /// Whether everything else still hangs on the tree without this one.
    pub fn can_give_back(&self, i: usize, taken: &BTreeSet<u16>) -> bool {
        let left = |j: usize| j != i && taken.contains(&self.nodes[j].id);
        let mut next: Vec<usize> = self.roots.iter().copied().filter(|&r| left(r)).collect();
        let mut seen = BTreeSet::new();
        while let Some(j) = next.pop() {
            if seen.insert(j) {
                next.extend(self.beside(j).filter(|&k| left(k)));
            }
        }
        taken.contains(&self.nodes[i].id) && seen.len() + 1 == self.nodes.iter().filter(|n| taken.contains(&n.id)).count()
    }
}

struct Cluster {
    name: &'static str,
    small: Gain,
    great: &'static [Gain],
}

struct Limb {
    name: &'static str,
    trunk: Gain,
    /// To the left, to the right, at the end.
    clusters: [Cluster; 3],
    keystone: Perk,
    /// Between this branch and the next.
    between: Perk,
    shared: [Gain; 2],
}

pub const BRANCHES: [&str; 6] = ["Earth", "Water", "Fire", "Hearth", "Hands", "Wind"];

fn limbs() -> [Limb; 6] {
    use Stat::*;
    let cluster = |name, small, great| Cluster { name, small, great };
    [
        Limb {
            name: BRANCHES[0],
            trunk: (Cherries, 0.01),
            clusters: [
                cluster("Old roots", (Growth, 0.02), &[(Growth, 0.08), (Wisdom, 0.03)]),
                cluster("Morning dew", (Dew, 0.03), &[(Dew, 0.1), (Walk, 0.02)]),
                cluster("Full baskets", (Cherries, 0.02), &[(Cherries, 0.06), (PickCare, 0.1)]),
            ],
            keystone: Perk::DryFarming,
            between: Perk::WildHeart,
            shared: [(Fresh, 0.05), (Sun, 0.02)],
        },
        Limb {
            name: BRANCHES[1],
            trunk: (MillCare, 0.01),
            clusters: [
                cluster("Steady stream", (MillCare, 0.025), &[(MillCare, 0.08), (Fresh, 0.1)]),
                cluster("Long summer", (Sun, 0.025), &[(Sun, 0.08), (Slow, 0.03)]),
                cluster("Patient machines", (Helpers, 0.04), &[(Helpers, 0.12), (HelperCare, 0.12)]),
            ],
            keystone: Perk::Clockwork,
            between: Perk::NightShift,
            shared: [(HelperCare, 0.04), (Helpers, 0.03)],
        },
        Limb {
            name: BRANCHES[2],
            trunk: (RoastCare, 0.01),
            clusters: [
                cluster("Even flame", (RoastCare, 0.025), &[(RoastCare, 0.08), (HelperCare, 0.08)]),
                cluster("Calm pour", (BrewCare, 0.02), &[(BrewCare, 0.07), (Patience, 0.1)]),
                cluster("Nothing wasted", (Frugal, 0.02), &[(Frugal, 0.07), (Haggle, 0.04)]),
            ],
            keystone: Perk::Purist,
            between: Perk::OnTheHouse,
            shared: [(Price, 0.01), (Tips, 0.02)],
        },
        Limb {
            name: BRANCHES[3],
            trunk: (Friends, 0.02),
            clusters: [
                cluster("Good listener", (Friends, 0.04), &[(Friends, 0.12), (Wisdom, 0.03)]),
                cluster("Round numbers", (Tips, 0.03), &[(Tips, 0.09), (Price, 0.02)]),
                cluster("A nice place to sit", (Charm, 0.02), &[(Charm, 0.08), (Patience, 0.15)]),
            ],
            keystone: Perk::SlowCoffee,
            between: Perk::Gallery,
            shared: [(Charm, 0.01), (Price, 0.01)],
        },
        Limb {
            name: BRANCHES[4],
            trunk: (Thrift, 0.01),
            clusters: [
                cluster("Clay under the nails", (ClayCare, 0.025), &[(ClayCare, 0.1), (Thrift, 0.05)]),
                cluster("Straight nails", (JointCare, 0.025), &[(JointCare, 0.1), (Thrift, 0.05)]),
                cluster("Sharp tools", (Strength, 0.02), &[(Timber, 0.1), (Ore, 0.1)]),
            ],
            keystone: Perk::OwnHands,
            between: Perk::Tinker,
            shared: [(Haggle, 0.01), (Timber, 0.03)],
        },
        Limb {
            name: BRANCHES[5],
            trunk: (Walk, 0.01),
            clusters: [
                cluster("Long strides", (Walk, 0.015), &[(Walk, 0.05), (Slow, 0.02)]),
                cluster("Sharp eyes", (Finds, 0.025), &[(Finds, 0.08), (Gather, 0.1)]),
                cluster("Open mind", (Wisdom, 0.02), &[(Wisdom, 0.08), (Slow, 0.03)]),
            ],
            keystone: Perk::NightOwl,
            between: Perk::LightFeet,
            shared: [(Gather, 0.03), (Dew, 0.02)],
        },
    ]
}

const TRUNK: [f32; 6] = [62.0, 108.0, 156.0, 206.0, 258.0, 312.0];
/// Reach of a wreath of buds around its blossom.
const WREATH: f32 = 34.0;

/// Six branches, one for each stone. Each carries three wreaths and ends in a lantern; twigs join it to its neighbours.
fn great_tree() -> Tree {
    let mut tree = Tree { curl: 1.0, ..Tree::default() };
    let polar = |angle: f32, r: f32| (angle.cos() * r, angle.sin() * r);
    let way = |branch: usize| TAU * (branch as f32 / 6.0 - 0.25);
    let mut trunks = Vec::new();
    let mut tips = Vec::new();
    let limbs = limbs();
    for (b, limb) in limbs.iter().enumerate() {
        let angle = way(b);
        let (dx, dy) = (angle.cos(), angle.sin());
        // Branches wind a little, like real ones.
        let along = |r: f32, side: f32| (dx * r - dy * side, dy * r + dx * side);
        let id = |slot: u16| b as u16 * 100 + slot;
        let trunk: Vec<usize> = TRUNK.iter().enumerate().map(|(i, &r)| tree.grow(id(i as u16), along(r, 11.0 * (i as f32 * 1.9).sin()), b, Size::Bud, limb.name, &[limb.trunk], None)).collect();
        tree.roots.push(trunk[0]);
        tree.twigs.extend(trunk.windows(2).map(|w| (w[0], w[1])));
        for (c, cluster) in limb.clusters.iter().enumerate() {
            let (r, side, from) = [(262.0, -84.0, trunk[3]), (262.0, 84.0, trunk[3]), (398.0, 0.0, trunk[5])][c];
            let middle = along(r, side);
            let towards = tree.nodes[from].at;
            let first = (towards.1 - middle.1).atan2(towards.0 - middle.0);
            let slot = 10 + 10 * c as u16;
            let wreath: Vec<usize> = (0..6)
                .map(|i| {
                    let (x, y) = polar(first + TAU * i as f32 / 6.0, WREATH);
                    tree.grow(id(slot + i), (middle.0 + x, middle.1 + y), b, Size::Bud, cluster.name, &[cluster.small], None)
                })
                .collect();
            let blossom = tree.grow(id(slot + 6), middle, b, Size::Blossom, cluster.name, cluster.great, None);
            tree.twigs.push((from, wreath[0]));
            tree.twigs.extend((0..6).map(|i| (wreath[i], wreath[(i + 1) % 6])));
            tree.twigs.extend([(wreath[2], blossom), (wreath[4], blossom)]);
            if c == 2 {
                let lantern = tree.grow(id(40), along(488.0, 0.0), b, Size::Lantern, limb.keystone.name(), &[], Some(limb.keystone));
                tree.twigs.push((wreath[3], lantern));
                tips.push((wreath[5], wreath[1]));
            }
        }
        trunks.push(trunk);
    }
    for (b, limb) in limbs.iter().enumerate() {
        let next = (b + 1) % 6;
        let id = |slot: u16| b as u16 * 100 + slot;
        let between = |share: f32, r: f32| polar(way(b) + TAU / 6.0 * share, r);
        let bow = [0.33, 0.67].map(|k| (k, 150.0));
        let inner: Vec<usize> = bow.iter().enumerate().map(|(i, &(k, r))| tree.grow(id(50 + i as u16), between(k, r), b, Size::Bud, "Side shoot", &[limb.shared[i]], None)).collect();
        tree.twigs.extend([(trunks[b][2], inner[0]), (inner[0], inner[1]), (inner[1], trunks[next][2])]);
        let outer: Vec<usize> = [0.2, 0.35, 0.65, 0.8]
            .iter()
            .enumerate()
            .map(|(i, &k)| tree.grow(id(60 + i as u16), between(k, 404.0 + 22.0 * (k * std::f32::consts::PI).sin()), b, Size::Bud, "Long twig", &[limb.shared[i % 2]], None))
            .collect();
        let lantern = tree.grow(id(70), between(0.5, 440.0), b, Size::Lantern, limb.between.name(), &[], Some(limb.between));
        let ends = [tips[b], tips[next]].map(|(a, c)| (a, c));
        let near = |tree: &Tree, (a, c): (usize, usize), to: usize| {
            let far = |i: usize| (tree.nodes[i].at.0 - tree.nodes[to].at.0).hypot(tree.nodes[i].at.1 - tree.nodes[to].at.1);
            if far(a) < far(c) { a } else { c }
        };
        let (start, end) = (near(&tree, ends[0], outer[0]), near(&tree, ends[1], outer[3]));
        tree.twigs.extend([(start, outer[0]), (outer[0], outer[1]), (outer[1], lantern), (lantern, outer[2]), (outer[2], outer[3]), (outer[3], end)]);
    }
    tree
}

/// The figure of a craft. Two sides lead to a lantern each, and somewhere there is a blossom.
fn small_tree(skill: Skill) -> Tree {
    let mut tree = Tree { curl: 0.35, ..Tree::default() };
    let plan = skill.plan();
    let form = form(skill);
    let half = |(stat, by): Gain| (stat, by * 0.5);
    for &(id, x, y) in form.buds {
        let lantern = |perk: Perk| (Size::Lantern, perk.name(), Vec::new(), Some(perk));
        let bud = |gains: Vec<Gain>| (Size::Bud, skill.name(), gains, None);
        let (size, name, gains, perk) = match id {
            0 => bud(vec![half(plan.left), half(plan.right)]),
            1 | 2 => bud(vec![plan.left]),
            3 | 4 => bud(vec![plan.right]),
            5 => lantern(plan.perks[0]),
            6 => lantern(plan.perks[1]),
            7 => bud(vec![plan.left, plan.right]),
            8 => bud(vec![(Stat::Wisdom, 0.03)]),
            9 => (Size::Blossom, plan.crown, plan.more.to_vec(), None),
            _ => bud(vec![half(if id % 2 == 0 { plan.left } else { plan.right })]),
        };
        tree.grow(id, (x, y), skill as usize % 6, size, name, &gains, perk);
    }
    let place = |id: u16| form.buds.iter().position(|b| b.0 == id).expect("threads join buds of the form");
    tree.twigs = form.threads.iter().map(|&(a, b)| (place(a), place(b))).collect();
    tree.roots.push(place(0));
    tree
}

pub static GREAT: LazyLock<Tree> = LazyLock::new(great_tree);
pub static SMALL: LazyLock<Vec<Tree>> = LazyLock::new(|| Skill::ALL.into_iter().map(small_tree).collect());

/// Which tree somebody looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Great,
    Of(Skill),
}

impl Which {
    /// The great tree, then the small ones.
    pub fn all() -> impl Iterator<Item = Self> {
        [Self::Great].into_iter().chain(Skill::ALL.map(Self::Of))
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Great => "The great tree",
            Self::Of(skill) => skill.name(),
        }
    }

    pub fn tree(self) -> &'static Tree {
        match self {
            Self::Great => &GREAT,
            Self::Of(skill) => &SMALL[skill as usize],
        }
    }

    /// Experience from one level to the next.
    fn step(self, level: u32) -> u32 {
        match self {
            Self::Great => 60 + 14 * level,
            Self::Of(_) => 25 + 18 * level,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub level: u32,
    /// How far it is on the way to the next.
    pub done: u32,
    pub step: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Growth {
    lived: f32,
    practised: BTreeMap<Skill, f32>,
    great: BTreeSet<u16>,
    small: BTreeMap<Skill, BTreeSet<u16>>,
    /// Things that were an experience the first time.
    firsts: BTreeSet<String>,
}

const NOTHING: &BTreeSet<u16> = &BTreeSet::new();

impl Growth {
    pub fn taken(&self, which: Which) -> &BTreeSet<u16> {
        match which {
            Which::Great => &self.great,
            Which::Of(skill) => self.small.get(&skill).unwrap_or(NOTHING),
        }
    }

    pub fn level(&self, which: Which) -> Level {
        let mut done = match which {
            Which::Great => self.lived,
            Which::Of(skill) => self.practised.get(&skill).copied().unwrap_or(0.0),
        } as u32;
        let mut level = 0;
        while done >= which.step(level) {
            done -= which.step(level);
            level += 1;
        }
        Level { level, done, step: which.step(level) }
    }

    /// Points that have not been spent. A small tree is full at some point.
    pub fn points(&self, which: Which) -> u32 {
        let (tree, taken) = (which.tree(), self.taken(which));
        let taken = tree.nodes.iter().filter(|n| taken.contains(&n.id)).count();
        (self.level(which).level.min(tree.nodes.len() as u32)).saturating_sub(taken as u32)
    }

    pub fn take(&mut self, which: Which, i: usize) -> bool {
        let tree = which.tree();
        if self.points(which) == 0 || !tree.can_take(i, self.taken(which)) {
            return false;
        }
        self.set(which).insert(tree.nodes[i].id)
    }

    pub fn give_back(&mut self, which: Which, i: usize) -> bool {
        let tree = which.tree();
        tree.can_give_back(i, self.taken(which)) && self.set(which).remove(&tree.nodes[i].id)
    }

    fn set(&mut self, which: Which) -> &mut BTreeSet<u16> {
        match which {
            Which::Great => &mut self.great,
            Which::Of(skill) => self.small.entry(skill).or_default(),
        }
    }

    fn grown(&self) -> impl Iterator<Item = &'static Node> {
        let of = move |which: Which| which.tree().nodes.iter().filter(move |n| self.taken(which).contains(&n.id));
        of(Which::Great).chain(self.small.keys().flat_map(move |&skill| of(Which::Of(skill))))
    }

    pub fn stat(&self, stat: Stat) -> f32 {
        self.grown().flat_map(|n| &n.gains).filter(|(s, _)| *s == stat).map(|(_, by)| by).sum()
    }

    /// Everything that adds up, and every perk.
    pub fn sum(&self) -> (BTreeMap<Stat, f32>, BTreeSet<Perk>) {
        let mut stats = BTreeMap::new();
        for (stat, by) in self.grown().flat_map(|n| &n.gains) {
            *stats.entry(*stat).or_default() += by;
        }
        (stats, self.grown().filter_map(|n| n.perk).collect())
    }

    pub fn has(&self, perk: Perk) -> bool {
        self.grown().any(|n| n.perk == Some(perk))
    }

    /// Lifts a result by what has been learned.
    pub fn polish(&self, skill: Skill, score: f32) -> f32 {
        let care = skill.care().map_or(0.0, |stat| self.stat(stat)) + if self.has(Perk::OwnHands) { 0.33 } else { 0.0 };
        score + (1.0 - score).max(0.0) * care.min(0.75)
    }

    pub fn live(&mut self, experience: f32) {
        self.lived += experience * (1.0 + self.stat(Stat::Wisdom));
    }

    /// Something was done, better or worse. A bit of everything ends up in the great tree.
    pub fn practise(&mut self, skill: Skill, experience: f32) {
        *self.practised.entry(skill).or_default() += experience * (1.0 + self.stat(Stat::Wisdom));
        self.live(experience * 0.5);
    }

    /// Whether this is the first time.
    pub fn first(&mut self, thing: &str, experience: f32) -> bool {
        let new = self.firsts.insert(thing.into());
        if new {
            self.live(experience);
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trees() -> impl Iterator<Item = (Which, &'static Tree)> {
        Which::all().map(|w| (w, w.tree()))
    }

    #[test]
    fn every_node_can_be_reached_and_none_overlap() {
        for (which, tree) in trees() {
            let mut taken = BTreeSet::new();
            while let Some(i) = (0..tree.nodes.len()).find(|&i| tree.can_take(i, &taken)) {
                taken.insert(tree.nodes[i].id);
            }
            assert_eq!(taken.len(), tree.nodes.len(), "{which:?}");
            for (i, a) in tree.nodes.iter().enumerate() {
                for b in &tree.nodes[..i] {
                    let gap = (a.at.0 - b.at.0).hypot(a.at.1 - b.at.1);
                    assert!(gap > 23.0, "{which:?}: {} and {} are {gap} apart", a.id, b.id);
                }
            }
        }
        assert!(GREAT.nodes.len() > 170, "{}", GREAT.nodes.len());
    }

    #[test]
    fn every_perk_grows_somewhere() {
        let all: BTreeSet<Perk> = trees().flat_map(|(_, t)| &t.nodes).filter_map(|n| n.perk).collect();
        assert_eq!(all.len(), Perk::LightFeet as usize + 1);
    }

    #[test]
    fn points_are_earned_and_twigs_cannot_be_cut_off() {
        let mut growth = Growth::default();
        assert!(!growth.take(Which::Great, GREAT.roots[0]));
        growth.live(2000.0);
        let before = growth.points(Which::Great);
        let (first, second) = (GREAT.find(0).unwrap(), GREAT.find(1).unwrap());
        assert!(!growth.take(Which::Great, second) && growth.take(Which::Great, first) && growth.take(Which::Great, second));
        assert_eq!(growth.points(Which::Great), before - 2);
        assert!((growth.stat(Stat::Cherries) - 0.02).abs() < 1e-6);
        assert_eq!(GREAT.way(GREAT.find(4).unwrap(), growth.taken(Which::Great)).len(), 4);
        assert_eq!(GREAT.way(GREAT.find(102).unwrap(), growth.taken(Which::Great)).len(), 3);
        assert!(!growth.give_back(Which::Great, first) && growth.give_back(Which::Great, second));
    }

    #[test]
    fn even_with_everything_nothing_gets_out_of_hand() {
        let mut growth = Growth::default();
        growth.lived = 1e7;
        for (which, tree) in trees() {
            growth.set(which).extend(tree.nodes.iter().map(|n| n.id));
        }
        for (stat, most) in [(Stat::Walk, 0.4), (Stat::Tips, 0.8), (Stat::Price, 0.3), (Stat::Haggle, 0.3), (Stat::Growth, 0.6), (Stat::Cherries, 0.6), (Stat::Frugal, 0.5), (Stat::Wisdom, 0.8), (Stat::Slow, 0.3), (Stat::Sun, 0.8)] {
            assert!(growth.stat(stat) < most, "{stat:?}: {}", growth.stat(stat));
        }
    }
}
