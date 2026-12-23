//! Everything that stands around in the valley and can be sat on, leaned against, shaken or poked, and the river.

use bevy::{platform::collections::HashMap, prelude::*};
use coffee_sim::pastimes::{Around, Feeling, Thing, Way};

use crate::{
    HOUR_SECONDS, Mode, Play,
    anim::Animation,
    bag::Backpack,
    fx::{Fx, Puff},
    guests::Guest,
    interact::{Action, Offer},
    player::{Player, Rest},
    sky::{Critter, Lamp},
    world::{Map, SpotKind},
};

const GOLD: Color = Color::srgb(1.0, 0.9, 0.54);
/// How far from the foot of something it can be reached.
const REACH: f32 = 13.0;
/// How far the seat of the swing goes, see SWING in art/wild.py.
const SWING: f32 = 9.0;
const SWING_FRAMES: usize = 20;
/// Where the seat hangs, seen from the foot of the oak.
const SEAT: Vec2 = Vec2::new(24.0, 2.0);
const FIRE_REACH: f32 = 64.0;
/// Seconds under water.
const DIVE: f32 = 1.3;

/// Something on the map that can be touched.
pub struct Placed {
    pub thing: Thing,
    pub at: Vec2,
    pub entity: Entity,
    pub tag: &'static str,
}

/// Lamps that somebody has put out, with their old radius.
#[derive(Resource, Default)]
pub struct PutOut(HashMap<usize, (Entity, f32)>);

/// The oak with the player on its swing.
#[derive(Resource)]
struct Swinging(Entity, f32);

pub fn plugin(app: &mut App) {
    app.init_resource::<PutOut>().add_systems(Update, (swing, feel, surface).run_if(in_state(Mode::World)));
}

fn distance(placed: &Placed, from: Vec2) -> f32 {
    let half = placed.thing.half();
    let foot = Rect::new(placed.at.x - half, placed.at.y - 8.0, placed.at.x + half, placed.at.y);
    from.distance(from.clamp(foot.min, foot.max))
}

/// What can be done here just for fun, if there is nothing else to do.
pub fn offer(map: &Map, player: &Player, ahead: Vec2, guests: &Query<(Entity, &Guest)>, critters: &Query<(Entity, &Critter)>) -> Option<Offer> {
    let quiet = |action, label: &str, at, height| Some(Offer { action: Some(action), label: label.into(), at, height, quiet: true, hint: None });
    if player.swimming {
        return quiet(Action::Dive, "Dive", player.at, 34.0);
    }
    let animal = critters.iter().filter(|(_, c)| c.is_tame()).map(|(e, c)| (e, c.at, c.at.distance(player.at))).filter(|(.., far)| *far < 20.0).min_by(|a, b| a.2.total_cmp(&b.2));
    if let Some((entity, at, _)) = animal {
        return quiet(Action::Stroke(entity), "Pet", at, 28.0);
    }
    let seat = map.seats.iter().enumerate().find(|(_, seat)| seat.distance(player.at) < 15.0 && guests.iter().all(|(_, g)| g.at.distance(**seat) > 12.0));
    if let Some((i, seat)) = seat {
        return quiet(Action::Chair(i), "Sit", *seat, 38.0);
    }
    let far = |placed: &Placed| distance(placed, player.at).min(distance(placed, ahead));
    let near = map.things.iter().enumerate().filter(|(_, t)| t.thing != Thing::Campfire).map(|(i, t)| (i, t, far(t))).filter(|(.., far)| *far < REACH).min_by(|a, b| a.2.total_cmp(&b.2));
    if let Some((i, placed, _)) = near {
        let height = match placed.thing.way() {
            Way::Sit(height) | Way::Doze(height) => height + 22.0,
            Way::Lean | Way::Swing => 48.0,
            Way::Touch => 42.0,
        };
        // Long things are used where one stands.
        let half = placed.thing.half() - 6.0;
        let x = if half > 12.0 { player.at.x.clamp(placed.at.x - half, placed.at.x + half) } else { placed.at.x };
        return quiet(Action::Touch(i), placed.thing.verb(), Vec2::new(x, placed.at.y), height);
    }
    None
}

/// Uses the thing, from where the offer showed it.
pub fn touch(fx: &mut Fx, play: &mut Play, map: &Map, player: &mut Player, i: usize, at: Vec2) {
    let placed = &map.things[i];
    let thing = placed.thing;
    let answer = play.touch(i, thing);
    match thing.way() {
        Way::Sit(height) => {
            fx.sounds.play("sit");
            player.settle(at + Vec2::Y, Rest { pose: "sit", height, flies: false });
        }
        Way::Doze(height) => {
            fx.sounds.play("sit");
            player.settle(at + Vec2::Y, Rest { pose: "doze", height, flies: true });
        }
        Way::Lean => {
            fx.sounds.play_at("rustle", 0.4, 0.8);
            fx.puff(Puff::Leaf, placed.at, 60.0, 2);
            player.settle(placed.at + Vec2::Y * 2.0, Rest { pose: "lean", height: 0.0, flies: false });
        }
        Way::Swing => {
            fx.sounds.play("tree_creak");
            fx.commands.insert_resource(Swinging(placed.entity, 0.0));
            player.settle(placed.at + SEAT, Rest { pose: "sit", height: 14.0, flies: false });
        }
        Way::Touch => react(fx, map, player, placed),
    }
    if thing.way() == Way::Touch {
        fx.squash(placed.entity);
        if !answer.text.is_empty() {
            fx.say(placed.at - Vec2::Y * 4.0, answer.text);
        }
    }
    if answer.coins < 0 {
        fx.icon(player.at, "coin");
    }
    if let Some(find) = answer.find {
        fx.sounds.play("pickup");
        fx.text(player.at, format!("+1 {}", find.name().to_lowercase()), GOLD);
        play.find(find, 1, player.at.into());
    }
}

fn react(fx: &mut Fx, map: &Map, player: &mut Player, placed: &Placed) {
    let at = placed.at;
    match placed.thing {
        Thing::FruitTree => {
            fx.sounds.play("rustle");
            fx.puff(Puff::Leaf, at, 40.0, 10);
            fx.puff(Puff::Cherry, at, 40.0, 2);
        }
        Thing::Blossom => {
            fx.sounds.play("rustle");
            fx.puff(Puff::Petal, at, 58.0, 40);
        }
        Thing::Barrel => fx.sounds.play_at("place", 0.8, 0.7),
        Thing::Woodpile | Thing::Coop | Thing::Birdhouse => fx.sounds.play_at("place", 0.7, 1.2),
        Thing::Mailbox => fx.sounds.play("lever"),
        Thing::Sack | Thing::Laundry => fx.sounds.play("spread"),
        Thing::Mushrooms => {
            fx.sounds.play("pop");
            fx.puff(Puff::Steam, at, 8.0, 12);
        }
        Thing::Beehives => fx.puff(Puff::Spark, at, 26.0, 6),
        Thing::Shrine => fx.sounds.play_at("star3", 0.8, 0.8),
        Thing::Crystal => {
            fx.sounds.play_at("star1", 0.7, 1.3);
            fx.puff(Puff::Gem, at, 22.0, 14);
        }
        Thing::Well => {
            fx.sounds.play("sip");
            fx.puff(Puff::Water, at, 20.0, 8);
        }
        Thing::Fountain => {
            fx.sounds.play("coin");
            fx.puff(Puff::Water, at, 22.0, 10);
        }
        Thing::Cairn => fx.sounds.play_at("place", 0.8, 1.4),
        Thing::Easel => fx.sounds.play("spread"),
        Thing::FairyRing => {
            fx.sounds.play("glint");
            fx.puff(Puff::Spark, at, 6.0, 26);
            player.cheer = 1.6;
        }
        Thing::HollowOak => fx.sounds.play_at("rustle", 0.5, 0.7),
        Thing::AxeStump => {
            fx.sounds.play("tree_creak");
            fx.shake.0 = 0.15;
        }
        Thing::Sign => {
            let (name, kind) = match placed.tag {
                "field" => ("Fields", SpotKind::Plot),
                "river" => ("Water mill", SpotKind::Wash),
                "roast" => ("Roasting yard", SpotKind::Roast),
                "market" => ("Market", SpotKind::Market),
                "forest" => ("Cloud forest", SpotKind::Stones),
                "home" => ("Home", SpotKind::Home),
                "clay" => ("Potter's bank", SpotKind::Wheel),
                "wood" => ("Carpenter", SpotKind::Workbench),
                "timber" => ("The timber", SpotKind::Tree),
                "copper" => ("Quarry", SpotKind::Rock),
                "moor" => ("Moor and hot spring", SpotKind::Spring),
                _ => ("Your cafe", SpotKind::Brew),
            };
            fx.sounds.play("page");
            fx.say(at - Vec2::Y * 4.0, &format!("{name}, {}", Map::bearing(at, map.spot(kind, 0).at())));
        }
        _ => fx.sounds.play("place"),
    }
}

/// Lights a lantern, or puts it out until somebody lights it again.
fn switch(fx: &mut Fx, out: &mut PutOut, i: usize, at: Vec2, lamps: &Query<(Entity, &Lamp, &Transform)>) -> bool {
    if let Some((entity, radius)) = out.0.remove(&i) {
        fx.commands.entity(entity).insert(Lamp(radius));
        fx.puff(Puff::Ember, at, 36.0, 6);
        return true;
    }
    let near = lamps.iter().find(|(_, _, t)| (t.translation.x - at.x).abs() < 2.0 && (0.0..60.0).contains(&(t.translation.y + at.y)));
    if let Some((entity, lamp, _)) = near {
        out.0.insert(i, (entity, lamp.0));
        fx.commands.entity(entity).remove::<Lamp>();
        fx.puff(Puff::Smoke, at, 36.0, 3);
    }
    false
}

pub fn light(In((i, at)): In<(usize, Vec2)>, map: Res<Map>, mut out: ResMut<PutOut>, lamps: Query<(Entity, &Lamp, &Transform)>, mut sprites: Query<&mut Sprite>, mut fx: Fx) {
    let lit = switch(&mut fx, &mut out, i, at, &lamps);
    fx.sounds.play_at("kiln_light", 0.4, if lit { 1.5 } else { 1.1 });
    if let Ok(mut sprite) = sprites.get_mut(map.things[i].entity) {
        sprite.color = if lit { Color::WHITE } else { Color::srgb(0.62, 0.6, 0.7) };
    }
}

/// Carries the player along with the seat.
fn swing(mut commands: Commands, time: Res<Time>, swinging: Option<ResMut<Swinging>>, mut player: Single<&mut Player>, mut oaks: Query<&mut Animation>, mut fx: Fx) {
    let Some(mut swinging) = swinging else { return };
    let Ok(mut oak) = oaks.get_mut(swinging.0) else { return };
    if player.rest.is_none() {
        oak.play("sway");
        player.offset = Vec2::ZERO;
        commands.remove_resource::<Swinging>();
        return;
    }
    let before = swinging.1;
    swinging.1 += time.delta_secs() * 10.0;
    let frame = swinging.1 as usize % SWING_FRAMES;
    oak.hold("ride", frame);
    let s = SWING * (std::f32::consts::TAU * frame as f32 / SWING_FRAMES as f32).sin();
    player.offset = Vec2::new(s, s * s * 0.04);
    if before % 20.0 > swinging.1 % 20.0 {
        fx.sounds.play_at("tree_creak", 0.18, 1.6);
    }
}

/// Water, rain, wind and fire. What they do to a body can be seen on it.
fn feel(
    time: Res<Time>,
    map: Res<Map>,
    player: Single<&Player>,
    guests: Query<&Guest>,
    mut play: ResMut<Play>,
    mut next: Local<f32>,
    mut breath: Local<f32>,
    mut remarked: Local<bool>,
    mut fx: Fx,
) {
    let warms = |at: Vec2| at.distance(player.at) < FIRE_REACH;
    let by_fire = play.fires.iter().any(|f| f.lit && warms(Vec2::new(f.x, f.y)))
        || play.loose.iter().any(|l| l.burning && warms(Vec2::new(l.x, l.y)))
        || warms(map.spot(SpotKind::Roast, 0).at())
        || play.kiln.is_burning() && warms(map.spot(SpotKind::Kiln, 0).at());
    let in_spring = player.rest.is_some_and(|rest| rest.pose == "float");
    let around = Around { hour: play.hour, rain: if map.is_dry(player.at) { 0.0 } else { play.rain() }, by_fire: by_fire && !player.in_water, in_river: player.swimming, in_spring };
    let (before, dripping) = (play.bather.feeling(), play.bather.is_dripping());
    play.bather.feel(time.delta_secs() / HOUR_SECONDS, around);
    if player.sunk > 2.0 {
        play.bather.wet = play.bather.wet.max(0.4);
    }
    let feeling = play.bather.feeling();
    if feeling != before {
        let (words, habit) = match feeling {
            Feeling::Cold => ("So cold! A fire would be nice", "Cold"),
            Feeling::Cosy => ("Warm and cosy", "Cosy"),
            Feeling::Fine => ("", "Fine"),
        };
        fx.text(player.at, words, GOLD);
        play.get_used_to(habit);
    } else if dripping && !play.bather.is_dripping() {
        fx.text(player.at, "Almost dry", GOLD);
    }
    *breath -= time.delta_secs();
    if *breath < 0.0 {
        *breath = 1.5;
        if feeling == Feeling::Cold && !player.hidden && player.under <= 0.0 {
            fx.puff(Puff::Steam, player.at + player.facing.vector() * 5.0, 21.0, 2);
        }
    }
    if player.sunk > 1.0 || play.bather.wet <= 0.0 {
        *remarked = false;
        return;
    }
    *next -= time.delta_secs();
    if *next > 0.0 {
        return;
    }
    *next = fx.dice.0.range(0.12, 0.4) / play.bather.wet.max(0.2);
    if play.bather.is_dripping() {
        let height = 6.0 + fx.dice.0.range(0.0, 14.0);
        fx.puff(Puff::Drip, player.at, height, 1);
    }
    if by_fire {
        fx.puff(Puff::Steam, player.at, 24.0, 1);
    }
    if !*remarked
        && play.rain() == 0.0
        && play.bather.is_dripping()
        && let Some(guest) = guests.iter().find(|g| g.at.distance(player.at) < 60.0)
    {
        *remarked = true;
        let line = ["You're dripping!", "Did you fall in?", "Is it raining?", "Nice day for a swim?"][fx.dice.0.index(4)];
        fx.say(guest.at - Vec2::Y * 14.0, line);
    }
}

/// Drinks the coffee that was meant for somebody else.
pub fn drink(fx: &mut Fx, play: &mut Play, player: &mut Player) {
    let warm = play.cup.as_ref().is_some_and(|cup| cup.is_steaming());
    if play.drink() {
        fx.sounds.play("sip");
        fx.puff(Puff::Steam, player.at, 26.0, if warm { 6 } else { 0 });
        fx.text(player.at, if warm { "Warm down to the toes" } else { "Refreshing. Sort of" }, GOLD);
        player.cheer = 0.7;
    }
}

pub fn dive(fx: &mut Fx, player: &mut Player) {
    player.under = DIVE;
    fx.sounds.play_at("splash", 0.6, 0.8);
    fx.puff(Puff::Water, player.at, 3.0, 14);
}

/// Comes up again with whatever was down there.
fn surface(player: Single<&Player>, mut play: ResMut<Play>, mut pack: ResMut<Backpack>, mut below: Local<bool>, mut bubble: Local<f32>, time: Res<Time>, mut fx: Fx) {
    if player.under > 0.0 {
        *below = true;
        *bubble -= time.delta_secs();
        if *bubble < 0.0 {
            *bubble = 0.16;
            fx.puff(Puff::Steam, player.at, 0.0, 2);
        }
        return;
    }
    if !std::mem::take(&mut *below) || !player.swimming {
        return;
    }
    fx.sounds.play_at("splash", 0.6, 1.2);
    fx.puff(Puff::Water, player.at, 3.0, 14);
    let answer = play.dive(player.at.into());
    fx.say(player.at + Vec2::Y * 14.0, answer.text);
    if answer.coins > 0 {
        fx.text(player.at, format!("+{} coins", answer.coins), GOLD);
    }
    if let Some(find) = answer.find {
        fx.icon(player.at, find.id());
        if play.has_pocket(find) {
            play.pockets.push(find);
        } else {
            pack.stow(&mut play, find);
        }
    }
}
