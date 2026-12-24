//! The backpack: a real container. Things tumble in, wedge against each other, and what sticks out stays outside.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use rapier2d::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{gear::{Gear, Metal}, material::Material, rng::Rng};

/// How many small things fit into the coat pockets.
const POCKETS: usize = 8;
const STEP: f32 = 1.0 / 120.0;
const GRAVITY: f32 = 620.0;
const WALL: f32 = 4.0;
/// Seconds for which something may stick out before it stays outside.
const PATIENCE: f32 = 1.4;
/// Something that lies still may look out over the rim this far.
const HEAP: f32 = 4.0;
/// How far a hand reaches for something.
const GRASP: f32 = 6.0;

/// Something in the pack, seen from the middle of its floor. Up is negative, and it is turned clockwise.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Packed {
    pub what: Material,
    pub x: f32,
    pub y: f32,
    pub turn: f32,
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

/// How far around its owner things can be reached, and how many seconds one takes.
pub fn grasp(frame: Option<Gear>) -> (f32, f32) {
    match frame.map(|g| g.metal) {
        None => (24.0, 0.2),
        Some(Metal::Copper) => (28.0, 0.17),
        Some(Metal::Iron) => (44.0, 0.1),
        Some(Metal::Star) => (60.0, 0.08),
    }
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
        Material::Charcoal => (8.0, 5.0),
        Material::Ash | Material::Compost => (6.0, 6.0),
        Material::Brick => (8.0, 4.5),
    }
}

fn heft(what: Material) -> f32 {
    match what {
        Material::Flower | Material::Berry | Material::Glowcap | Material::Charcoal | Material::Ash => 0.4,
        Material::Wood | Material::Moonwood => 0.8,
        Material::Ironbark | Material::Clay | Material::Kaolin | Material::Crystal => 1.3,
        _ => 2.2,
    }
}

fn corners(thing: &Packed) -> [(f32, f32); 4] {
    let ((long, thick), (sin, cos)) = (extent(thing.what), thing.turn.sin_cos());
    [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].map(|(a, b)| {
        let (u, v) = (a * long, b * thick);
        (thing.x + u * cos - v * sin, thing.y + u * sin + v * cos)
    })
}

/// Whether two boxes lie on top of each other: no side of either separates them.
fn overlap(a: &[(f32, f32); 4], b: &[(f32, f32); 4]) -> bool {
    let along = |axis: (f32, f32), of: &[(f32, f32); 4]| of.iter().map(|c| c.0 * axis.0 + c.1 * axis.1).fold((f32::MAX, f32::MIN), |(low, high), x| (low.min(x), high.max(x)));
    [a, b].iter().flat_map(|of| [(of[0], of[1]), (of[1], of[2])]).all(|(from, to)| {
        let axis = (to.0 - from.0, to.1 - from.1);
        let (one, other) = (along(axis, a), along(axis, b));
        one.0 < other.1 && other.0 < one.1
    })
}

struct Thing {
    what: Material,
    body: RigidBodyHandle,
    /// Seconds it has been sticking out of the pack.
    out: f32,
}

/// The backpack with everything that tumbles around in it.
pub struct Bag {
    world: PhysicsWorld,
    things: Vec<Thing>,
    /// A hand with something in it.
    grip: Option<(RigidBodyHandle, usize, ImpulseJointHandle)>,
    room: (f32, f32),
    owed: f32,
    rng: Rng,
}

impl Bag {
    pub fn new(frame: Option<Gear>, packed: &[Packed]) -> Self {
        let mut world = PhysicsWorld::new();
        world.gravity = Vector::new(0.0, GRAVITY);
        world.integration_parameters.dt = STEP;
        world.integration_parameters.length_unit = 20.0;
        let room = room(frame);
        let mut wall = |x: f32, y: f32, half_width: f32, half_height: f32| {
            world.insert_collider(ColliderBuilder::cuboid(half_width, half_height).translation(Vector::new(x, y)).friction(0.6), None);
        };
        let (width, height) = room;
        wall(0.0, 20.0, width / 2.0 + WALL, 20.0);
        for side in [-1.0, 1.0] {
            wall(side * (width / 2.0 + 10.0), -height / 2.0, 10.0, height / 2.0);
        }
        let mut bag = Self { world, things: Vec::new(), grip: None, room, owed: 0.0, rng: Rng::new(77) };
        packed.iter().for_each(|thing| bag.put(*thing));
        bag
    }

    fn put(&mut self, Packed { what, x, y, turn }: Packed) {
        let (long, thick) = extent(what);
        let round = thick.min(long) * 0.45;
        let body = RigidBodyBuilder::dynamic().translation(Vector::new(x, y)).rotation(turn).angular_damping(1.5).linear_damping(0.2).ccd_enabled(true);
        let shape = ColliderBuilder::round_cuboid(long - round, thick - round, round).friction(0.5).restitution(0.12).density(heft(what) * 0.01);
        let (body, _) = self.world.insert(body, shape);
        self.things.push(Thing { what, body, out: 0.0 });
    }

    /// Lets something fall in from above, where it comes to lie lowest.
    pub fn drop_in(&mut self, what: Material) {
        let others: Vec<[(f32, f32); 4]> = self.contents().iter().map(corners).collect();
        let sinks = |x: f32, turn: f32| {
            let lies = |y: f32| corners(&Packed { what, x, y, turn });
            let (width, height) = self.room;
            if lies(0.0).iter().any(|c| c.0.abs() > width / 2.0) {
                return None;
            }
            let free = |y: &f32| lies(*y).iter().all(|c| c.1 < 0.0) && others.iter().all(|other| !overlap(&lies(*y), other));
            (0..).map(|i| -height - 20.0 + 2.0 * i as f32).take_while(free).last()
        };
        let places = (0..=40).flat_map(|i| [0.0, FRAC_PI_2, FRAC_PI_4, -FRAC_PI_4].map(|turn| ((i as f32 / 40.0 - 0.5) * self.room.0, turn)));
        let best = places.filter_map(|(x, turn)| Some((x, turn, sinks(x, turn)?))).max_by(|a, b| a.2.total_cmp(&b.2));
        let (x, turn, _) = best.unwrap_or_default();
        self.put(Packed { what, x, y: -self.room.1 - 20.0, turn });
        self.newest().set_linvel(Vector::new(0.0, 90.0), true);
    }

    /// Puts something into the hand here, which holds it by its middle.
    pub fn hand_over(&mut self, what: Material, (x, y): (f32, f32)) {
        self.let_go();
        let (long, thick) = extent(what);
        self.put(Packed { what, x, y: y.min(-self.room.1 - long.max(thick)), turn: 0.0 });
        self.hold(self.things.len() - 1, (x, y), Vector::ZERO);
    }

    /// Turns what is in the hand.
    pub fn twist(&mut self, by: f32) {
        if let Some((_, i, _)) = self.grip {
            let body = &mut self.world.bodies[self.things[i].body];
            let turn = body.rotation().angle() + by;
            body.set_rotation(Rotation::new(turn), true);
            body.set_angvel(0.0, true);
        }
    }

    fn newest(&mut self) -> &mut RigidBody {
        &mut self.world.bodies[self.things.last().expect("something was put in").body]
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

    pub fn contents(&self) -> Vec<Packed> {
        (0..self.things.len()).map(|i| self.place(i)).collect()
    }

    /// Whether this is still what is in the pack.
    pub fn holds(&self, packed: &[Packed]) -> bool {
        self.things.iter().map(|t| t.what).eq(packed.iter().map(|p| p.what))
    }

    /// Everything sleeps.
    pub fn is_still(&self) -> bool {
        self.things.iter().all(|t| t.out == 0.0 && self.world.bodies[t.body].is_sleeping())
    }

    /// Something is about to fall out.
    pub fn overflows(&self) -> bool {
        self.things.iter().any(|t| t.out > 0.3)
    }

    fn within_reach(&self, x: f32, y: f32) -> Option<usize> {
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

    /// What a hand would take hold of here.
    pub fn at_hand(&self, (x, y): (f32, f32)) -> Option<usize> {
        self.within_reach(x, y)
    }

    /// Takes hold of whatever is here.
    pub fn grab(&mut self, (x, y): (f32, f32)) -> bool {
        self.let_go();
        let Some(i) = self.within_reach(x, y) else { return false };
        let place = self.place(i);
        let (long, thick) = extent(place.what);
        let (sin, cos) = place.turn.sin_cos();
        let (dx, dy) = (x - place.x, y - place.y);
        let point = Vector::new((dx * cos + dy * sin).clamp(-long, long), (dy * cos - dx * sin).clamp(-thick, thick));
        self.hold(i, (x, y), point);
        true
    }

    fn hold(&mut self, i: usize, (x, y): (f32, f32), point: Vector) {
        let hand = self.world.insert_body(RigidBodyBuilder::kinematic_position_based().translation(Vector::new(x, y)));
        let joint = RevoluteJointBuilder::new().local_anchor1(Vector::ZERO).local_anchor2(point);
        let joint = self.world.insert_impulse_joint(hand, self.things[i].body, joint);
        self.grip = Some((hand, i, joint));
    }

    pub fn pull(&mut self, (x, y): (f32, f32)) {
        if let Some((hand, ..)) = self.grip {
            self.world.bodies[hand].set_next_kinematic_translation(Vector::new(x, y));
        }
    }

    pub fn held(&self) -> Option<usize> {
        self.grip.map(|g| g.1)
    }

    pub fn let_go(&mut self) {
        if let Some((hand, i, joint)) = self.grip.take() {
            self.world.remove_impulse_joint(joint);
            self.world.remove_body(hand);
            self.world.wake_up(self.things[i].body, true);
        }
    }

    /// Takes something out for good.
    pub fn take_out(&mut self, i: usize) -> Material {
        self.let_go();
        let thing = self.things.remove(i);
        self.world.remove_body(thing.body);
        self.things.iter().for_each(|t| self.world.bodies[t.body].wake_up(true));
        thing.what
    }

    /// What lies on top.
    pub fn top(&self) -> Option<usize> {
        (0..self.things.len()).min_by(|&a, &b| self.place(a).y.total_cmp(&self.place(b).y))
    }

    /// Whoever carries the pack walks, turns and jumps.
    pub fn jostle(&mut self, x: f32, y: f32) {
        for thing in &self.things {
            let body = &mut self.world.bodies[thing.body];
            let speed = body.linvel() + Vector::new(x, y);
            body.set_linvel(speed, true);
        }
    }

    /// Returns what did not fit and has to stay outside.
    pub fn advance(&mut self, dt: f32) -> Vec<Material> {
        self.owed = (self.owed + dt).min(0.05);
        while self.owed >= STEP {
            self.owed -= STEP;
            self.world.step();
            for i in 0..self.things.len() {
                if self.held() == Some(i) {
                    continue;
                }
                let place = self.place(i);
                let body = &self.world.bodies[self.things[i].body];
                let falling = body.linvel().y > 40.0;
                let sticks_out = place.y < -self.room.1 - HEAP && !falling || place.y > WALL || place.x.abs() > self.room.0 / 2.0;
                let thing = &mut self.things[i];
                thing.out = if sticks_out { thing.out + STEP } else { 0.0 };
                // A little shaking makes room.
                if sticks_out && (thing.out * 5.0).fract() < STEP * 5.0 {
                    self.shake();
                }
            }
        }
        let held = self.held();
        let lost: Vec<usize> = (0..self.things.len()).rev().filter(|&i| held != Some(i) && self.things[i].out > PATIENCE).collect();
        let lost = lost.into_iter().map(|i| self.take_out(i)).collect::<Vec<_>>();
        self.things.iter_mut().filter(|_| !lost.is_empty()).for_each(|t| t.out = 0.0);
        lost
    }

    fn shake(&mut self) {
        for i in 0..self.things.len() {
            let push = Vector::new(self.rng.range(-55.0, 55.0), self.rng.range(-50.0, 20.0));
            let turn = self.rng.range(-2.0, 2.0);
            let body = &mut self.world.bodies[self.things[i].body];
            let (speed, spin) = (body.linvel() + push, body.angvel() + turn);
            body.set_linvel(speed, true);
            body.set_angvel(spin, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Drops things in until one does not fit.
    fn fill(frame: Option<Gear>, what: Material) -> Bag {
        let mut bag = Bag::new(frame, &[]);
        loop {
            bag.drop_in(what);
            if (0..150).any(|_| !bag.advance(1.0 / 60.0).is_empty()) {
                return bag;
            }
            assert!(bag.things.len() < 200);
        }
    }

    #[test]
    fn a_pack_gets_full_and_a_better_frame_holds_more() {
        let small = fill(None, Material::Wood).things.len();
        let large = fill(Some(Gear { metal: Metal::Star, quality: 1.0 }), Material::Wood).things.len();
        assert!((5..16).contains(&small) && large > 2 * small, "{small} {large}");
        assert!(fill(None, Material::Berry).things.len() > 3 * small);
    }

    #[test]
    fn a_packed_pack_looks_the_same_when_it_is_opened_again() {
        let packed = fill(None, Material::Stone).contents();
        let mut again = Bag::new(None, &packed);
        assert!((0..60).all(|_| again.advance(1.0 / 60.0).is_empty()) && again.holds(&packed));
        assert!(packed.iter().zip(&again.contents()).all(|(a, b)| (a.x - b.x).hypot(a.y - b.y) < 6.0));
    }

    #[test]
    fn a_gap_is_found_and_a_hand_can_turn_what_it_holds() {
        let log = |x, y, turn| Packed { what: Material::Wood, x, y, turn };
        // Two logs stand upright and leave a gap that is only wide enough for a third one next to them.
        let mut bag = Bag::new(None, &[log(-36.0, -16.0, FRAC_PI_2), log(6.0, -6.0, 0.0), log(27.0, -16.0, FRAC_PI_2)]);
        bag.drop_in(Material::Wood);
        assert!((0..180).all(|_| bag.advance(1.0 / 60.0).is_empty()));
        assert!(bag.contents()[3].y > -30.0);
        bag.hand_over(Material::Wood, (0.0, -80.0));
        bag.twist(FRAC_PI_2);
        assert!((0..20).all(|_| bag.advance(1.0 / 60.0).is_empty()));
        assert!((bag.contents()[4].turn - FRAC_PI_2).abs() < 0.2 && bag.held() == Some(4));
    }

    #[test]
    fn a_hand_pulls_something_out() {
        let mut bag = Bag::new(None, &[Packed { what: Material::Stone, x: 0.0, y: -8.0, turn: 0.0 }]);
        assert!(!bag.grab((40.0, -50.0)) && bag.grab((2.0, -8.0)));
        for i in 0..60 {
            bag.pull((2.0, -8.0 - i as f32));
            assert!(bag.advance(1.0 / 60.0).is_empty());
        }
        assert!(bag.contents()[0].y < -50.0);
        bag.let_go();
        assert_eq!((bag.top(), bag.take_out(0)), (Some(0), Material::Stone));
    }
}
