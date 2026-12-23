//! What you own and where it is: in the store at home, in the pack, in your pockets, or still on the ground.

use crate::{
    forge::Forge,
    game::Game,
    gear::{FUEL_PER_FIRE, FUELS, Gear, Metal, Part, fire},
    material::Material,
    pack::{Loose, Packed, pockets, toss},
    skills::{Perk, Skill, Stat},
};

/// How far around the pack things are pulled closer when it stands on the ground.
const AROUND: f32 = 95.0;
/// More than this lies around nowhere. The oldest things sink into the grass.
const MOST_LOOSE: usize = 300;

impl Loose {
    fn is_near(&self, (x, y): (f32, f32)) -> bool {
        (self.x - x).hypot(self.y - y) < AROUND
    }
}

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
                if let Some(i) = self.pockets.iter().position(|&m| m == material) {
                    self.pockets.remove(i);
                } else if let Some(i) = self.pack.iter().rposition(|p| p.what == material) {
                    self.pack.remove(i);
                } else {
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

    pub fn drop_at(&mut self, what: Material, (x, y): (f32, f32)) {
        self.loose.push(Loose { what, x, y });
        let over = self.loose.len().saturating_sub(MOST_LOOSE);
        self.loose.drain(..over);
    }

    /// The closest thing that lies around here.
    pub fn nearest(&self, (x, y): (f32, f32), reach: f32) -> Option<usize> {
        let gap = |l: &Loose| (l.x - x).hypot(l.y - y);
        (0..self.loose.len()).filter(|&i| gap(&self.loose[i]) < reach).min_by(|&a, &b| gap(&self.loose[a]).total_cmp(&gap(&self.loose[b])))
    }

    /// Everything within reach of a pack that is set down here.
    pub fn around(&self, at: (f32, f32)) -> Vec<Material> {
        self.loose.iter().filter(|l| l.is_near(at)).map(|l| l.what).collect()
    }

    /// Takes the pack up again. What was left out stays here.
    pub fn take_up(&mut self, inside: Vec<Packed>, outside: Vec<Material>, at: (f32, f32)) {
        self.loose.retain(|l| !l.is_near(at));
        self.pack = inside;
        outside.into_iter().for_each(|what| self.find(what, 1, at));
    }

    /// Picks one thing up from the ground without setting the pack down.
    pub fn pick_up(&mut self, i: usize) -> bool {
        let what = self.loose[i].what;
        if what.is_small() && self.pockets.len() < self.pocket_room() {
            self.pockets.push(what);
        } else if let Some(pack) = toss(self.gear(Part::Frame), &self.pack, what) {
            self.pack = pack;
        } else {
            return false;
        }
        self.loose.remove(i);
        true
    }

    /// Empties pack and pockets into the store at home. Returns what came out.
    pub fn unload(&mut self) -> Vec<Material> {
        let out: Vec<Material> = std::mem::take(&mut self.pack).into_iter().map(|p| p.what).chain(std::mem::take(&mut self.pockets)).collect();
        out.iter().for_each(|&m| self.add_materials(m, 1));
        out
    }

    pub fn is_laden(&self) -> bool {
        !self.pack.is_empty() || !self.pockets.is_empty()
    }

    /// Lets the fire go out before the metal was touched.
    pub fn give_up(&mut self, forge: &Forge) {
        for (material, amount) in forge.part.cost(forge.metal) {
            self.add_materials(material, amount);
        }
    }

    pub fn gear(&self, part: Part) -> Option<Gear> {
        self.gear.get(&part).copied()
    }

    /// The wood that suits this metal best, out of what is there.
    pub fn fuel(&self, part: Part, metal: Metal) -> Option<Material> {
        let (weaker, hotter) = FUELS.split_at(metal as usize + 1);
        weaker.iter().rev().chain(hotter).copied().find(|&fuel| self.pays(&Self::forge_cost(part, metal, fuel)))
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

    /// Fits a forged part, unless the old one is better. Returns how good it became and whether it is in use.
    pub fn fit(&mut self, part: Part, gear: Gear) -> (Gear, bool) {
        let gear = Gear { quality: self.practise(Skill::Carpentry, 12.0, 30.0, gear.quality), ..gear };
        let better = self.gear(part).is_none_or(|old| old.worth() < gear.worth());
        if better {
            self.gear.insert(part, gear);
        }
        (gear, better)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: (f32, f32) = (100.0, 100.0);

    #[test]
    fn heavy_things_wait_on_the_ground_until_they_are_packed_and_unloaded() {
        let mut game = Game::new(1);
        game.find(Material::Wood, 3, HERE);
        game.find(Material::Berry, 2, HERE);
        assert_eq!((game.materials(Material::Wood), game.materials(Material::Berry), game.loose.len()), (0, 2, 3));
        assert_eq!((game.around(HERE).len(), game.around((900.0, 100.0)).len()), (3, 0));
        game.take_up(Vec::new(), vec![Material::Wood; 3], HERE);
        while !game.loose.is_empty() {
            assert!(game.pick_up(0));
        }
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
        assert!(!game.fit(Part::Axe, Gear { metal: Metal::Copper, quality: 0.3 }).1);
        assert!(!game.fit(Part::Axe, Gear { metal: Metal::Iron, quality: 0.0 }).1);
        assert!(game.fit(Part::Axe, Gear { metal: Metal::Iron, quality: 0.5 }).1);
    }
}
