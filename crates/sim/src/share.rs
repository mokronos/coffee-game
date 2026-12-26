//! One valley for several players. The game of the host is the truth. Everybody else acts on a copy at once and sends
//! what changed as a deed. The host carries it out as a whole or refuses it, and tells everybody how the valley looks now.
//!
//! `divide!` says for every field of the game whom it belongs to, and how two changes to it at the same time go together.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{
    beans::{Beans, Form, Pantry, Variety},
    belts::{Belt, Line},
    boons::Boon,
    decor::Piece,
    farm::{Bed, Plot},
    game::{Best, Game, Record, Today, Upgrade},
    gear::{Gear, Part},
    guests::Coffee,
    look::Look,
    material::Material,
    matter::{Fire, Loose},
    pack::Packed,
    pastimes::Bather,
    pottery::{Kiln, Vessel},
    recipes::Drink,
    rng::Rng,
    skills::Growth,
    stash::{Cask, Emptied},
    story::Wish,
    weather::Omens,
};

/// So many dropped things everybody can number before they reach the numbers of the next one.
const NUMBERS: u32 = 1 << 21;

/// How a change is noticed, and how it is made to something that others may have changed since.
trait Rule<T> {
    type Change: Serialize + DeserializeOwned + Clone + std::fmt::Debug;

    fn change(old: &T, new: &T) -> Option<Self::Change>;

    /// False if it does not fit any more, because somebody else was faster.
    fn make(at: &mut T, change: &Self::Change) -> bool;
}

/// Only the host moves it.
struct Host;
impl<T> Rule<T> for Host {
    type Change = ();
    fn change(_: &T, _: &T) -> Option<()> {
        None
    }
    fn make(_: &mut T, (): &()) -> bool {
        true
    }
}

/// An amount. Whatever everybody adds and takes adds up.
struct Sum;
impl Rule<u32> for Sum {
    type Change = i64;
    fn change(old: &u32, new: &u32) -> Option<i64> {
        (old != new).then(|| *new as i64 - *old as i64)
    }
    fn make(at: &mut u32, by: &i64) -> bool {
        u32::try_from(*at as i64 + by).map(|sum| *at = sum).is_ok()
    }
}
impl Rule<f32> for Sum {
    type Change = f32;
    fn change(old: &f32, new: &f32) -> Option<f32> {
        (old != new).then(|| new - old)
    }
    fn make(at: &mut f32, by: &f32) -> bool {
        *at = (*at + by).max(0.0);
        true
    }
}

/// Amounts of many kinds.
struct Sums;
impl<K: Ord + Clone + Serialize + DeserializeOwned + std::fmt::Debug, N: Copy + Default + Into<i64> + TryFrom<i64>> Rule<BTreeMap<K, N>> for Sums {
    type Change = Vec<(K, i64)>;
    fn change(old: &BTreeMap<K, N>, new: &BTreeMap<K, N>) -> Option<Self::Change> {
        let amount = |of: &BTreeMap<K, N>, key: &K| of.get(key).copied().unwrap_or_default().into();
        let keys: BTreeSet<&K> = old.keys().chain(new.keys()).collect();
        some(keys.into_iter().map(|key| (key.clone(), amount(new, key) - amount(old, key))).filter(|(_, by)| *by != 0).collect())
    }
    fn make(at: &mut BTreeMap<K, N>, change: &Self::Change) -> bool {
        change.iter().all(|(key, by)| {
            let amount = at.entry(key.clone()).or_default();
            N::try_from((*amount).into() + by).map(|sum| *amount = sum).is_ok()
        })
    }
}

/// Something that happens to each of these only once.
struct Once;
impl<K: Ord + Clone + Serialize + DeserializeOwned + std::fmt::Debug> Rule<BTreeSet<K>> for Once {
    type Change = Vec<K>;
    fn change(old: &BTreeSet<K>, new: &BTreeSet<K>) -> Option<Vec<K>> {
        some(new.difference(old).cloned().collect())
    }
    fn make(at: &mut BTreeSet<K>, new: &Vec<K>) -> bool {
        new.iter().all(|key| at.insert(key.clone()))
    }
}

/// Goes from one state to another, for whoever comes first. Two who want the same do not disturb each other.
struct First;
impl<T: PartialEq + Clone + Serialize + DeserializeOwned + std::fmt::Debug> Rule<T> for First {
    type Change = (T, T);
    fn change(old: &T, new: &T) -> Option<(T, T)> {
        (old != new).then(|| (old.clone(), new.clone()))
    }
    fn make(at: &mut T, (old, new): &(T, T)) -> bool {
        let fits = at == old || at == new;
        if fits {
            *at = new.clone();
        }
        fits
    }
}

/// The same for every entry of its own.
struct Firsts;
impl<K, V> Rule<BTreeMap<K, V>> for Firsts
where
    K: Ord + Clone + Serialize + DeserializeOwned + std::fmt::Debug,
    V: PartialEq + Clone + Serialize + DeserializeOwned + std::fmt::Debug,
{
    type Change = Vec<(K, Option<V>, Option<V>)>;
    fn change(old: &BTreeMap<K, V>, new: &BTreeMap<K, V>) -> Option<Self::Change> {
        let keys: BTreeSet<&K> = old.keys().chain(new.keys()).collect();
        some(keys.into_iter().map(|key| (key.clone(), old.get(key).cloned(), new.get(key).cloned())).filter(|(_, old, new)| old != new).collect())
    }
    fn make(at: &mut BTreeMap<K, V>, change: &Self::Change) -> bool {
        change.iter().all(|(key, old, new)| {
            let fits = at.get(key) == old.as_ref();
            if fits {
                match new {
                    Some(new) => _ = at.insert(key.clone(), new.clone()),
                    None => _ = at.remove(key),
                }
            }
            fits
        })
    }
}

/// The best cup of each kind stays, whoever made it.
struct Finest;
impl Rule<BTreeMap<Drink, Best>> for Finest {
    type Change = Vec<(Drink, Best)>;
    fn change(old: &BTreeMap<Drink, Best>, new: &BTreeMap<Drink, Best>) -> Option<Self::Change> {
        some(new.iter().filter(|(drink, best)| old.get(drink) != Some(best)).map(|(drink, best)| (*drink, *best)).collect())
    }
    fn make(at: &mut BTreeMap<Drink, Best>, change: &Self::Change) -> bool {
        for (drink, best) in change {
            if at.get(drink).is_none_or(|old| old.score < best.score) {
                at.insert(*drink, *best);
            }
        }
        true
    }
}

/// Something in a list that is changed where it stands.
trait Kept: Clone + PartialEq + Serialize + DeserializeOwned + std::fmt::Debug {
    /// Whether it is still what somebody saw when they reached for it. Time may have passed for it.
    fn is_still(&self, seen: &Self) -> bool;

    /// Takes over whatever somebody changed about it.
    fn turn(&mut self, seen: &Self, now: &Self) -> bool;
}

fn take<T: PartialEq + Clone>(at: &mut T, seen: &T, now: &T) {
    if seen != now {
        *at = now.clone();
    }
}

impl Kept for Plot {
    fn is_still(&self, seen: &Self) -> bool {
        (self.bush, self.rich) == (seen.bush, seen.rich)
    }
    fn turn(&mut self, seen: &Self, now: &Self) -> bool {
        take(&mut self.bush, &seen.bush, &now.bush);
        take(&mut self.watered, &seen.watered, &now.watered);
        take(&mut self.rich, &seen.rich, &now.rich);
        true
    }
}

impl Kept for Bed {
    fn is_still(&self, seen: &Self) -> bool {
        let what = |bed: &Self| bed.beans.map(|b| (b.variety, b.amount));
        what(self) == what(seen)
    }
    fn turn(&mut self, seen: &Self, now: &Self) -> bool {
        take(&mut self.beans, &seen.beans, &now.beans);
        take(&mut self.dryness, &seen.dryness, &now.dryness);
        take(&mut self.still_hours, &seen.still_hours, &now.still_hours);
        true
    }
}

impl Kept for u8 {
    fn is_still(&self, seen: &Self) -> bool {
        self == seen
    }
    fn turn(&mut self, _: &Self, now: &Self) -> bool {
        *self = *now;
        true
    }
}

impl Kept for Fire {
    fn is_still(&self, _: &Self) -> bool {
        true
    }
    fn turn(&mut self, seen: &Self, now: &Self) -> bool {
        self.wood += now.wood - seen.wood;
        self.ash += now.ash - seen.ash;
        self.coal += now.coal - seen.coal;
        take(&mut self.lit, &seen.lit, &now.lit);
        self.wood.min(self.ash).min(self.coal) > -0.01
    }
}

impl Kept for Belt {
    fn is_still(&self, seen: &Self) -> bool {
        self.path == seen.path && self.crates.len() == seen.crates.len()
    }
    fn turn(&mut self, seen: &Self, now: &Self) -> bool {
        take(&mut self.running, &seen.running, &now.running);
        true
    }
}

impl Kept for Loose {
    fn is_still(&self, seen: &Self) -> bool {
        (self.what, self.burning) == (seen.what, seen.burning)
    }
    fn turn(&mut self, _: &Self, now: &Self) -> bool {
        *self = *now;
        true
    }
}

impl Kept for Emptied {
    fn is_still(&self, seen: &Self) -> bool {
        self == seen
    }
    fn turn(&mut self, _: &Self, now: &Self) -> bool {
        *self = *now;
        true
    }
}

impl Kept for Cask {
    fn is_still(&self, seen: &Self) -> bool {
        self == seen
    }
    fn turn(&mut self, _: &Self, now: &Self) -> bool {
        *self = *now;
        true
    }
}

/// A row in which everything keeps its place, like the plots of a field.
struct Row;
fn step<T: Kept>(old: &[T], new: &[T]) -> Option<(Vec<(usize, T, T)>, Vec<T>)> {
    let turned: Vec<_> = old.iter().zip(new).enumerate().filter(|(_, (old, new))| old != new).map(|(i, (old, new))| (i, old.clone(), new.clone())).collect();
    let added = new.get(old.len()..).unwrap_or_default().to_vec();
    (!turned.is_empty() || !added.is_empty()).then_some((turned, added))
}
fn turn<T: Kept>(at: &mut [T], turned: &[(usize, T, T)]) -> bool {
    turned.iter().all(|(i, seen, now)| at.get_mut(*i).is_some_and(|thing| thing.is_still(seen) && thing.turn(seen, now)))
}
impl<T: Kept> Rule<Vec<T>> for Row {
    type Change = (Vec<(usize, T, T)>, Vec<T>);
    fn change(old: &Vec<T>, new: &Vec<T>) -> Option<Self::Change> {
        step(old, new)
    }
    fn make(at: &mut Vec<T>, (turned, added): &Self::Change) -> bool {
        let fits = turn(at, turned);
        at.extend(added.iter().cloned());
        fits
    }
}
impl<T: Kept, const N: usize> Rule<[T; N]> for Row {
    type Change = Vec<(usize, T, T)>;
    fn change(old: &[T; N], new: &[T; N]) -> Option<Self::Change> {
        step(old, new).map(|(turned, _)| turned)
    }
    fn make(at: &mut [T; N], turned: &Self::Change) -> bool {
        turn(at, turned)
    }
}

/// Things with a name or a number of their own.
trait Named: Kept {
    type Name: PartialEq;
    fn name(&self) -> Self::Name;
}
impl Named for Loose {
    type Name = u32;
    fn name(&self) -> u32 {
        self.id
    }
}
impl Named for Belt {
    type Name = Line;
    fn name(&self) -> Line {
        self.line
    }
}
impl Named for Emptied {
    type Name = (i32, i32);
    fn name(&self) -> (i32, i32) {
        self.at
    }
}
impl Named for Cask {
    type Name = (i32, i32);
    fn name(&self) -> (i32, i32) {
        self.at
    }
}

struct Things;
impl<T: Named> Rule<Vec<T>> for Things {
    /// What it was, and what became of it.
    type Change = Vec<(Option<T>, Option<T>)>;
    fn change(old: &Vec<T>, new: &Vec<T>) -> Option<Self::Change> {
        if old == new {
            return None;
        }
        let find = |list: &Vec<T>, thing: &T| list.iter().find(|other| other.name() == thing.name()).cloned();
        let gone = old.iter().map(|thing| (Some(thing.clone()), find(new, thing))).filter(|(old, new)| old != new);
        let come = new.iter().filter(|thing| find(old, thing).is_none()).map(|thing| (None, Some(thing.clone())));
        some(gone.chain(come).collect())
    }
    fn make(at: &mut Vec<T>, change: &Self::Change) -> bool {
        change.iter().all(|(seen, now)| {
            let Some(name) = seen.as_ref().or(now.as_ref()).map(Named::name) else { return false };
            let place = at.iter().position(|thing| thing.name() == name);
            match (place, seen, now) {
                (Some(i), Some(seen), Some(now)) => at[i].is_still(seen) && at[i].turn(seen, now),
                (Some(i), Some(seen), None) => at[i].is_still(seen) && at.remove(i).name() == name,
                (None, None, Some(now)) => {
                    at.push(now.clone());
                    true
                }
                _ => false,
            }
        })
    }
}

/// A heap in which only counts what is there, not where.
struct Heap;
impl<T: PartialEq + Clone + Serialize + DeserializeOwned + std::fmt::Debug> Rule<Vec<T>> for Heap {
    /// What was taken away, and what was added.
    type Change = (Vec<T>, Vec<T>);
    fn change(old: &Vec<T>, new: &Vec<T>) -> Option<Self::Change> {
        let (gone, come) = (without(old, new), without(new, old));
        (!gone.is_empty() || !come.is_empty()).then_some((gone, come))
    }
    fn make(at: &mut Vec<T>, (gone, come): &Self::Change) -> bool {
        let fits = gone.iter().all(|thing| at.iter().position(|other| other == thing).map(|i| at.remove(i)).is_some());
        at.extend(come.iter().cloned());
        fits
    }
}

/// Everything in one heap that is not in the other.
fn without<T: PartialEq + Clone>(heap: &[T], other: &[T]) -> Vec<T> {
    let mut left = other.to_vec();
    heap.iter().filter(|thing| left.iter().position(|other| other == *thing).map(|i| left.swap_remove(i)).is_none()).cloned().collect()
}

/// Stacks of beans, which mix.
struct Blend;
impl Rule<Pantry> for Blend {
    /// By how many a stack grew, and by how much good taste.
    type Change = Vec<(Variety, Form, i64, f32)>;
    fn change(old: &Pantry, new: &Pantry) -> Option<Self::Change> {
        let stack = |of: &Pantry, like: &Beans| of.iter().find(|b| (b.variety, b.form) == (like.variety, like.form)).map_or((0, 0.0), |b| (b.amount as i64, b.quality * b.amount as f32));
        let fresh = new.iter().filter(|b| stack(old, b).0 == 0);
        let change = old.iter().chain(fresh).map(|b| {
            let ((was, taste_was), (is, taste_is)) = (stack(old, b), stack(new, b));
            (b.variety, b.form, is - was, taste_is - taste_was)
        });
        some(change.filter(|c| c.2 != 0 || c.3 != 0.0).collect())
    }
    fn make(at: &mut Pantry, change: &Self::Change) -> bool {
        change.iter().all(|&(variety, form, by, taste)| {
            let old = at.take(variety, form, u32::MAX);
            let (amount, sum) = old.map_or((0, 0.0), |b| (b.amount as i64, b.quality * b.amount as f32));
            let Ok(amount) = u32::try_from(amount + by) else { return false };
            at.add(Beans { variety, form, amount, quality: ((sum + taste) / amount.max(1) as f32).clamp(0.0, 1.0) });
            true
        })
    }
}

/// Counts of a day.
struct Tally;
impl Rule<Today> for Tally {
    type Change = [u32; 3];
    fn change(old: &Today, new: &Today) -> Option<[u32; 3]> {
        (old != new).then(|| [new.cups.saturating_sub(old.cups), new.earned.saturating_sub(old.earned), new.tips.saturating_sub(old.tips)])
    }
    fn make(at: &mut Today, [cups, earned, tips]: &[u32; 3]) -> bool {
        *at = Today { cups: at.cups + cups, earned: at.earned + earned, tips: at.tips + tips };
        true
    }
}
impl Rule<Record> for Tally {
    type Change = (u32, Record);
    fn change(old: &Record, new: &Record) -> Option<(u32, Record)> {
        (old != new).then(|| (new.cups.saturating_sub(old.cups), *new))
    }
    fn make(at: &mut Record, (cups, new): &(u32, Record)) -> bool {
        at.cups += cups;
        at.best_art = at.best_art.max(new.best_art);
        at.best.iter_mut().zip(new.best).for_each(|(best, new)| *best = best.max(new));
        true
    }
}

/// The kiln, into which several people put their cups.
struct Oven;
impl Rule<Kiln> for Oven {
    /// Cups that were added, or what it was and what it is.
    type Change = (Vec<Vessel>, Option<(Kiln, Kiln)>);
    fn change(old: &Kiln, new: &Kiln) -> Option<Self::Change> {
        let filled = new.pots.strip_prefix(&*old.pots).filter(|_| (old.hours_left, old.logs) == (new.hours_left, new.logs));
        (old != new).then(|| match filled {
            Some(more) => (more.to_vec(), None),
            None => (Vec::new(), Some((old.clone(), new.clone()))),
        })
    }
    fn make(at: &mut Kiln, (more, whole): &Self::Change) -> bool {
        at.pots.extend(more);
        let Some((seen, now)) = whole else { return true };
        let fits = (&at.pots, at.logs, at.hours_left.is_some()) == (&seen.pots, seen.logs, seen.hours_left.is_some());
        if fits {
            *at = now.clone();
        }
        fits
    }
}

fn some<T>(list: Vec<T>) -> Option<Vec<T>> {
    (!list.is_empty()).then_some(list)
}

macro_rules! divide {
    (own { $($own:ident: $mine:ty,)* } common { $($field:ident: $type:ty = $rule:ident,)* } kept { $($kept:ident,)* }) => {
        /// What belongs to one player and comes along wherever they go.
        #[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
        #[serde(default)]
        pub struct Own { $($own: $mine,)* }

        /// What belongs to everybody in the valley.
        #[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
        pub struct Common { $($field: $type,)* }

        /// Whatever has changed in the valley.
        #[derive(Serialize, Deserialize, Clone, Debug, Default)]
        pub struct News { $($field: Option<$type>,)* }

        /// What somebody did to it.
        #[derive(Serialize, Deserialize, Clone, Debug)]
        pub struct Deed { $($field: Option<<$rule as Rule<$type>>::Change>,)* }

        impl Game {
            pub fn own(&self) -> Own {
                Own { $($own: self.$own.clone(),)* }
            }

            pub fn common(&self) -> Common {
                // Whoever adds a field to the game has to say here whom it belongs to.
                let Self { $($field,)* $($own: _,)* $($kept: _,)* } = self;
                Common { $($field: $field.clone(),)* }
            }

            /// Puts somebody into a valley.
            pub fn joining(common: Common, own: Own) -> Self {
                let mut game = Self::new(0);
                $(game.$own = own.$own;)*
                game.set_common(common);
                game
            }

            fn set_common(&mut self, common: Common) {
                $(self.$field = common.$field;)*
            }

            /// What has changed since the last look, which becomes this one.
            pub fn news(&self, last: &mut Common) -> News {
                News { $($field: (self.$field != last.$field).then(|| {
                    last.$field = self.$field.clone();
                    self.$field.clone()
                }),)* }
            }

            fn deed(&self, before: &Common) -> Option<Deed> {
                let deed = Deed { $($field: <$rule as Rule<$type>>::change(&before.$field, &self.$field),)* };
                (false $(|| deed.$field.is_some())*).then_some(deed)
            }

            fn try_to(&mut self, deed: &Deed) -> bool {
                true $(&& deed.$field.as_ref().is_none_or(|change| <$rule as Rule<$type>>::make(&mut self.$field, change)))*
            }
        }

        impl From<Common> for News {
            fn from(common: Common) -> Self {
                Self { $($field: Some(common.$field),)* }
            }
        }

        impl News {
            pub fn is_empty(&self) -> bool {
                true $(&& self.$field.is_none())*
            }
        }

        impl Common {
            fn hear(&mut self, news: News) {
                $(if let Some(new) = news.$field {
                    self.$field = new;
                })*
            }
        }
    };
}

divide! {
    own {
        cup: Option<Coffee>,
        pack: Vec<Packed>,
        pockets: Vec<Material>,
        skills: Growth,
        known: BTreeSet<String>,
        habits: BTreeMap<String, u8>,
        intro_seen: bool,
        bathed: bool,
        bather: Bather,
        boons: Vec<(Boon, f32)>,
        look: Look,
        last_id: u32,
        rng: Rng,
    }
    common {
        day: u32 = Host,
        hour: f32 = Host,
        coins: u32 = Sum,
        milk: u32 = Sum,
        seeds: BTreeMap<u8, u32> = Sums,
        pantry: Pantry = Blend,
        plots: Vec<Plot> = Row,
        wild: [u8; 4] = Row,
        beds: Vec<Bed> = Row,
        upgrades: BTreeSet<Upgrade> = Once,
        friendship: BTreeMap<String, u32> = Sums,
        open: bool = First,
        today: Today = Tally,
        materials: BTreeMap<Material, u32> = Sums,
        gear: BTreeMap<Part, Gear> = Firsts,
        loose: Vec<Loose> = Things,
        gathered: BTreeSet<usize> = Once,
        kiln: Kiln = Oven,
        cupboard: Vec<Vessel> = Heap,
        decor: Vec<Piece> = Heap,
        storage: Vec<Piece> = Heap,
        board: Vec<usize> = Heap,
        record: Record = Tally,
        granted: BTreeSet<Wish> = Once,
        visited: BTreeSet<String> = Host,
        gifts: BTreeSet<String> = Once,
        festival_seen: bool = First,
        pages: BTreeMap<Drink, u8> = Sums,
        made: BTreeMap<Drink, Best> = Finest,
        searched: BTreeSet<usize> = Once,
        stumps: BTreeMap<usize, u8> = Firsts,
        rubble: BTreeMap<usize, u8> = Firsts,
        belts: Vec<Belt> = Things,
        touched: BTreeSet<usize> = Once,
        fires: Vec<Fire> = Row,
        scraps: f32 = Sum,
        leaky: bool = First,
        emptied: Vec<Emptied> = Things,
        casks: Vec<Cask> = Things,
        keepsakes: BTreeSet<usize> = Once,
        omens: Omens = First,
        pulled: Vec<(i32, i32)> = Heap,
    }
    kept {
        helper_hours,
        companions,
    }
}

impl Default for Own {
    fn default() -> Self {
        Self { intro_seen: true, ..Game::new(0).own() }
    }
}

/// What somebody holds and carries.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Goods {
    cup: Option<Coffee>,
    pack: Vec<Packed>,
    pockets: Vec<Material>,
}

impl Goods {
    fn materials(&self) -> Vec<Material> {
        self.pack.iter().map(|p| p.what).chain(self.pockets.iter().copied()).collect()
    }
}

/// Somebody who comes to this valley from another computer, as they were when they left.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Companion {
    pub name: String,
    pub own: Own,
    pub at: Option<(f32, f32)>,
}

impl Companion {
    /// `number` is another one for everybody who ever came here.
    fn new(name: String, number: u32) -> Self {
        let fresh = Own::default();
        let own = Own { rng: Rng::new(0x5eed_f00d ^ (number as u64) << 32), last_id: number * NUMBERS, ..fresh };
        Self { name, own, at: None }
    }
}

impl Own {
    pub fn look(&self) -> &Look {
        &self.look
    }

    pub fn wear(&mut self, look: Look) {
        self.look = look;
    }

    pub fn carry(&mut self, goods: Goods) {
        (self.cup, self.pack, self.pockets) = (goods.cup, goods.pack, goods.pockets);
    }
}

impl News {
    /// Only what changes all the time by itself.
    pub fn is_quiet(&self) -> bool {
        let quiet = Self { day: None, hour: None, plots: None, beds: None, kiln: None, belts: None, loose: None, fires: None, ..self.clone() };
        quiet.is_empty()
    }
}

impl Game {
    /// Somebody at the door, with everything they had when they left. True if they are here for the first time.
    pub fn welcome(&mut self, key: &str, name: &str) -> (&mut Companion, bool) {
        let (number, new) = (self.companions.len() as u32 + 1, !self.companions.contains_key(key));
        let companion = self.companions.entry(key.into()).or_insert_with(|| Companion::new(name.into(), number));
        companion.name = name.into();
        (companion, new)
    }

    fn goods(&self) -> Goods {
        Goods { cup: self.cup, pack: self.pack.clone(), pockets: self.pockets.clone() }
    }

    /// Carries out what somebody else did, all of it or nothing.
    pub fn carry_out(&mut self, deed: &Deed) -> bool {
        let before = self.common();
        let done = self.try_to(deed);
        if !done {
            self.set_common(before);
        }
        done
    }

    /// Gives back what somebody took, and takes back what they got.
    fn undo(&mut self, before: &Goods, after: &Goods) {
        let (was, is) = (before.materials(), after.materials());
        for got in without(&is, &was) {
            self.take_carried(got);
        }
        for given in without(&was, &is) {
            match before.pack.iter().find(|p| p.what == given) {
                Some(packed) => self.pack.push(*packed),
                None => self.pockets.push(given),
            }
        }
        if before.cup.is_some() && after.cup.is_none() && self.cup.is_none() {
            self.cup = before.cup;
        }
    }
}

/// A deed on its way to the host.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Sent {
    pub number: u32,
    /// How many refusals its doer had heard of.
    pub refusals: u32,
    pub deed: Deed,
    pub goods: Goods,
}

struct Pending {
    sent: Sent,
    before: Goods,
}

/// What the host has decided about the deeds of one visitor.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Ruling {
    /// The last deed that was judged.
    pub judged: u32,
    pub refusals: u32,
    /// The deed that was refused last. Whatever its doer did before they heard of it may build on it, and is refused too.
    refused: u32,
}

impl Ruling {
    pub fn judge(&mut self, game: &mut Game, sent: &Sent) {
        if sent.number <= self.judged {
            return;
        }
        self.judged = sent.number;
        if sent.refusals == self.refusals && !game.carry_out(&sent.deed) {
            self.refusals += 1;
            self.refused = sent.number;
        }
    }
}

/// The side of somebody who plays in the valley of another: what the host has said, and what was done since.
pub struct Visit {
    truth: Common,
    last: Common,
    goods: Goods,
    pending: VecDeque<Pending>,
    count: u32,
    refusals: u32,
}

impl Visit {
    pub fn new(game: &Game) -> Self {
        Self { truth: game.common(), last: game.common(), goods: game.goods(), pending: VecDeque::new(), count: 0, refusals: 0 }
    }

    /// Notices what was done since the last call, for the host to judge.
    pub fn act(&mut self, game: &Game) -> Option<Sent> {
        let goods = game.goods();
        let before = std::mem::replace(&mut self.goods, goods.clone());
        let deed = game.deed(&self.last)?;
        self.last = game.common();
        self.count += 1;
        let sent = Sent { number: self.count, refusals: self.refusals, deed, goods };
        self.pending.push_back(Pending { sent: sent.clone(), before });
        Some(sent)
    }

    /// Takes over what the host says. What it has not judged yet is done again on top of it. True if something was refused.
    pub fn hear(&mut self, game: &mut Game, ruling: Ruling, news: News) -> bool {
        self.truth.hear(news);
        let refused = ruling.refusals > self.refusals;
        if refused {
            self.refusals = ruling.refusals;
            while let Some(pending) = self.pending.pop_back_if(|p| p.sent.number >= ruling.refused) {
                game.undo(&pending.before, &pending.sent.goods);
            }
        }
        while self.pending.pop_front_if(|p| p.sent.number <= ruling.judged).is_some() {}
        game.set_common(self.truth.clone());
        for pending in &self.pending {
            game.carry_out(&pending.sent.deed);
        }
        self.last = game.common();
        self.goods = game.goods();
        refused
    }

    pub fn refusals(&self) -> u32 {
        self.refusals
    }

    /// After the line was cut: everything the host may not have heard. It passes over what it knows.
    pub fn unheard(&self) -> impl Iterator<Item = &Sent> {
        self.pending.iter().map(|p| &p.sent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{beans::RoastLevel, game::Ware, map::Grid, matter::Land, river::River};

    const HERE: (f32, f32) = (100.0, 100.0);

    /// A visitor with a slow line in both directions.
    struct Friend {
        game: Game,
        visit: Visit,
        up: VecDeque<Sent>,
        ruling: Ruling,
    }

    impl Friend {
        fn arrive(host: &Game, seat: u8) -> Self {
            let game = Game::joining(host.common(), Companion::new("Mia".into(), seat as u32).own);
            Self { visit: Visit::new(&game), game, up: VecDeque::new(), ruling: Ruling::default() }
        }

        fn act(&mut self, what: impl FnOnce(&mut Game)) {
            what(&mut self.game);
            self.up.extend(self.visit.act(&self.game).map(sent));
        }

        fn reach(&mut self, host: &mut Game) {
            for deed in self.up.drain(..) {
                self.ruling.judge(host, &deed);
            }
        }

        fn hear(&mut self, news: &News) {
            self.visit.hear(&mut self.game, self.ruling, sent(news.clone()));
        }
    }

    /// Everything goes through the same format as on the line.
    fn sent<T: Serialize + DeserializeOwned>(what: T) -> T {
        postcard::from_bytes(&postcard::to_allocvec(&what).unwrap()).unwrap()
    }

    fn valley() -> Game {
        let mut game = Game::new(7);
        game.coins = 500;
        game.add_materials(Material::Wood, 10);
        game.build_fires(&[(300.0, 300.0)]);
        game
    }

    fn meet(host: &mut Game, friends: &mut [Friend], sent: &mut Common) {
        friends.iter_mut().for_each(|f| f.reach(host));
        let news = host.news(sent);
        friends.iter_mut().for_each(|f| f.hear(&news));
    }

    #[test]
    fn what_both_do_at_the_same_time_adds_up() {
        let mut host = valley();
        let mut sent = host.common();
        let mut friends = [Friend::arrive(&host, 1)];
        host.trade(Ware::Milk);
        host.water(2);
        friends[0].act(|g| _ = g.trade(Ware::Milk));
        friends[0].act(|g| _ = g.water(3));
        host.harvest(0, (4, 1.0), 0);
        friends[0].act(|g| g.harvest(1, (8, 0.5), 0));
        meet(&mut host, &mut friends, &mut sent);
        assert_eq!((host.coins, host.milk), (496, 6));
        assert!(host.plots[2].watered && host.plots[3].watered);
        let cherries = host.pantry.stacks(|f| f == Form::Cherry)[0];
        assert!(cherries.amount == 12 && (cherries.quality - 0.667).abs() < 0.02, "{cherries:?}");
        assert_eq!(friends[0].game.common(), host.common());
    }

    #[test]
    fn only_one_of_two_gets_what_both_reach_for() {
        let mut host = valley();
        host.drop_at(Material::Wood, HERE);
        let id = host.loose[0].id;
        let mut sent = host.common();
        let mut friends = [Friend::arrive(&host, 1), Friend::arrive(&host, 2)];
        for friend in &mut friends {
            friend.act(|g| {
                let what = g.lift(id).unwrap();
                g.pack.push(Packed { what, x: 0.0, y: 0.0, turn: 0.0 });
            });
            friend.act(|g| assert!(g.trade(Ware::Upgrade(Upgrade::SecondBed))));
        }
        meet(&mut host, &mut friends, &mut sent);
        assert_eq!(friends.each_ref().map(|f| f.game.carried(Material::Wood)), [1, 0]);
        assert_eq!((host.coins, host.beds.len()), (430, 2));
        assert_eq!(friends[1].game.common(), host.common());
    }

    #[test]
    fn a_deed_that_comes_too_late_leaves_no_trace() {
        let mut host = valley();
        host.coins = 70;
        let mut sent = host.common();
        let mut friends = [Friend::arrive(&host, 1)];
        friends[0].act(|g| assert!(g.trade(Ware::Upgrade(Upgrade::SecondBed))));
        assert!(host.trade(Ware::Upgrade(Upgrade::WideCan)));
        meet(&mut host, &mut friends, &mut sent);
        assert_eq!((host.coins, host.beds.len(), host.has(Upgrade::SecondBed)), (10, 1, false));
        assert_eq!(friends[0].game.common(), host.common());
    }

    #[test]
    fn a_cup_from_the_wheel_is_not_lost_when_both_fill_the_kiln() {
        use crate::pottery::{Body, Glaze, Shape};
        let mut host = valley();
        let mut sent = host.common();
        let mut friends = [Friend::arrive(&host, 1)];
        let cup = Vessel { shape: Shape::Bowl, body: Body::Earthenware, glaze: Glaze::Rose, quality: 0.8 };
        host.shape(cup);
        friends[0].act(|g| _ = g.shape(cup));
        meet(&mut host, &mut friends, &mut sent);
        assert_eq!((host.kiln.pots.len(), friends[0].game.kiln.pots.len()), (2, 2));
    }

    #[test]
    fn nothing_appears_or_disappears_however_slow_the_line_is() {
        let mut host = valley();
        host.pantry.add(Beans { variety: Variety::Ember, form: Form::Green, quality: 0.5, amount: 20 });
        let (grid, river) = (Grid::new(&[""], 8.0), River::new(&[(0.0, 9000.0), (9.0, 9000.0)], 4.0, 1.0, None));
        let mut sent = host.common();
        let mut friends = [Friend::arrive(&host, 1), Friend::arrive(&host, 2), Friend::arrive(&host, 3)];
        let mut rng = Rng::new(99);
        let wood = |g: &Game| g.materials(Material::Wood) as usize + g.loose.iter().filter(|l| l.what == Material::Wood).count();
        let before = wood(&host);
        let step = |g: &mut Game, dice: usize| match dice {
            0 | 1 => {
                if let Some(id) = g.nearest(HERE, 90.0, |_| true).map(|l| l.id)
                    && let Some(what) = g.lift(id)
                {
                    g.pack.push(Packed { what, x: 0.0, y: 0.0, turn: 0.0 });
                }
            }
            2 => {
                if let Some(packed) = g.pack.pop() {
                    g.drop_at(packed.what, HERE);
                }
            }
            3 => _ = g.unload(),
            4 => {
                if g.fetch(Material::Wood) {
                    g.pack.push(Packed { what: Material::Wood, x: 0.0, y: 0.0, turn: 0.0 });
                }
            }
            5 => _ = g.roast(Variety::Ember, RoastLevel::Dark, 0.5, 0.0),
            _ => {}
        };
        for round in 0..600 {
            step(&mut host, rng.index(12));
            for friend in &mut friends {
                let dice = rng.index(8);
                friend.act(|g| step(g, dice));
                if rng.index(3) == 0 {
                    friend.reach(&mut host);
                }
            }
            if round % 4 == 0 {
                host.stir(0.05, &Land { grid: &grid, river: &river });
                let news = host.news(&mut sent);
                friends.iter_mut().for_each(|f| f.hear(&news));
            }
        }
        for _ in 0..2 {
            meet(&mut host, &mut friends, &mut sent);
            friends.iter_mut().for_each(|f| f.act(|_| {}));
        }
        let packs: usize = friends.iter().map(|f| f.game.carried(Material::Wood) as usize).sum();
        assert_eq!(wood(&host) + packs, before);
        assert_eq!(host.pantry.stacks(|_| true).iter().filter(|b| b.variety == Variety::Ember).map(|b| b.amount).sum::<u32>(), 20);
        friends.iter().for_each(|f| assert_eq!(f.game.common(), host.common()));
    }

    #[test]
    fn a_friend_comes_back_with_everything_they_had() {
        let mut host = valley();
        let own = host.welcome("a key", "Mia").0.own.clone();
        let mut away = Game::joining(host.common(), own);
        away.find(Material::Berry, 2, HERE);
        away.learn("cherry");
        host.welcome("a key", "Mia").0.own = away.own();
        host = serde_json::from_str(&serde_json::to_string(&host).unwrap()).unwrap();
        let (companion, new) = host.welcome("a key", "Mia");
        assert!(!new);
        let own = companion.own.clone();
        let back = Game::joining(host.common(), own);
        assert!(back.carried(Material::Berry) == 2 && back.knows("cherry"));
        assert_eq!(back.own(), away.own());
    }
}
