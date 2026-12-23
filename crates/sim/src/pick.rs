//! Picking: a springy branch full of cherries that ripen while you watch. Ripe ones come off after a short tug,
//! green ones hold on and shake the branch. A bird wants the ripest. Places are pixels of the picture.

use crate::{
    pixels::{Picture, Tone, noise, tone},
    rng::Rng,
};

pub const CHERRIES: usize = 10;
/// How long there is light to pick by.
pub const SECONDS: f32 = 17.0;
pub const PICTURE: (usize, usize) = (480, 220);
/// Middle of the basket's opening.
pub const BASKET_Y: f32 = 206.0;

const NODES: usize = 25;
const GAP: f32 = 20.0;
const BASKET_REACH: f32 = 38.0;
const GRASS_Y: f32 = 300.0;
/// Faster than this the branch throws off what is overripe.
const SHAKE_OFF: f32 = 75.0;
const PECK_SECONDS: f32 = 2.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Green,
    Ripe,
    Overripe,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Hanging,
    Falling { x: f32, y: f32, speed: f32, picked: bool },
    /// Its place in the order of arrival.
    Basket(usize),
    Lost,
}

#[derive(Clone, Copy, Debug)]
pub struct Cherry {
    pub ripeness: f32,
    pub state: State,
    along: f32,
    stalk: f32,
    speed: f32,
    swing: f32,
    swinging: f32,
}

impl Cherry {
    pub fn grade(&self) -> Grade {
        match self.ripeness {
            r if r < 0.7 => Grade::Green,
            r if r < 1.25 => Grade::Ripe,
            _ => Grade::Overripe,
        }
    }

    pub fn hangs(&self) -> bool {
        self.state == State::Hanging
    }

    /// The pull it takes to get it off, from 0 to 1.
    fn grip(&self) -> f32 {
        match self.grade() {
            Grade::Green => 1.0 - 0.45 * ((self.ripeness - 0.5) / 0.2).clamp(0.0, 1.0),
            Grade::Ripe => 0.34,
            Grade::Overripe => 0.14,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    Away(f32),
    Coming(usize),
    Pecking(usize, f32),
    Watching,
    Leaving,
}

#[derive(Clone, Copy, Debug)]
pub struct Bird {
    pub x: f32,
    pub y: f32,
    pub mood: Mood,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Picked(usize),
    ShakenOff(usize),
    InBasket(usize),
    InGrass,
    BirdCame,
    BirdAte(usize),
    BirdLeft,
}

pub struct Branch {
    pub cherries: Vec<Cherry>,
    pub bird: Bird,
    pub basket: f32,
    pub time: f32,
    pub over: bool,
    /// The cherry in your fingers and how hard you pull.
    pub held: Option<(usize, f32)>,
    bend: [f32; NODES],
    speed: [f32; NODES],
    collected: usize,
    friend: bool,
    rng: Rng,
}

impl Branch {
    pub fn new(rng: &mut Rng, long: bool, friend: bool) -> Self {
        let count = CHERRIES + if long { 2 } else { 0 };
        let mut order: Vec<usize> = (0..count).collect();
        for i in (1..count).rev() {
            order.swap(i, rng.index(i + 1));
        }
        let cherries = order
            .into_iter()
            .enumerate()
            .map(|(i, turn)| Cherry {
                ripeness: 0.85 - 0.11 * turn as f32 + rng.range(-0.08, 0.08),
                state: State::Hanging,
                along: 58.0 + 382.0 * i as f32 / (count - 1) as f32,
                stalk: [26.0, 46.0][i % 2] + rng.range(-3.0, 3.0),
                speed: rng.range(0.095, 0.135),
                swing: 0.0,
                swinging: 0.0,
            })
            .collect();
        let bird = Bird { x: 520.0, y: -30.0, mood: Mood::Away(rng.range(2.5, 4.5)) };
        Self {
            cherries,
            bird,
            basket: 240.0,
            time: 0.0,
            over: false,
            held: None,
            bend: [0.0; NODES],
            speed: [0.0; NODES],
            collected: 0,
            friend,
            rng: Rng::new((rng.unit() * 1e6) as u64),
        }
    }

    /// 1 in the sun, 0 at dusk.
    pub fn light(&self) -> f32 {
        1.0 - (self.time / SECONDS).min(1.0)
    }

    fn between(values: &[f32; NODES], x: f32) -> f32 {
        let at = (x / GAP).clamp(0.0, (NODES - 1) as f32 - 0.001);
        let i = at as usize;
        values[i] + (values[i + 1] - values[i]) * (at - i as f32)
    }

    /// The middle of the wood at this place.
    pub fn height(&self, x: f32) -> f32 {
        78.0 + 16.0 * (x * 0.011).sin() + 0.00012 * x * x + Self::between(&self.bend, x)
    }

    pub fn slope(&self, x: f32) -> f32 {
        (self.height(x + 6.0) - self.height(x - 6.0)) / 12.0
    }

    fn thickness(x: f32) -> f32 {
        9.5 - 6.5 * x / 480.0
    }

    fn knot(&self, i: usize) -> (f32, f32) {
        let x = self.cherries[i].along;
        (x, self.height(x) + Self::thickness(x) - 1.0)
    }

    /// The middle of a cherry.
    pub fn place(&self, i: usize) -> (f32, f32) {
        let cherry = &self.cherries[i];
        if let State::Falling { x, y, .. } = cherry.state {
            return (x, y);
        }
        let (x, y) = self.knot(i);
        let pull = self.held.filter(|h| h.0 == i).map_or(0.0, |h| h.1);
        let length = cherry.stalk + 9.0 * pull;
        (x + length * cherry.swing.sin(), y + length * cherry.swing.cos())
    }

    /// The hanging cherry closest to a place.
    pub fn nearest(&self, x: f32, y: f32) -> Option<(usize, f32)> {
        let distance = |i: usize| {
            let at = self.place(i);
            (at.0 - x).hypot(at.1 - y)
        };
        (0..self.cherries.len()).filter(|&i| self.cherries[i].hangs()).map(|i| (i, distance(i))).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    pub fn grab(&mut self, i: usize) -> bool {
        let free = !self.over && self.cherries[i].hangs();
        if free {
            self.held = Some((i, 0.0));
            if matches!(self.bird.mood, Mood::Coming(at) | Mood::Pecking(at, _) if at == i) {
                self.bird.mood = Mood::Leaving;
            }
        }
        free
    }

    pub fn let_go(&mut self) {
        self.held = None;
    }

    /// Frightens the bird. False if it isn't there.
    pub fn shoo(&mut self) -> bool {
        let there = matches!(self.bird.mood, Mood::Coming(_) | Mood::Pecking(..));
        if there {
            self.bird.mood = Mood::Leaving;
        }
        there
    }

    pub fn finish(&mut self) {
        self.over = true;
        self.held = None;
    }

    pub fn is_done(&self) -> bool {
        self.over && !self.cherries.iter().any(|c| matches!(c.state, State::Falling { .. }))
    }

    /// `drag` is how far the hand moved down, which pulls harder than just holding on.
    pub fn step(&mut self, dt: f32, drag: f32) -> Vec<Event> {
        let mut events = Vec::new();
        self.time += dt;
        for cherry in self.cherries.iter_mut().filter(|c| c.hangs()) {
            cherry.ripeness += cherry.speed * dt;
        }
        self.tug(dt, drag, &mut events);
        self.sway(dt);
        self.shake_off(&mut events);
        self.drop(dt, &mut events);
        self.fly(dt, &mut events);
        if self.time >= SECONDS || !self.cherries.iter().any(Cherry::hangs) {
            self.finish();
        }
        events
    }

    fn tug(&mut self, dt: f32, drag: f32, events: &mut Vec<Event>) {
        let Some((i, pull)) = self.held else { return };
        let pull = pull + 0.85 * dt + drag.max(0.0) * 0.008;
        self.held = Some((i, pull));
        if pull >= self.cherries[i].grip() {
            let (x, y) = self.place(i);
            self.cherries[i].state = State::Falling { x, y, speed: 40.0, picked: true };
            self.held = None;
            events.push(Event::Picked(i));
        }
    }

    fn sway(&mut self, dt: f32) {
        const PARTS: usize = 6;
        let dt = dt.min(0.05) / PARTS as f32;
        let mut load = [0.0; NODES];
        let mut hang = |x: f32, weight: f32| load[(x / GAP).round() as usize] += weight;
        if let Some((i, pull)) = self.held {
            let tremble = if pull > 0.45 { 1.0 + 0.7 * (self.time * 41.0).sin() } else { 1.0 };
            hang(self.cherries[i].along, 4200.0 * pull * tremble);
        }
        if matches!(self.bird.mood, Mood::Pecking(..) | Mood::Watching) {
            hang(self.bird.x.clamp(0.0, 480.0), 700.0);
        }
        for _ in 0..PARTS {
            let old = self.bend;
            for i in 1..NODES {
                let soft = i as f32 / NODES as f32;
                let next = old[(i + 1).min(NODES - 1)];
                let wind = 9.0 * (self.time * 1.3 + i as f32 * 0.2).sin() * soft;
                let force = 900.0 * (old[i - 1] + next - 2.0 * old[i]) - (150.0 - 125.0 * soft) * old[i] + load[i] + wind;
                self.speed[i] = (self.speed[i] + force * dt) * (1.0 - 3.6 * dt);
                self.bend[i] += self.speed[i] * dt;
            }
        }
        for i in 0..self.cherries.len() {
            let push = Self::between(&self.speed, self.cherries[i].along);
            let time = self.time;
            let cherry = &mut self.cherries[i];
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            cherry.swinging += (-38.0 * cherry.swing + side * push * 0.055 + 0.7 * (time * 1.7 + cherry.along).sin()) * dt * PARTS as f32;
            cherry.swinging *= 1.0 - 1.6 * dt * PARTS as f32;
            cherry.swing = (cherry.swing + cherry.swinging * dt * PARTS as f32).clamp(-0.7, 0.7);
        }
    }

    fn shake_off(&mut self, events: &mut Vec<Event>) {
        for i in 0..self.cherries.len() {
            let cherry = self.cherries[i];
            let held = self.held.is_some_and(|h| h.0 == i);
            if cherry.hangs() && !held && cherry.grade() == Grade::Overripe && Self::between(&self.speed, cherry.along).abs() > SHAKE_OFF {
                let (x, y) = self.place(i);
                self.cherries[i].state = State::Falling { x, y, speed: 0.0, picked: false };
                events.push(Event::ShakenOff(i));
            }
        }
    }

    fn drop(&mut self, dt: f32, events: &mut Vec<Event>) {
        if let Some((i, _)) = self.held {
            self.basket += (self.cherries[i].along - self.basket) * (1.0 - (-9.0 * dt).exp());
        }
        for i in 0..self.cherries.len() {
            let State::Falling { mut x, mut y, mut speed, picked } = self.cherries[i].state else { continue };
            let above = y < BASKET_Y;
            speed += 620.0 * dt;
            y += speed * dt;
            if picked {
                x += (self.basket - x) * (1.0 - (-7.0 * dt).exp());
            }
            let caught = above && y >= BASKET_Y && (picked || (x - self.basket).abs() < BASKET_REACH);
            self.cherries[i].state = if caught {
                self.collected += 1;
                events.push(Event::InBasket(i));
                State::Basket(self.collected - 1)
            } else if y > GRASS_Y {
                events.push(Event::InGrass);
                State::Lost
            } else {
                State::Falling { x, y, speed, picked }
            };
        }
    }

    fn fly(&mut self, dt: f32, events: &mut Vec<Event>) {
        let seat = |branch: &Self, x: f32| (x, branch.height(x) - Self::thickness(x) - 19.0);
        let toward = |bird: &mut Bird, (x, y): (f32, f32), pace: f32| {
            let (dx, dy) = (x - bird.x, y - bird.y);
            let far = dx.hypot(dy);
            let part = (pace * dt / far.max(0.01)).min(1.0);
            (bird.x, bird.y) = (bird.x + dx * part, bird.y + dy * part);
            far < 3.0
        };
        let mut bird = self.bird;
        match bird.mood {
            Mood::Away(wait) if wait > 0.0 => bird.mood = Mood::Away(wait - dt),
            Mood::Away(_) => {
                let ripest = (0..self.cherries.len())
                    .filter(|&i| self.cherries[i].hangs() && self.cherries[i].grade() != Grade::Green && self.held.is_none_or(|h| h.0 != i))
                    .max_by(|&a, &b| self.cherries[a].ripeness.total_cmp(&self.cherries[b].ripeness));
                if let Some(i) = ripest.filter(|_| !self.over) {
                    bird = Bird { x: 520.0, y: -30.0, mood: Mood::Coming(i) };
                    events.push(Event::BirdCame);
                }
            }
            Mood::Coming(i) if !self.cherries[i].hangs() => bird.mood = Mood::Leaving,
            Mood::Coming(i) => {
                let x = if self.friend { 466.0 } else { self.cherries[i].along - 12.0 };
                if toward(&mut bird, seat(self, x), 330.0) {
                    bird.mood = if self.friend { Mood::Watching } else { Mood::Pecking(i, 0.0) };
                }
            }
            Mood::Pecking(i, time) if self.cherries[i].hangs() => {
                (_, bird.y) = seat(self, bird.x);
                bird.mood = Mood::Pecking(i, time + dt);
                if time > PECK_SECONDS {
                    self.cherries[i].state = State::Lost;
                    bird.mood = Mood::Leaving;
                    events.push(Event::BirdAte(i));
                }
            }
            Mood::Pecking(..) => bird.mood = Mood::Leaving,
            Mood::Watching => (_, bird.y) = seat(self, bird.x),
            Mood::Leaving => {
                if toward(&mut bird, (530.0, -40.0), 420.0) {
                    bird.mood = Mood::Away(self.rng.range(3.0, 5.0));
                    events.push(Event::BirdLeft);
                }
            }
        }
        self.bird = bird;
    }

    pub fn basket_holds(&self, grade: Grade) -> u32 {
        self.cherries.iter().filter(|c| matches!(c.state, State::Basket(_)) && c.grade() == grade).count() as u32
    }

    /// How many red cherries are in the basket and how good they are, and how many green ones.
    pub fn harvest(&self) -> ((u32, f32), u32) {
        let (ripe, overripe) = (self.basket_holds(Grade::Ripe), self.basket_holds(Grade::Overripe));
        let red = ripe + overripe;
        ((red, (ripe as f32 + 0.45 * overripe as f32) / red.max(1) as f32), self.basket_holds(Grade::Green))
    }

    /// Draws the wood and the stalks.
    pub fn paint(&self, data: &mut [u8]) {
        const INK: Tone = tone(0x2a1a22);
        const BARK: [Tone; 5] = [tone(0x4b3028), tone(0x6b4535), tone(0x8a5f45), tone(0xa97d58), tone(0xc79d70)];
        let mut picture = Picture::cleared(data, PICTURE.0);
        for (i, cherry) in self.cherries.iter().enumerate().filter(|(_, c)| c.hangs()) {
            let (from, to) = (self.knot(i), self.place(i));
            for step in 0..=40 {
                let t = step as f32 / 40.0;
                let bow = 2.5 * (t * std::f32::consts::PI).sin() * if i % 2 == 0 { 1.0 } else { -1.0 };
                let (x, y) = (from.0 + (to.0 - from.0) * t + bow, from.1 + (to.1 - 14.0 - from.1) * t);
                let green = if cherry.ripeness > 1.25 { tone(0x8a6a3c) } else { tone(0x7fa84a) };
                for (dx, color) in [(-1, INK), (2, INK), (0, green), (1, tone(0x4f7a3c))] {
                    picture.put(x as i32 + dx, y as i32, color);
                }
            }
        }
        for x in 0..PICTURE.0 as i32 {
            let across = x as f32;
            let knobs = 1.6 * (noise(across * 0.09, 3.0) - 0.5) + if x % 61 < 5 { 1.0 } else { 0.0 };
            let half = Self::thickness(across) * (1.0 + self.slope(across).powi(2)).sqrt() + knobs;
            let middle = self.height(across);
            let (top, bottom) = ((middle - half).round() as i32, (middle + half).round() as i32);
            for y in top..=bottom {
                let round = (y - top) as f32 / (bottom - top).max(1) as f32;
                let rough = noise(across * 0.12, y as f32 * 0.7 - self.height(across) * 0.7 + 40.0);
                let shade = 4.2 - 4.6 * round + 1.9 * (rough - 0.5) - if x % 61 == 0 { 1.5 } else { 0.0 };
                let color = if y == top || y == bottom { INK } else { BARK[shade.clamp(0.0, 4.0) as usize] };
                picture.put(x, y, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn play(seed: u64, long: bool, friend: bool, wanted: fn(&Branch, usize) -> bool) -> Branch {
        let mut branch = Branch::new(&mut Rng::new(seed * 7919), long, friend);
        let mut rest = 0.0;
        while !branch.is_done() {
            branch.step(DT, 0.0);
            rest -= DT;
            if branch.held.is_none() && rest < 0.0 && let Some(i) = (0..branch.cherries.len()).find(|&i| branch.cherries[i].hangs() && wanted(&branch, i)) {
                branch.grab(i);
                rest = 0.3;
            }
        }
        branch
    }

    fn ripe(branch: &Branch, i: usize) -> bool {
        branch.cherries[i].grade() == Grade::Ripe
    }

    #[test]
    fn a_patient_picker_fills_the_basket_with_ripe_ones() {
        for seed in 1..40 {
            let ((amount, quality), green) = play(seed, false, false, ripe).harvest();
            assert!(amount >= 8 && quality > 0.9 && green == 0, "seed {seed}: {amount} at {quality}");
        }
    }

    #[test]
    fn green_ones_come_off_too_if_you_insist() {
        let (_, green) = play(3, false, false, |b, i| b.cherries[i].grade() == Grade::Green).harvest();
        assert!(green >= 4, "{green}");
    }

    #[test]
    fn shaking_the_branch_costs_overripe_cherries() {
        let mut branch = Branch::new(&mut Rng::new(5), false, true);
        branch.cherries.iter_mut().for_each(|c| c.ripeness = 1.5);
        branch.cherries[8].ripeness = 0.0;
        branch.grab(8);
        let fell = (0..150).flat_map(|_| branch.step(DT, 0.0)).filter(|e| matches!(e, Event::ShakenOff(_))).count();
        assert!((1..9).contains(&fell), "{fell}");
    }

    #[test]
    fn the_bird_steals_unless_it_is_shooed_or_a_friend() {
        let stolen = |friend, shoo| {
            let mut branch = Branch::new(&mut Rng::new(77), false, friend);
            let mut eaten = 0;
            while !branch.is_done() {
                eaten += branch.step(DT, 0.0).iter().filter(|e| matches!(e, Event::BirdAte(_))).count();
                if shoo && matches!(branch.bird.mood, Mood::Pecking(..)) {
                    assert!(branch.shoo());
                }
            }
            eaten
        };
        assert!(stolen(false, false) >= 1);
        assert_eq!(stolen(false, true) + stolen(true, false), 0);
    }

    #[test]
    fn a_long_branch_carries_two_more() {
        let ((amount, _), _) = play(9, true, false, ripe).harvest();
        assert!(amount >= 10, "{amount}");
    }
}
