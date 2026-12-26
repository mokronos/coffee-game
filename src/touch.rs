//! Everything that stands around in the valley and can be sat on, leaned against, shaken or poked, and the river.

use bevy::{platform::collections::HashMap, prelude::*};
use coffee_text::{self as text, tr};
use coffee_sim::{
    beans::Variety,
    material::Material,
    pastimes::{Around, Feeling, Pull, Thing, Way},
    stash::Barrel,
};

use crate::{
    HOUR_SECONDS, Mode, Play,
    anim::Animation,
    bag::Backpack,
    fx::{Fx, Puff, Scenery},
    guests::Guest,
    interact::{Action, Offer},
    player::{Player, Rest},
    light::Lamp,
    save::Opened,
    sky::Critter,
    together::{Happened, Happening},
    talk::{Face, Talk},
    ui::{bean_icon, seed_icon},
    weather::Air,
    world::{Map, SpotKind, nearness},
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
pub struct PutOut(HashMap<usize, (Entity, Lamp)>);

/// The oak with the player on its swing.
#[derive(Resource)]
struct Swinging(Entity, f32);

pub fn plugin(app: &mut App) {
    app.init_resource::<PutOut>().add_observer(relight).add_systems(Update, watch).add_systems(Update, (swing, feel, surface).run_if(in_state(Mode::World)));
}

fn distance(placed: &Placed, from: Vec2) -> f32 {
    let half = placed.thing.half();
    let foot = Rect::new(placed.at.x - half, placed.at.y - 8.0, placed.at.x + half, placed.at.y);
    from.distance(from.clamp(foot.min, foot.max))
}

/// What can be done here just for fun, if there is nothing else to do.
pub fn offer(map: &Map, play: &Play, player: &Player, ahead: Vec2, guests: &Query<(Entity, &Guest)>, critters: &Query<(Entity, &Critter)>) -> Option<Offer> {
    let quiet = |action, label: &str, at, height| Some(Offer { action: Some(action), label: label.into(), at, height, quiet: true, hint: None });
    if player.swimming {
        return quiet(Action::Dive, tr!("verb-dive"), player.at, 34.0);
    }
    let animal = critters.iter().filter(|(_, c)| c.is_tame()).map(|(e, c)| (e, c.at, c.at.distance(player.at))).filter(|(.., far)| *far < 20.0).min_by(|a, b| a.2.total_cmp(&b.2));
    if let Some((entity, at, _)) = animal {
        return quiet(Action::Stroke(entity), tr!("verb-pet"), at, 28.0);
    }
    let seat = map.seats.iter().enumerate().find(|(_, seat)| seat.distance(player.at) < 15.0 && guests.iter().all(|(_, g)| g.at.distance(**seat) > 12.0));
    if let Some((i, seat)) = seat {
        return quiet(Action::Chair(i), tr!("verb-sit"), *seat, 38.0);
    }
    let far = |placed: &Placed| distance(placed, player.at).min(distance(placed, ahead));
    let near = map.things.iter().enumerate().filter(|(_, t)| t.thing != Thing::Campfire).map(|(i, t)| (i, t, far(t))).filter(|(i, t, far)| *far < REACH && is_of_use(play, *i, t)).min_by(|a, b| a.2.total_cmp(&b.2));
    if let Some((i, placed, _)) = near {
        if let Some((action, label)) = stash(play, i, placed) {
            return Some(Offer { action: Some(action), label: label.into(), at: placed.at, height: 40.0, quiet: !play.is_new_to(&action.habit()) && !matches!(action, Action::Open(_) | Action::Uncask(_)), hint: None });
        }
        let height = match placed.thing.way() {
            Way::Sit(height) | Way::Doze(height) => height + 22.0,
            Way::Lean | Way::Swing => 48.0,
            Way::Touch => 42.0,
        };
        // Long things are used where one stands.
        let half = placed.thing.half() - 6.0;
        let x = if half > 12.0 { player.at.x.clamp(placed.at.x - half, placed.at.x + half) } else { placed.at.x };
        return quiet(Action::Touch(i, placed.thing), placed.thing.verb(), Vec2::new(x, placed.at.y), height);
    }
    None
}

/// Nothing is offered that gives nothing but words.
fn is_of_use(play: &Play, i: usize, placed: &Placed) -> bool {
    match placed.thing {
        Thing::AxeStump => play.has_axe(placed.at.into()),
        thing => stash(play, i, placed).is_some() || play.is_good_for_something(i, thing),
    }
}

/// What crates, sacks and barrels are for.
fn stash(play: &Play, i: usize, placed: &Placed) -> Option<(Action, &'static str)> {
    let at = placed.at.into();
    match placed.thing {
        Thing::Crate if play.is_full(at) => Some((Action::Open(i), tr!("verb-open"))),
        Thing::Sack if play.is_full(at) => Some((Action::Open(i), tr!("verb-search"))),
        Thing::Crate if play.spare().is_some() && !play.is_thanked(at) => Some((Action::Leave(i), tr!("verb-leave"))),
        Thing::Barrel => match play.barrel(at) {
            Barrel::Ready => Some((Action::Uncask(i), tr!("verb-uncask"))),
            Barrel::Empty if play.beans_for_barrel().is_some() => Some((Action::Cask(i), tr!("verb-cask"))),
            _ => None,
        },
        Thing::AxeStump => Some((Action::Pull(i), tr!("verb-pull"))),
        _ => None,
    }
}

/// Takes out what is in a crate or a sack. What was at the very bottom gets a page of its own.
pub fn open(fx: &mut Fx, play: &mut Play, map: &Map, i: usize) -> Option<Talk> {
    let Placed { thing, at, entity, .. } = map.things[i];
    let loot = play.open_stash(thing, at.into(), map.area(at).map_or("", |area| area.name))?;
    fx.sounds.play(if thing == Thing::Sack { "spread" } else { "kiln_open" });
    fx.squash(entity);
    fx.puff(Puff::Dust, at, 8.0, 12);
    let mut found: Vec<(String, u32)> = loot.materials.iter().map(|&(m, n)| (m.id().into(), n)).collect();
    found.extend(loot.seed.map(|v| (seed_icon(v), 1)));
    found.extend((loot.milk > 0).then(|| ("milk".into(), loot.milk)));
    found.extend((loot.coins > 0).then(|| ("coin".into(), loot.coins)));
    found.into_iter().for_each(|(icon, amount)| fx.gain(at, &icon, amount));
    loot.materials.into_iter().for_each(|(material, amount)| play.find(material, amount, (at + Vec2::Y * 8.0).into()));
    let keepsake = loot.keepsake?;
    fx.sounds.play("discover");
    Some(Talk { face: Face::Thing("letter".into()), name: keepsake.name().into(), role: tr!("keepsake-found").into(), hearts: None, page: None, text: keepsake.about().into() })
}

pub fn leave(fx: &mut Fx, play: &mut Play, placed: &Placed) {
    let Some(what) = play.leave_in_stash(placed.at.into()) else { return };
    fx.sounds.play("place");
    fx.squash(placed.entity);
    fx.icon(placed.at, what.id());
    fx.say(placed.at - Vec2::Y * 4.0, &tr!("left-in-crate", what = what.name()));
}

pub fn cask(fx: &mut Fx, play: &mut Play, placed: &Placed) {
    let at = placed.at;
    match play.barrel(at.into()) {
        Barrel::Ready => {
            let Some(beans) = play.empty_barrel(at.into()) else { return };
            fx.sounds.play("pickup");
            fx.gain(at, &bean_icon(&beans), beans.amount);
        }
        _ => {
            let Some(beans) = play.fill_barrel(at.into()) else { return };
            fx.sounds.play("spread");
            fx.say(at - Vec2::Y * 4.0, &tr!("barrel-filled", amount = beans.amount));
        }
    }
    fx.squash(placed.entity);
    fx.puff(Puff::Bean, at, 20.0, 18);
}

/// Says a line that has not been heard yet.
pub fn say_once(fx: &mut Fx, play: &mut Play, at: Vec2, key: &str, line: &str) {
    if !line.is_empty() && !play.knows(key) {
        play.learn(key);
        fx.say(at, line);
    }
}

/// Tells in words what an icon stands for, the first time it shows up.
pub fn remember(fx: &mut Fx, play: &mut Play, what: &str, icon: &str, words: &str) {
    let known = format!("sign {what}");
    let first = !play.knows(&known);
    play.learn(&known);
    fx.news.note(icon, if first { words } else { "" });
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
        say_once(fx, play, placed.at - Vec2::Y * 4.0, &answer.key, answer.text);
    }
    if let Some(boon) = answer.boon {
        remember(fx, play, boon.icon(), boon.icon(), &tr!("boon-lasts", what = boon.about()));
    }
    if answer.coins < 0 {
        fx.icon(player.at, "coin");
    }
    if answer.coins > 0 {
        fx.sounds.play("coin");
        fx.gain(player.at, "coin", answer.coins);
    }
    if answer.seed {
        fx.sounds.play("pickup");
        fx.gain(player.at, &seed_icon(Variety::Valley), 1);
    }
    if let Some(find) = answer.find {
        fx.sounds.play("pickup");
        fx.gain(player.at, find.id(), 1);
        play.find(find, 1, player.at.into());
    }
}

/// Pulls at the axe in a stump.
pub fn pull(fx: &mut Fx, play: &mut Play, placed: &Placed) {
    let at = placed.at;
    fx.sounds.play("tree_creak");
    fx.squash(placed.entity);
    fx.puff(Puff::Sweat, at + Vec2::Y * 8.0, 22.0, 4);
    match play.pull_axe(at.into()) {
        Pull::Stuck(buds, wanted) => {
            fx.shake.0 = fx.shake.0.max(0.15);
            fx.say(at - Vec2::Y * 4.0, &tr!("axe-stuck", buds = buds, wanted = wanted));
        }
        Pull::Out => {
            fx.sounds.play("discover");
            fx.shake.0 = 0.4;
            fx.puff(Puff::Chip, at, 16.0, 24);
            fx.puff(Puff::Spark, at, 24.0, 16);
            fx.say(at - Vec2::Y * 4.0, tr!("axe-out"));
            for (n, (what, amount)) in [(Material::Iron, 3), (Material::Ironbark, 1)].into_iter().enumerate() {
                let at = at + Vec2::new(n as f32 * 36.0 - 18.0, 10.0);
                fx.gain(at, what.id(), amount);
                play.find(what, amount, at.into());
            }
        }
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
        Thing::Woodpile | Thing::Coop | Thing::Birdhouse => fx.sounds.play_at("place", 0.7, 1.2),
        Thing::Mailbox => fx.sounds.play("lever"),
        Thing::Laundry => fx.sounds.play("spread"),
        Thing::Mushrooms => {
            fx.sounds.play("pop");
            fx.puff(Puff::Steam, at, 8.0, 12);
        }
        Thing::Beehives => fx.puff(Puff::Spark, at, 26.0, 6),
        Thing::Shrine => fx.sounds.play_at("star3", 0.8, 0.8),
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
        Thing::Sign => {
            let (place, kind) = match placed.tag {
                "field" => (placed.tag, SpotKind::Plot),
                "river" => (placed.tag, SpotKind::Wash),
                "roast" => (placed.tag, SpotKind::Roast),
                "market" => (placed.tag, SpotKind::Market),
                "forest" => (placed.tag, SpotKind::Stones),
                "home" => (placed.tag, SpotKind::Home),
                "clay" => (placed.tag, SpotKind::Wheel),
                "wood" => (placed.tag, SpotKind::Workbench),
                "timber" => (placed.tag, SpotKind::Tree),
                "copper" => (placed.tag, SpotKind::Rock),
                "moor" => (placed.tag, SpotKind::Spring),
                _ => ("cafe", SpotKind::Brew),
            };
            fx.sounds.play("page");
            fx.say(at - Vec2::Y * 4.0, &tr!("sign-says", place = text::name("sign", place), way = text::name("way", Map::bearing(at, map.spot(kind, 0).at()))));
        }
        _ => fx.sounds.play("place"),
    }
}

/// Lights a lantern, or puts it out until somebody lights it again.
fn switch(fx: &mut Scenery, out: &mut PutOut, i: usize, at: Vec2, lamps: &Query<(Entity, &Lamp, &Transform)>) -> bool {
    if let Some((entity, lamp)) = out.0.remove(&i) {
        fx.commands.entity(entity).insert(lamp);
        fx.puff(Puff::Ember, at, 36.0, 6);
        return true;
    }
    let near = lamps.iter().find(|(_, _, t)| (t.translation.x - at.x).abs() < 2.0 && (-2.0..60.0).contains(&(t.translation.y + at.y)));
    if let Some((entity, lamp, _)) = near {
        out.0.insert(i, (entity, *lamp));
        fx.commands.entity(entity).remove::<Lamp>();
        fx.puff(Puff::Smoke, at, 36.0, 3);
    }
    false
}

/// Everybody else left the lanterns burning.
fn relight(_: On<Opened>, mut commands: Commands, map: Res<Map>, mut out: ResMut<PutOut>, mut sprites: Query<&mut Sprite>) {
    for (i, (entity, lamp)) in out.0.drain() {
        commands.entity(entity).insert(lamp);
        if let Ok(mut sprite) = sprites.get_mut(map.things[i].entity) {
            sprite.color = Color::WHITE;
        }
    }
}

/// Others light lanterns too.
fn watch(mut commands: Commands, map: Res<Map>, mut happened: MessageReader<Happened>) {
    for Happened(_, happening) in happened.read() {
        if let Happening::Lantern(i) = happening
            && let Some(lantern) = map.things.get(*i)
        {
            commands.run_system_cached_with(light, (*i, lantern.at));
        }
    }
}

pub fn light(In((i, at)): In<(usize, Vec2)>, map: Res<Map>, mut out: ResMut<PutOut>, lamps: Query<(Entity, &Lamp, &Transform)>, mut sprites: Query<&mut Sprite>, player: Single<&Player>, mut fx: Scenery) {
    let lit = switch(&mut fx, &mut out, i, at, &lamps);
    fx.sounds.play_at("kiln_light", 0.4 * nearness(at, player.at, 260.0).sqrt(), if lit { 1.5 } else { 1.1 });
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
    air: Res<Air>,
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
    let sky = air.sky;
    let around = Around { hour: play.hour, rain: if map.is_dry(player.at) { 0.0 } else { sky.rain }, heat: sky.heat, wind: sky.wind, by_fire: (by_fire || map.is_inside(player.at)) && !player.in_water, in_river: player.swimming, in_spring };
    let before = play.bather.feeling();
    play.bather.feel(time.delta_secs() / HOUR_SECONDS, around);
    if player.sunk > 2.0 {
        play.bather.wet = play.bather.wet.max(0.4);
    }
    let feeling = play.bather.feeling();
    if feeling != before {
        match feeling {
            Feeling::Cold => remember(&mut fx, &mut play, "cold", "windy", tr!("feels-cold")),
            Feeling::Cosy => remember(&mut fx, &mut play, "cosy", "hot", tr!("feels-cosy")),
            Feeling::Fine => {}
        }
        play.get_used_to(match feeling {
            Feeling::Cold => "Cold",
            Feeling::Cosy => "Cosy",
            Feeling::Fine => "Fine",
        });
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
        && sky.rain == 0.0
        && play.bather.is_dripping()
        && let Some(guest) = guests.iter().find(|g| g.at.distance(player.at) < 60.0)
    {
        *remarked = true;
        let line = fx.dice.0.choose(&tr!("dripping").lines().collect::<Vec<_>>());
        fx.say(guest.at - Vec2::Y * 14.0, line);
    }
}

/// Drinks the coffee that was meant for somebody else.
pub fn drink(fx: &mut Fx, play: &mut Play, player: &mut Player) {
    let warm = play.cup.as_ref().is_some_and(|cup| cup.is_steaming());
    if play.drink() {
        fx.sounds.play("sip");
        fx.puff(Puff::Steam, player.at, 26.0, if warm { 6 } else { 0 });
        fx.text(player.at, if warm { tr!("drank-warm") } else { tr!("drank-cold") }, GOLD);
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
    if !std::mem::take(&mut *below) || !player.swimming || player.falls {
        return;
    }
    fx.sounds.play_at("splash", 0.6, 1.2);
    fx.puff(Puff::Water, player.at, 3.0, 14);
    let answer = play.dive(player.at.into());
    say_once(&mut fx, &mut play, player.at + Vec2::Y * 14.0, &answer.key, answer.text);
    if answer.coins > 0 {
        fx.gain(player.at, "coin", answer.coins);
    }
    if let Some(find) = answer.find {
        fx.gain(player.at, find.id(), 1);
        if play.has_pocket(find) {
            play.pockets.push(find);
        } else {
            pack.stow(&mut play, find);
        }
    }
}
