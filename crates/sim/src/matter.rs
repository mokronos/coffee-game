//! What happens to things that lie around: they get wet, drift away, catch fire, burn down or turn to stone.
//! Nothing ever disappears. Wood becomes charcoal or ash, clay becomes brick, and what sinks waits on the river bed.

use serde::{Deserialize, Serialize};

use crate::{game::Game, map::Grid, material::Material, river::River};

const AIR: f32 = 18.0;
/// Where wood catches fire, where clay turns to brick, and how hot flames are, in °C.
const CATCHES: f32 = 260.0;
const BAKES: f32 = 380.0;
const FLAME: f32 = 640.0;
/// Too hot to touch.
const HOT: f32 = 70.0;
/// Seconds that clay has to stay hot.
const BAKING: f32 = 14.0;
/// How far a campfire and a burning log reach.
const FIRE_REACH: f32 = 32.0;
const LOG_REACH: f32 = 17.0;
/// Whatever lands this close to the middle of a campfire feeds it.
const IN_THE_FIRE: f32 = 11.0;
/// Charred this far, a log that goes out is charcoal.
const CHARRED: f32 = 0.2;
/// Game hours that a piece of wood keeps a campfire going.
const HOURS_PER_LOG: f32 = 2.5;
/// Wood that the neighbours lay on every fire in the morning, in hours.
const MORNING: f32 = 14.0;

/// Something that lies around in the valley.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Loose {
    #[serde(default)]
    pub id: u32,
    pub what: Material,
    pub x: f32,
    pub y: f32,
    #[serde(default = "air")]
    pub heat: f32,
    /// From 0 to 1.
    #[serde(default)]
    pub wet: f32,
    /// How far it is burned or baked, from 0 to 1.
    #[serde(default)]
    pub done: f32,
    #[serde(default)]
    pub burning: bool,
    /// On the bed of the river.
    #[serde(default)]
    pub sunk: bool,
}

fn air() -> f32 {
    AIR
}

impl Loose {
    pub fn new(id: u32, what: Material, (x, y): (f32, f32)) -> Self {
        Self { id, what, x, y, heat: AIR, wet: 0.0, done: 0.0, burning: false, sunk: false }
    }

    pub fn is_hot(&self) -> bool {
        self.burning || self.heat > HOT
    }

    /// Smokes before it burns.
    pub fn is_smoking(&self) -> bool {
        self.heat > 0.45 * CATCHES && self.what.burns().is_some()
    }

    fn gap(&self, (x, y): (f32, f32)) -> f32 {
        // The ground is seen at an angle.
        (self.x - x).hypot((self.y - y) * 1.4)
    }

    fn go_out(&mut self) {
        self.burning = false;
        self.heat = self.heat.min(160.0);
        if self.what.is_wood() && self.done >= CHARRED {
            self.what = Material::Charcoal;
            self.done = 0.0;
        }
    }
}

/// A campfire.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Fire {
    pub x: f32,
    pub y: f32,
    /// Hours for which its wood lasts.
    pub wood: f32,
    pub lit: bool,
    /// What can be raked out of it once it is cold.
    pub ash: f32,
    pub coal: f32,
}

impl Fire {
    fn leave(&mut self) {
        self.lit = false;
        self.coal += self.wood / HOURS_PER_LOG * 0.6;
        self.wood = 0.0;
    }
}

/// The valley as far as it matters to things.
pub struct Land<'a> {
    pub grid: &'a Grid,
    pub river: &'a River,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Change {
    CaughtFire,
    BurnedDown,
    Baked,
    WentOut,
    Sank,
    FedTheFire,
}

impl Game {
    /// Makes sure that there is a fire at each of these places.
    pub fn build_fires(&mut self, places: &[(f32, f32)]) {
        let old = std::mem::take(&mut self.fires);
        self.fires = places.iter().map(|&(x, y)| old.iter().copied().find(|f| (f.x, f.y) == (x, y)).unwrap_or(Fire { x, y, wood: MORNING, lit: true, ash: 0.0, coal: 0.0 })).collect();
    }

    pub(crate) fn tend_fires(&mut self) {
        for fire in &mut self.fires {
            fire.wood = fire.wood.max(MORNING);
            fire.lit = true;
        }
    }

    pub fn fire_at(&self, (x, y): (f32, f32)) -> Option<usize> {
        self.fires.iter().position(|f| (f.x - x).hypot(f.y - y) < 4.0)
    }

    /// The wood somebody would rather burn than keep.
    pub fn firewood(&self) -> Option<Material> {
        [Material::Wood, Material::Charcoal, Material::Ironbark, Material::Moonwood].into_iter().find(|&m| self.carried(m) > 0)
    }

    /// Lays a piece of wood on a campfire and lights it, if it was out.
    pub fn feed_fire(&mut self, fire: usize) -> bool {
        let Some(wood) = self.firewood() else { return false };
        self.take_carried(wood);
        self.fires[fire].wood += HOURS_PER_LOG;
        self.fires[fire].lit = true;
        true
    }

    /// Takes everything useful out of a cold fire.
    pub fn rake_out(&mut self, fire: usize) -> Vec<(Material, u32)> {
        let fire = &mut self.fires[fire];
        let out = [(Material::Charcoal, fire.coal as u32), (Material::Ash, fire.ash as u32)];
        fire.coal %= 1.0;
        fire.ash %= 1.0;
        let (x, y) = (fire.x, fire.y + 12.0);
        out.into_iter().filter(|o| o.1 > 0).inspect(|&(what, n)| self.find(what, n, (x, y))).collect()
    }

    pub fn has_leftovers(&self, fire: usize) -> bool {
        self.fires[fire].coal.max(self.fires[fire].ash) >= 1.0
    }

    /// Campfires burn down and go out in heavy rain.
    pub(crate) fn burn_fires(&mut self, hours: f32) {
        let rain = self.rain();
        for fire in self.fires.iter_mut().filter(|f| f.lit) {
            let burned = (hours * (1.0 + rain)).min(fire.wood);
            fire.wood -= burned;
            fire.ash += burned / HOURS_PER_LOG;
            if rain > 0.6 || fire.wood <= 0.0 {
                fire.leave();
            }
        }
    }

    /// Lets time pass for everything that lies around.
    pub fn stir(&mut self, dt: f32, land: &Land) -> Vec<(Loose, Change)> {
        let mut news = Vec::new();
        let rain = self.rain();
        for i in 0..self.loose.len() {
            if self.loose[i].id == 0 {
                self.loose[i].id = self.next_id();
            }
        }
        let flames: Vec<(u32, (f32, f32))> = self.loose.iter().filter(|l| l.burning).map(|l| (l.id, (l.x, l.y))).collect();
        let fires = &mut self.fires;
        self.loose.retain_mut(|thing| {
            let was = *thing;
            let at = (thing.x, thing.y);
            if land.grid.is_water(at, 1.0) {
                thing.wet = 1.0;
                thing.heat = AIR;
                if thing.burning {
                    thing.go_out();
                    news.push((was, Change::WentOut));
                }
                if thing.what.floats() {
                    thing.drift(dt, land);
                } else if !thing.sunk {
                    thing.sunk = true;
                    news.push((was, Change::Sank));
                }
                return true;
            }
            thing.sunk = false;
            thing.wet = (thing.wet + (rain * 0.12 - thing.heat / 1500.0 - 0.012) * dt).clamp(0.0, 1.0);
            let mut around = AIR;
            for fire in fires.iter_mut().filter(|f| f.lit) {
                let gap = thing.gap((fire.x, fire.y));
                if gap < IN_THE_FIRE && thing.what.burns().is_some() {
                    fire.wood += HOURS_PER_LOG * if thing.what.is_wood() || thing.what == Material::Charcoal { 1.0 } else { 0.1 };
                    news.push((was, Change::FedTheFire));
                    return false;
                }
                around = f32::max(around, FLAME * (1.0 - (gap / FIRE_REACH).powi(2)));
            }
            for &(id, flame) in &flames {
                if id != thing.id {
                    around = f32::max(around, 0.8 * FLAME * (1.0 - (thing.gap(flame) / LOG_REACH).powi(2)));
                }
            }
            if thing.burning {
                around = FLAME;
            }
            // Water has to boil away first.
            let around = if thing.wet > 0.1 { around.min(95.0) } else { around };
            thing.heat += (around - thing.heat) * (dt / 9.0).min(1.0);
            if around > 90.0 {
                thing.wet = (thing.wet - 0.05 * dt).max(0.0);
            }
            if let Some(seconds) = thing.what.burns() {
                if !thing.burning && thing.heat > CATCHES && thing.wet < 0.1 {
                    thing.burning = true;
                    news.push((was, Change::CaughtFire));
                } else if thing.burning {
                    thing.done += dt / seconds;
                    if rain > 0.3 && thing.wet > 0.3 {
                        thing.go_out();
                        news.push((was, Change::WentOut));
                    } else if thing.done >= 1.0 {
                        *thing = Loose { heat: 120.0, ..Loose::new(thing.id, Material::Ash, at) };
                        news.push((was, Change::BurnedDown));
                    }
                }
            } else if matches!(thing.what, Material::Clay | Material::Kaolin) && thing.heat > BAKES {
                thing.done += dt / BAKING;
                if thing.done >= 1.0 {
                    (thing.what, thing.done) = (Material::Brick, 0.0);
                    news.push((was, Change::Baked));
                }
            }
            true
        });
        news
    }

    /// Stamps on something that burns.
    pub fn stamp_out(&mut self, id: u32) -> Option<Material> {
        let thing = self.loose.iter_mut().find(|l| l.id == id && l.burning)?;
        thing.go_out();
        Some(thing.what)
    }
}

impl Loose {
    fn drift(&mut self, dt: f32, land: &Land) {
        let (vx, vy) = land.river.flow((self.x, self.y));
        // Sooner or later everything is washed ashore.
        let side = if self.id.is_multiple_of(2) { 0.07 } else { -0.07 };
        let to = (self.x + (vx * 0.9 - vy * side) * dt, self.y + (vy * 0.9 + vx * side) * dt);
        if let Some((x, y)) = land.grid.below_fall(to) {
            (self.x, self.y) = (x, y + 6.0);
        } else if land.grid.is_water(to, 1.0) {
            (self.x, self.y) = to;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valley() -> (Grid, River) {
        let rows: Vec<String> = (0..60).map(|_| format!("{}{}{}", ".".repeat(30), "~".repeat(10), ".".repeat(20))).collect();
        (Grid::new(&rows, 4.0), River::new(&[(140.0, -10.0), (140.0, 250.0)], 20.0, 30.0, None))
    }

    fn wait(game: &mut Game, seconds: u32) -> Vec<Change> {
        let (grid, river) = valley();
        (0..seconds * 10).flat_map(|_| game.stir(0.1, &Land { grid: &grid, river: &river })).map(|n| n.1).collect()
    }

    #[test]
    fn a_log_by_the_fire_becomes_charcoal_or_ash() {
        for (seconds, left) in [(30, Material::Charcoal), (90, Material::Ash)] {
            let mut game = Game::new(1);
            game.build_fires(&[(40.0, 100.0)]);
            game.drop_at(Material::Wood, (60.0, 100.0));
            game.drop_at(Material::Wood, (90.0, 100.0));
            assert!(wait(&mut game, seconds).contains(&Change::CaughtFire));
            let id = game.loose[0].id;
            game.stamp_out(id);
            assert_eq!((game.loose[0].what, game.loose[1].what), (left, Material::Wood));
        }
    }

    #[test]
    fn clay_turns_to_brick_and_wood_in_the_fire_keeps_it_going() {
        let mut game = Game::new(1);
        game.build_fires(&[(40.0, 100.0)]);
        let before = game.fires[0].wood;
        game.drop_at(Material::Clay, (54.0, 100.0));
        game.drop_at(Material::Wood, (40.0, 102.0));
        wait(&mut game, 60);
        assert_eq!(game.loose.iter().map(|l| l.what).collect::<Vec<_>>(), [Material::Brick]);
        assert!(game.fires[0].wood > before);
    }

    #[test]
    fn the_river_carries_wood_away_and_keeps_stones() {
        let mut game = Game::new(1);
        game.drop_at(Material::Wood, (140.0, 40.0));
        game.drop_at(Material::Stone, (140.0, 40.0));
        assert!(wait(&mut game, 3).contains(&Change::Sank));
        assert!(game.loose[0].y > 90.0 && !game.loose[0].sunk);
        assert!(game.loose[1].y == 40.0 && game.loose[1].sunk);
    }

    #[test]
    fn a_fire_burns_down_to_ash_and_the_neighbours_light_it_again() {
        let mut game = Game::new(1);
        game.build_fires(&[(40.0, 100.0)]);
        (0..170).for_each(|_| game.pass(0.1));
        assert!(!game.fires[0].lit && game.has_leftovers(0));
        assert!(game.rake_out(0).iter().any(|&(m, n)| m == Material::Ash && n >= 4));
        assert!(!game.has_leftovers(0) && !game.feed_fire(0));
        game.sleep();
        assert!(game.fires[0].lit);
    }
}
