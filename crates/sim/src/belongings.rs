//! What you own and where it is: in the store at home, in the pack, in your pockets, or still on the ground.

use crate::{
    forge::Forge,
    game::Game,
    gear::{FUEL_PER_FIRE, FUELS, Gear, Metal, Part, fire},
    material::Material,
    matter::Loose,
    pack::pockets,
    skills::{Perk, Skill, Stat},
};

/// More than this lies around nowhere. The neighbours carry the oldest things to your chest.
const MOST_LOOSE: usize = 300;
/// What a fire at the forge leaves behind.
const FROM_THE_HEARTH: [(Material, u32); 2] = [(Material::Charcoal, 1), (Material::Ash, 1)];
/// Cherry skins, chaff and grounds of so many cups make one compost.
const SCRAPS: f32 = 1.0;
/// How far somebody can feel around under water.
const DIVER: f32 = 46.0;

impl Game {
    pub fn stored(&self, material: Material) -> u32 {
        self.materials.get(&material).copied().unwrap_or(0)
    }

    pub fn carried(&self, material: Material) -> u32 {
        self.pockets.iter().chain(self.pack.iter().map(|p| &p.what)).filter(|&&m| m == material).count() as u32
    }

    /// At home and on your back.
    pub fn materials(&self, material: Material) -> u32 {
        self.stored(material) + self.carried(material)
    }

    /// Puts something straight into the store at home.
    pub fn add_materials(&mut self, material: Material, amount: u32) {
        *self.materials.entry(material).or_default() += amount;
    }

    pub(crate) fn take_materials(&mut self, cost: &[(Material, u32)]) -> bool {
        if cost.iter().any(|&(m, n)| self.materials(m) < n) {
            return false;
        }
        for &(material, amount) in cost {
            for _ in 0..amount {
                if !self.take_carried(material) {
                    *self.materials.get_mut(&material).expect("there is enough") -= 1;
                }
            }
        }
        true
    }

    /// Like `take_materials`, but a thrifty hand keeps some of it.
    pub(crate) fn use_materials(&mut self, cost: &[(Material, u32)]) -> bool {
        let ready = self.take_materials(cost);
        if ready {
            let thrift = self.stat(Stat::Thrift);
            for &(material, amount) in cost {
                let kept = (0..amount).filter(|_| self.chance(thrift)).count() as u32;
                self.add_materials(material, kept);
            }
        }
        ready
    }

    pub fn pocket_room(&self) -> usize {
        pockets(self.gear(Part::Frame)) + if self.knows_how(Perk::DeepPockets) { 4 } else { 0 }
    }

    /// Small things go into the pockets. Everything else falls to the ground here.
    pub fn find(&mut self, material: Material, amount: u32, (x, y): (f32, f32)) {
        for _ in 0..amount {
            if material.is_small() && self.pockets.len() < self.pocket_room() {
                self.pockets.push(material);
            } else {
                let (dx, dy) = (self.rng.range(-20.0, 20.0), self.rng.range(3.0, 16.0));
                self.drop_at(material, (x + dx, y + dy));
            }
        }
    }

    pub(crate) fn next_id(&mut self) -> u32 {
        self.last_id += 1;
        self.last_id
    }

    /// Lets something fall to the ground. Returns its number.
    pub fn drop_at(&mut self, what: Material, at: (f32, f32)) -> u32 {
        let id = self.next_id();
        self.loose.push(Loose::new(id, what, at));
        while self.loose.len() > MOST_LOOSE {
            let tidied = self.loose.remove(0).what;
            self.add_materials(tidied, 1);
        }
        id
    }

    /// The closest thing around here that is wanted.
    pub fn nearest(&self, (x, y): (f32, f32), reach: f32, wanted: impl Fn(&Loose) -> bool) -> Option<&Loose> {
        let gap = |l: &Loose| (l.x - x).hypot(l.y - y);
        self.loose.iter().filter(|l| !l.sunk && gap(l) < reach && wanted(l)).min_by(|a, b| gap(a).total_cmp(&gap(b)))
    }

    /// Takes something off the ground, for the pockets or the pack. Nothing if it is too hot.
    pub fn lift(&mut self, id: u32) -> Option<Material> {
        let i = self.loose.iter().position(|l| l.id == id && !l.is_hot())?;
        if id == self.omens.star {
            self.skills.first("caught a falling star", 30.0);
        }
        Some(self.loose.remove(i).what)
    }

    /// Something lost on the river bed close to here.
    pub(crate) fn sunk_near(&mut self, (x, y): (f32, f32)) -> Option<Material> {
        let i = self.loose.iter().position(|l| l.sunk && (l.x - x).hypot(l.y - y) < DIVER)?;
        Some(self.loose.remove(i).what)
    }

    pub fn has_pocket(&self, what: Material) -> bool {
        what.is_small() && self.pockets.len() < self.pocket_room()
    }

    /// Takes one of these out of the pockets or the pack.
    pub(crate) fn take_carried(&mut self, what: Material) -> bool {
        if let Some(i) = self.pockets.iter().position(|&m| m == what) {
            self.pockets.remove(i);
        } else if let Some(i) = self.pack.iter().rposition(|p| p.what == what) {
            self.pack.remove(i);
        } else {
            return false;
        }
        true
    }

    /// Skins, chaff and grounds pile up until they are worth something.
    pub(crate) fn compost(&mut self, amount: f32) {
        self.scraps += amount;
        while self.scraps >= SCRAPS {
            self.scraps -= SCRAPS;
            self.add_materials(Material::Compost, 1);
        }
    }

    /// Empties pack and pockets into the store at home. Returns what came out.
    pub fn unload(&mut self) -> Vec<Material> {
        let out: Vec<Material> = std::mem::take(&mut self.pack).into_iter().map(|p| p.what).chain(std::mem::take(&mut self.pockets)).collect();
        out.iter().for_each(|&m| self.add_materials(m, 1));
        out
    }

    /// Takes one of these out of the store at home.
    pub fn fetch(&mut self, what: Material) -> bool {
        let Some(stored) = self.materials.get_mut(&what).filter(|n| **n > 0) else { return false };
        *stored -= 1;
        true
    }

    pub fn is_laden(&self) -> bool {
        !self.pack.is_empty() || !self.pockets.is_empty()
    }

    /// Lets the fire go out before the metal was touched.
    pub fn give_up(&mut self, forge: &Forge) {
        self.melt_down(forge.part, forge.metal);
        self.sweep_hearth();
    }

    /// Takes a part apart. Metal and wood go back into the store.
    pub(crate) fn melt_down(&mut self, part: Part, metal: Metal) {
        part.cost(metal).into_iter().for_each(|(material, amount)| self.add_materials(material, amount));
    }

    fn sweep_hearth(&mut self) {
        FROM_THE_HEARTH.into_iter().for_each(|(material, amount)| self.add_materials(material, amount));
    }

    pub fn gear(&self, part: Part) -> Option<Gear> {
        self.gear.get(&part).copied()
    }

    /// The coolest fuel that makes this metal glow, or else the hottest there is.
    pub fn fuel(&self, part: Part, metal: Metal) -> Option<Material> {
        let cool = FUELS.iter().filter(|&&f| fire(f) < metal.glow().0 + 0.1).count();
        let (weaker, hotter) = FUELS.split_at(cool);
        hotter.iter().chain(weaker.iter().rev()).copied().find(|&fuel| self.pays(&Self::forge_cost(part, metal, fuel)))
    }

    fn forge_cost(part: Part, metal: Metal, fuel: Material) -> Vec<(Material, u32)> {
        let mut cost = part.cost(metal);
        match cost.iter_mut().find(|c| c.0 == fuel) {
            Some(same) => same.1 += FUEL_PER_FIRE,
            None => cost.push((fuel, FUEL_PER_FIRE)),
        }
        cost
    }

    fn pays(&self, cost: &[(Material, u32)]) -> bool {
        cost.iter().all(|&(m, n)| self.materials(m) >= n)
    }

    /// Lights the fire and lays the metal in.
    pub fn light_forge(&mut self, part: Part, metal: Metal) -> Option<Forge> {
        let fuel = self.fuel(part, metal)?;
        self.take_materials(&Self::forge_cost(part, metal, fuel)).then(|| Forge::new(part, metal, fire(fuel)))
    }

    /// Fits a forged part, unless the old one is better. The other one is melted down again.
    /// Returns how good it became and whether it is in use.
    pub fn fit(&mut self, part: Part, gear: Gear) -> (Gear, bool) {
        let gear = Gear { quality: self.practise(Skill::Carpentry, 12.0, 30.0, gear.quality), ..gear };
        let better = self.gear(part).is_none_or(|old| old.worth() < gear.worth());
        let spare = if better { self.gear.insert(part, gear) } else { Some(gear) };
        if let Some(spare) = spare {
            self.melt_down(part, spare.metal);
        }
        self.sweep_hearth();
        (gear, better)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::Bag;

    const HERE: (f32, f32) = (100.0, 100.0);

    #[test]
    fn heavy_things_wait_on_the_ground_until_they_are_packed_and_unloaded() {
        let mut game = Game::new(1);
        game.find(Material::Wood, 3, HERE);
        game.find(Material::Berry, 2, HERE);
        assert_eq!((game.materials(Material::Wood), game.materials(Material::Berry), game.loose.len()), (0, 2, 3));
        let mut bag = Bag::new(None, &game.pack);
        while let Some(id) = game.nearest(HERE, 60.0, |_| true).map(|l| l.id) {
            bag.drop_in(game.lift(id).unwrap());
            (0..60).for_each(|_| assert!(bag.advance(1.0 / 60.0).is_empty()));
        }
        game.pack = bag.contents();
        assert_eq!((game.carried(Material::Wood), game.stored(Material::Wood)), (3, 0));
        assert_eq!(game.unload().len(), 5);
        assert_eq!((game.carried(Material::Wood), game.stored(Material::Wood)), (0, 3));
    }

    #[test]
    fn a_fire_takes_the_best_wood_there_is_and_a_worse_part_is_not_fitted() {
        let mut game = Game::new(1);
        assert!(game.light_forge(Part::Axe, Metal::Copper).is_none());
        [(Material::Copper, 9), (Material::Wood, 9), (Material::Iron, 3), (Material::Ironbark, 2)].into_iter().for_each(|(m, n)| game.add_materials(m, n));
        assert_eq!(game.fuel(Part::Axe, Metal::Copper), Some(Material::Wood));
        // One ironbark goes into the handle, and what is left is not enough for a fire.
        assert_eq!(game.fuel(Part::Axe, Metal::Iron), Some(Material::Wood));
        game.add_materials(Material::Ironbark, 1);
        assert_eq!(game.fuel(Part::Axe, Metal::Iron), Some(Material::Ironbark));
        assert!(game.light_forge(Part::Axe, Metal::Copper).is_some());
        assert_eq!((game.materials(Material::Copper), game.materials(Material::Wood)), (6, 6));
        assert!(game.fit(Part::Axe, Gear { metal: Metal::Copper, quality: 0.6 }).1);
        assert_eq!((game.materials(Material::Copper), game.materials(Material::Charcoal)), (6, 1));
        assert!(!game.fit(Part::Axe, Gear { metal: Metal::Copper, quality: 0.3 }).1);
        assert_eq!(game.materials(Material::Copper), 9);
        assert!(!game.fit(Part::Axe, Gear { metal: Metal::Iron, quality: 0.0 }).1);
        assert!(game.fit(Part::Axe, Gear { metal: Metal::Iron, quality: 0.5 }).1);
    }
}
