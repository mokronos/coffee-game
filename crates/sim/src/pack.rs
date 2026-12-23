//! The backpack: a real container. Things tumble in, wedge against each other, and what sticks out stays outside.

use rapier2d::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{gear::{Gear, Metal}, material::Material, rng::Rng};

/// How many small things fit into the coat pockets.
const POCKETS: usize = 8;
const STEP: f32 = 1.0 / 120.0;
const WALL: f32 = 4.0;
/// Half the width of the meadow around the pack.
pub const MEADOW: f32 = 236.0;
/// How often somebody tries to get a thing in before it stays outside.
const TRIES: u32 = 4;
/// How far a hand reaches for something.
const GRASP: f32 = 13.0;

/// Something in the pack, seen from the middle of its floor. Up is negative, and it is turned clockwise.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Packed {
    pub what: Material,
    pub x: f32,
    pub y: f32,
    pub turn: f32,
}

/// Something that lies around in the valley.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Loose {
    pub what: Material,
    pub x: f32,
    pub y: f32,
}

/// Width and height inside.
pub fn room(frame: Option<Gear>) -> (f32, f32) {
    match frame {
        None => (84.0, 54.0),
        Some(g) => [(108.0, 64.0), (132.0, 76.0), (158.0, 88.0)][g.metal as usize],
    }
}

/// Coat pockets, and the small ones that a well forged frame has hooks for.
pub fn pockets(frame: Option<Gear>) -> usize {
    POCKETS + frame.map_or(0, |g| (g.quality * 4.0 * (g.metal as usize + 1) as f32).round() as usize)
}

/// Its straps are stiff enough to swing things in without laying them.
pub fn swings_in(frame: Option<Gear>) -> bool {
    frame.is_some_and(|g| g.metal >= Metal::Iron)
}

/// It takes up what you walk past.
pub fn follows(frame: Option<Gear>) -> bool {
    frame.is_some_and(|g| g.metal == Metal::Star)
}

/// Half the length and half the thickness.
pub fn extent(what: Material) -> (f32, f32) {
    match what {
        Material::Wood => (15.0, 5.0),
        Material::Ironbark => (16.0, 6.0),
        Material::Moonwood => (17.0, 5.0),
        Material::Stone => (8.0, 6.5),
        Material::Copper | Material::Iron => (7.0, 6.0),
        Material::Skystone => (7.5, 7.5),
        Material::Crystal => (3.5, 7.0),
        Material::Clay | Material::Kaolin => (7.5, 6.0),
        Material::Flower => (3.0, 6.0),
        Material::Berry => (3.5, 3.5),
        Material::Glowcap => (4.5, 4.5),
    }
}

fn heft(what: Material) -> f32 {
    match what {
        Material::Flower | Material::Berry | Material::Glowcap => 0.4,
        Material::Wood | Material::Moonwood => 0.8,
        Material::Ironbark | Material::Clay | Material::Kaolin | Material::Crystal => 1.3,
        _ => 2.2,
    }
}

struct Thing {
    what: Material,
    body: RigidBodyHandle,
}

struct Grip {
    thing: usize,
    joint: ImpulseJointHandle,
}

/// The pack standing open on the ground with everything around it.
pub struct Ground {
    world: PhysicsWorld,
    things: Vec<Thing>,
    hand: RigidBodyHandle,
    grip: Option<Grip>,
    room: (f32, f32),
    owed: f32,
    /// Seconds for which the pack is still being shaken.
    shaking: f32,
    rng: Rng,
}

impl Ground {
    pub fn new(frame: Option<Gear>, packed: &[Packed], around: &[Material]) -> Self {
        let mut world = PhysicsWorld::new();
        world.gravity = Vector::new(0.0, 620.0);
        world.integration_parameters.dt = STEP;
        world.integration_parameters.length_unit = 20.0;
        let room = room(frame);
        let mut wall = |x: f32, y: f32, half_width: f32, half_height: f32, lean: f32| {
            world.insert_collider(ColliderBuilder::cuboid(half_width, half_height).translation(Vector::new(x, y)).rotation(lean).friction(0.6), None);
        };
        let (width, height) = room;
        wall(0.0, 40.0 + WALL, 600.0, 40.0, 0.0);
        wall(0.0, WALL / 2.0, width / 2.0 + WALL, WALL / 2.0, 0.0);
        for side in [-1.0, 1.0] {
            wall(side * (width / 2.0 + WALL / 2.0), -height / 2.0, WALL / 2.0, height / 2.0, 0.0);
            wall(side * (MEADOW + 20.0), -200.0, 20.0, 400.0, 0.0);
        }
        let hand = world.insert_body(RigidBodyBuilder::kinematic_position_based().translation(Vector::new(0.0, -height - 30.0)));
        let mut ground = Self { world, things: Vec::new(), hand, grip: None, room, owed: 0.0, shaking: 0.0, rng: Rng::new(77) };
        for thing in packed {
            ground.put(*thing);
        }
        // They lie in heaps to both sides.
        let start = width / 2.0 + 34.0;
        for (i, &what) in around.iter().enumerate() {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let x = side * (start + (i / 2 * 31) as f32 % (MEADOW - start - 18.0));
            let layer = (i / 2 * 31) as f32 / (MEADOW - start - 18.0);
            let turn = ground.rng.range(-0.3, 0.3);
            ground.put(Packed { what, x, y: -10.0 - 16.0 * layer.floor(), turn });
        }
        ground
    }

    fn put(&mut self, Packed { what, x, y, turn }: Packed) {
        let (long, thick) = extent(what);
        let round = thick.min(long) * 0.45;
        let body = RigidBodyBuilder::dynamic().translation(Vector::new(x, y)).rotation(turn).angular_damping(1.5).linear_damping(0.2).ccd_enabled(true);
        let shape = ColliderBuilder::round_cuboid(long - round, thick - round, round).friction(0.55).restitution(0.08).density(heft(what) * 0.01);
        let (body, _) = self.world.insert(body, shape);
        self.things.push(Thing { what, body });
    }

    pub fn room(&self) -> (f32, f32) {
        self.room
    }

    fn place(&self, i: usize) -> Packed {
        let thing = &self.things[i];
        let body = &self.world.bodies[thing.body];
        let at = body.translation();
        Packed { what: thing.what, x: at.x, y: at.y, turn: body.rotation().angle() }
    }

    pub fn things(&self) -> impl Iterator<Item = Packed> {
        (0..self.things.len()).map(|i| self.place(i))
    }

    pub fn held(&self) -> Option<usize> {
        self.grip.as_ref().map(|g| g.thing)
    }

    pub fn hand(&self) -> (f32, f32) {
        let at = self.world.bodies[self.hand].translation();
        (at.x, at.y)
    }

    /// The thing a hand would get hold of here.
    pub fn within_reach(&self, x: f32, y: f32) -> Option<usize> {
        let gap = |i: usize| {
            let thing = self.place(i);
            let (long, thick) = extent(thing.what);
            let (dx, dy) = (x - thing.x, y - thing.y);
            let (sin, cos) = thing.turn.sin_cos();
            let (along, across) = (dx * cos + dy * sin, dy * cos - dx * sin);
            (along.abs() - long).max(0.0).hypot((across.abs() - thick).max(0.0))
        };
        (0..self.things.len()).map(|i| (i, gap(i))).filter(|(_, d)| *d < GRASP).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
    }

    fn grab(&mut self) {
        let (x, y) = self.hand();
        let Some(thing) = self.within_reach(x, y) else { return };
        let place = self.place(thing);
        let (long, thick) = extent(place.what);
        let (sin, cos) = place.turn.sin_cos();
        let (dx, dy) = (x - place.x, y - place.y);
        let point = Vector::new((dx * cos + dy * sin).clamp(-long, long), (dy * cos - dx * sin).clamp(-thick, thick));
        let joint = RevoluteJointBuilder::new().local_anchor1(Vector::ZERO).local_anchor2(point);
        let joint = self.world.insert_impulse_joint(self.hand, self.things[thing].body, joint);
        self.grip = Some(Grip { thing, joint });
    }

    fn let_go(&mut self) {
        if let Some(grip) = self.grip.take() {
            self.world.remove_impulse_joint(grip.joint);
            self.world.wake_up(self.things[grip.thing].body, true);
        }
    }

    pub fn shake(&mut self) {
        self.shaking = 0.35;
    }

    pub fn is_shaking(&self) -> bool {
        self.shaking > 0.0
    }

    /// Moves the hand towards a place and holds on to whatever is there.
    pub fn advance(&mut self, dt: f32, to: (f32, f32), closed: bool) {
        if closed && self.grip.is_none() {
            self.grab();
        } else if !closed {
            self.let_go();
        }
        self.owed = (self.owed + dt).min(0.05);
        while self.owed >= STEP {
            self.owed -= STEP;
            let at = self.world.bodies[self.hand].translation();
            let to = Vector::new(to.0.clamp(-MEADOW, MEADOW), to.1.clamp(-196.0, -2.0));
            let way = to - at;
            // Fast enough to feel direct, slow enough that nothing is torn through the cloth.
            let step = way * (3.0 / way.length().max(3.0));
            self.world.bodies[self.hand].set_next_kinematic_translation(at + step);
            if self.shaking > 0.0 {
                self.jolt();
            }
            self.world.step();
        }
    }

    fn settle(&mut self, seconds: f32) {
        for _ in 0..(seconds / STEP) as u32 {
            if self.shaking > 0.0 {
                self.jolt();
            }
            self.world.step();
        }
    }

    fn jolt(&mut self) {
        self.shaking -= STEP;
        for i in 0..self.things.len() {
            if self.is_inside(i) {
                let push = Vector::new(self.rng.range(-26.0, 26.0), self.rng.range(-22.0, 10.0));
                let turn = self.rng.range(-0.9, 0.9);
                let body = &mut self.world.bodies[self.things[i].body];
                let (speed, spin) = (body.linvel() + push, body.angvel() + turn);
                body.set_linvel(speed, true);
                body.set_angvel(spin, true);
            }
        }
    }

    fn lies_inside(&self, thing: &Packed) -> bool {
        thing.x.abs() < self.room.0 / 2.0 && (-self.room.1 - 1.0..=WALL).contains(&thing.y)
    }

    /// Below the rim. Whatever is held is in nobody's pack.
    pub fn is_inside(&self, i: usize) -> bool {
        self.held() != Some(i) && self.lies_inside(&self.place(i))
    }

    /// Swings the next thing from the meadow over the mouth of the pack. False when nothing is left outside.
    pub fn swing_in(&mut self) -> bool {
        let Some(next) = (0..self.things.len()).find(|&i| self.held() != Some(i) && !self.is_inside(i) && self.place(i).x.abs() > self.room.0 / 2.0 + WALL) else { return false };
        let half = (self.room.0 / 2.0 - 18.0).max(0.0);
        let at = Vector::new(self.rng.range(-half, half), -self.room.1 - 26.0);
        let tilt = self.rng.range(-1.2, 1.2);
        let body = &mut self.world.bodies[self.things[next].body];
        body.set_translation(at, true);
        body.set_rotation(Rotation::from_angle(tilt), true);
        body.set_linvel(Vector::new(0.0, 40.0), true);
        body.set_angvel(0.0, true);
        true
    }

    /// Folds the pack up: what is in it, and what stays on the ground.
    pub fn close(mut self) -> (Vec<Packed>, Vec<Material>) {
        self.let_go();
        self.settle(0.75);
        let (inside, outside): (Vec<_>, Vec<_>) = self.things().partition(|thing| self.lies_inside(thing));
        (inside, outside.into_iter().map(|t| t.what).collect())
    }
}

/// Drops something into the pack without looking. The pack is unchanged if it does not go in.
pub fn toss(frame: Option<Gear>, packed: &[Packed], what: Material) -> Option<Vec<Packed>> {
    let mut ground = Ground::new(frame, packed, &[what]);
    ground.rng = Rng::new(packed.len() as u64 * 31 + 5);
    let new = packed.len();
    for _ in 0..TRIES {
        ground.swing_in();
        ground.settle(0.5);
        if ground.is_inside(new) {
            break;
        }
        ground.shake();
        ground.settle(0.8);
    }
    let (inside, outside) = ground.close();
    outside.is_empty().then_some(inside)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fill(frame: Option<Gear>, what: Material) -> Vec<Packed> {
        let mut packed = Vec::new();
        while let Some(more) = toss(frame, &packed, what) {
            packed = more;
            assert!(packed.len() < 200);
        }
        packed
    }

    #[test]
    fn a_pack_gets_full_and_a_better_frame_holds_more() {
        let small = fill(None, Material::Wood).len();
        let large = fill(Some(Gear { metal: Metal::Star, quality: 1.0 }), Material::Wood).len();
        assert!((5..16).contains(&small) && large > 2 * small, "{small} {large}");
        assert!(fill(None, Material::Berry).len() > 3 * small);
    }

    #[test]
    fn a_hand_lays_a_log_into_the_pack() {
        let mut ground = Ground::new(None, &[], &[Material::Wood]);
        let wait = |ground: &mut Ground, to, closed| (0..90).for_each(|_| ground.advance(1.0 / 60.0, to, closed));
        wait(&mut ground, (0.0, -90.0), false);
        let log = ground.things().next().unwrap();
        wait(&mut ground, (log.x, log.y), false);
        wait(&mut ground, (log.x, log.y - 90.0), true);
        assert_eq!(ground.held(), Some(0));
        wait(&mut ground, (0.0, -90.0), true);
        assert!(!ground.is_inside(0));
        wait(&mut ground, (0.0, -90.0), false);
        assert!(ground.is_inside(0), "{:?}", ground.place(0));
        let (inside, outside) = ground.close();
        assert_eq!((inside.len(), outside.len()), (1, 0));
    }

    #[test]
    fn a_packed_pack_looks_the_same_when_it_is_opened_again() {
        let packed = fill(None, Material::Stone);
        let (again, lost) = Ground::new(None, &packed, &[]).close();
        assert!(lost.is_empty());
        assert!(packed.iter().zip(&again).all(|(a, b)| (a.x - b.x).hypot(a.y - b.y) < 4.0));
    }
}
