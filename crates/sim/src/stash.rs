//! What is in all the crates, sacks and barrels of the valley.
//!
//! Whoever has too much of something puts it into a crate, and whoever needs it takes it. Sacks hold seeds the same way.
//! Some crates are older than that, and have something of Alma's at the bottom. Beans get better in a barrel.

use coffee_text::{self as text};
use serde::{Deserialize, Serialize};

use crate::{
    beans::{Beans, Form, Variety},
    game::Game,
    material::Material,
    pastimes::Thing,
};

/// Days until somebody has put something new into a crate, and with something left in it.
const REFILL: u32 = 5;
const REFILL_FOR_FRIENDS: u32 = 3;
/// Green beans that fit into a barrel, how many nights they need, and how much of what they lack they gain.
const CASK: u32 = 8;
const NIGHTS: u32 = 3;
const AGEING: f32 = 0.4;

/// Something that Alma left at the bottom of a crate.
#[derive(Clone, Copy, Debug)]
pub struct Keepsake(&'static str);

pub const KEEPSAKES: [Keepsake; 12] = [Keepsake("ticket"), Keepsake("photograph"), Keepsake("menu"), Keepsake("button"), Keepsake("lantern"), Keepsake("drawing"), Keepsake("bill"), Keepsake("flower"), Keepsake("key"), Keepsake("letter"), Keepsake("spoon"), Keepsake("postcard")];

impl Keepsake {
    pub fn name(self) -> &'static str {
        text::name("keepsake", self.0)
    }

    pub fn about(self) -> &'static str {
        text::said("keepsake", self.0, "about")
    }
}

/// A crate or a sack that somebody has emptied, by its place on the map.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Emptied {
    pub(crate) at: (i32, i32),
    day: u32,
    /// Something was left in it for the next one.
    left: bool,
}

/// Beans that rest in a barrel.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Cask {
    pub(crate) at: (i32, i32),
    day: u32,
    beans: Beans,
}

/// What came out of a crate.
#[derive(Default, Debug)]
pub struct Loot {
    pub materials: Vec<(Material, u32)>,
    pub seed: Option<Variety>,
    pub milk: u32,
    pub coins: u32,
    pub keepsake: Option<Keepsake>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Barrel {
    Empty,
    /// So many nights are left.
    Resting(u32),
    Ready,
}

fn key((x, y): (f32, f32)) -> (i32, i32) {
    (x as i32, y as i32)
}

/// What the people of a place have too much of.
fn plenty(area: &str) -> &'static [(Material, u32)] {
    use Material::*;
    match area {
        "Home Hollow" => &[(Wood, 2), (Berry, 2), (Compost, 1)],
        "Roasting Yard" => &[(Charcoal, 3), (Brick, 1), (Ash, 2)],
        "Coffee Fields" => &[(Compost, 3), (Ash, 2), (Berry, 2)],
        "River Mill" => &[(Compost, 2), (Clay, 3), (Copper, 1)],
        "Potter's Bank" => &[(Clay, 4), (Kaolin, 2), (Brick, 2), (Glowcap, 2)],
        "Market Village" => &[(Berry, 3), (Flower, 3), (Glowcap, 2), (Copper, 1)],
        "Whispering Timber" => &[(Wood, 4), (Ironbark, 1), (Charcoal, 2)],
        "Copper Hollow" => &[(Copper, 3), (Stone, 3), (Iron, 1), (Crystal, 1)],
        "Blossom Orchard" => &[(Berry, 4), (Flower, 3)],
        _ => &[(Wood, 2), (Stone, 2), (Flower, 2)],
    }
}

impl Game {
    /// Whether there is something in this crate or sack.
    pub fn is_full(&self, at: (f32, f32)) -> bool {
        self.emptied.iter().find(|e| e.at == key(at)).is_none_or(|e| self.day >= e.day + if e.left { REFILL_FOR_FRIENDS } else { REFILL })
    }

    /// Whether something was left in an empty one already.
    pub fn is_thanked(&self, at: (f32, f32)) -> bool {
        self.emptied.iter().any(|e| e.at == key(at) && e.left) && !self.is_full(at)
    }

    /// Takes out what is in a crate or a sack.
    pub fn open_stash(&mut self, thing: Thing, at: (f32, f32), area: &str) -> Option<Loot> {
        if !self.is_full(at) {
            return None;
        }
        self.skills.first(&thing.memory(), 4.0);
        let last = self.emptied.iter().position(|e| e.at == key(at)).map(|i| self.emptied.remove(i));
        self.emptied.push(Emptied { at: key(at), day: self.day, left: false });
        let twice = if last.is_some_and(|e| e.left) { 2 } else { 1 };
        let mut loot = Loot::default();
        if thing == Thing::Sack {
            let roll = self.rng.unit();
            let seed = if roll < 0.6 { Variety::Valley } else if roll < 0.85 { Variety::Cloud } else { Variety::Ember };
            *self.seeds.entry(seed as u8).or_default() += twice;
            loot.seed = Some(seed);
            return Some(loot);
        }
        let (what, amount) = self.rng.choose(plenty(area));
        loot.materials.push((what, amount * twice));
        match self.rng.unit() {
            r if r < 0.3 => loot.milk = 1 + self.rng.index(2) as u32,
            r if r < 0.55 => loot.coins = 4 + self.rng.index(9) as u32,
            _ => {}
        }
        self.milk += loot.milk;
        self.coins += loot.coins;
        // Only a crate that nobody has opened for years still has something of hers.
        let missing: Vec<usize> = (0..KEEPSAKES.len()).filter(|i| !self.keepsakes.contains(i)).collect();
        if last.is_none() && !missing.is_empty() {
            let i = self.rng.choose(&missing);
            self.keepsakes.insert(i);
            self.skills.live(12.0);
            loot.keepsake = Some(KEEPSAKES[i]);
        }
        Some(loot)
    }

    /// Something for whoever opens it next: the most common thing you have with you.
    pub fn spare(&self) -> Option<Material> {
        Material::ALL.into_iter().filter(|&m| self.carried(m) > 0).max_by_key(|&m| self.carried(m))
    }

    pub fn leave_in_stash(&mut self, at: (f32, f32)) -> Option<Material> {
        let what = self.spare().filter(|_| !self.is_full(at) && !self.is_thanked(at))?;
        self.take_carried(what);
        self.emptied.iter_mut().filter(|e| e.at == key(at)).for_each(|e| e.left = true);
        self.skills.first("left something in a crate", 10.0);
        Some(what)
    }

    pub fn keepsakes(&self) -> usize {
        self.keepsakes.len()
    }

    pub fn has_keepsake(&self, i: usize) -> bool {
        self.keepsakes.contains(&i)
    }

    pub fn barrel(&self, at: (f32, f32)) -> Barrel {
        match self.casks.iter().find(|c| c.at == key(at)) {
            None => Barrel::Empty,
            Some(cask) if self.day >= cask.day + NIGHTS => Barrel::Ready,
            Some(cask) => Barrel::Resting(cask.day + NIGHTS - self.day),
        }
    }

    /// Green beans that would gain something from a barrel.
    pub fn beans_for_barrel(&self) -> Option<Beans> {
        self.pantry.stacks(|f| f == Form::Green).first().copied()
    }

    pub fn fill_barrel(&mut self, at: (f32, f32)) -> Option<Beans> {
        let variety = self.beans_for_barrel().filter(|_| self.barrel(at) == Barrel::Empty)?.variety;
        let beans = self.pantry.take(variety, Form::Green, CASK)?;
        self.casks.push(Cask { at: key(at), day: self.day, beans });
        self.skills.first("filled a barrel", 10.0);
        Some(beans)
    }

    pub fn empty_barrel(&mut self, at: (f32, f32)) -> Option<Beans> {
        let i = self.casks.iter().position(|c| c.at == key(at)).filter(|_| self.barrel(at) == Barrel::Ready)?;
        let beans = self.casks.remove(i).beans;
        let better = Beans { quality: beans.quality + (1.0 - beans.quality) * AGEING, ..beans };
        self.pantry.add(better);
        self.skills.first("aged beans in a barrel", 25.0);
        Some(better)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: (f32, f32) = (10.0, 20.0);

    #[test]
    fn a_crate_is_filled_again_sooner_if_something_was_left() {
        let mut game = Game::new(8);
        let days = |game: &mut Game| {
            let day = game.day;
            while !game.is_full(HERE) {
                game.day += 1;
            }
            game.day - day
        };
        assert!(game.open_stash(Thing::Crate, HERE, "Copper Hollow").unwrap().keepsake.is_some());
        assert!(game.open_stash(Thing::Crate, HERE, "Copper Hollow").is_none());
        assert_eq!(days(&mut game), REFILL);
        assert!(game.open_stash(Thing::Crate, HERE, "Copper Hollow").unwrap().keepsake.is_none());
        game.pockets.push(Material::Berry);
        assert_eq!(game.leave_in_stash(HERE), Some(Material::Berry));
        assert!(game.pockets.is_empty() && game.is_thanked(HERE));
        assert_eq!(days(&mut game), REFILL_FOR_FRIENDS);
    }

    #[test]
    fn opening_every_crate_finds_every_keepsake() {
        let mut game = Game::new(8);
        (0..KEEPSAKES.len()).for_each(|i| _ = game.open_stash(Thing::Crate, (i as f32, 0.0), ""));
        assert_eq!(game.keepsakes(), KEEPSAKES.len());
    }

    #[test]
    fn beans_come_out_of_a_barrel_better_and_none_get_lost() {
        let mut game = Game::new(8);
        game.pantry.add(Beans { variety: Variety::Cloud, form: Form::Green, quality: 0.5, amount: 11 });
        game.fill_barrel(HERE);
        assert_eq!(game.pantry.count(|f| f == Form::Green), 11 - CASK);
        assert_eq!(game.barrel(HERE), Barrel::Resting(NIGHTS));
        assert!(game.empty_barrel(HERE).is_none());
        (0..NIGHTS).for_each(|_| game.sleep());
        assert!(game.empty_barrel(HERE).unwrap().quality > 0.65);
        assert_eq!(game.pantry.count(|f| f == Form::Green), 11);
    }
}
