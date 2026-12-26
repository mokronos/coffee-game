//! Shows everything that lies around: how it flies, floats, smokes and burns. The rules are in the sim.

use bevy::{platform::collections::HashMap, prelude::*, sprite::Anchor};
use coffee_text::tr;
use coffee_sim::{
    material::Material,
    matter::{Change, Land, Loose},
    pastimes::Thing,
};

use crate::{
    Mode, Play,
    anim::{Animation, Sheets},
    fx::{Fx, Puff, Scenery},
    player::Player,
    light::Lamp,
    save::Opened,
    sound::Loops,
    together::{Happened, Happening, Party, governs, is_alive},
    world::{Map, nearness, place},
};

const GOLD: Color = Color::srgb(1.0, 0.9, 0.54);
const FLIGHT: f32 = 0.34;
/// Nothing further away than this makes smoke.
const SIGHT: f32 = 330.0;

/// Things that were thrown and have not landed yet: from where, and for how long.
#[derive(Resource, Default)]
pub struct Airborne(HashMap<u32, (Vec2, f32)>);

impl Airborne {
    pub fn throw(&mut self, id: u32, from: Vec2) {
        self.0.insert(id, (from, 0.0));
    }
}

struct Shown {
    entity: Entity,
    what: Material,
    flames: Option<Entity>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Airborne>().add_observer(|_: On<Opened>, mut airborne: ResMut<Airborne>| airborne.0.clear()).add_systems(OnEnter(Mode::World), |map: Res<Map>, party: Res<Party>, mut play: ResMut<Play>| {
        if party.is_visiting() {
            return;
        }
        let fires: Vec<_> = map.things.iter().filter(|t| t.thing == Thing::Campfire).map(|t| t.at.into()).collect();
        play.build_fires(&fires);
    });
    app.add_systems(Update, (stir.run_if(governs), listen, (fly, change, smoke).run_if(is_alive), show, campfires).chain());
}

fn fly(time: Res<Time>, map: Res<Map>, play: Res<Play>, mut airborne: ResMut<Airborne>, mut fx: Scenery) {
    airborne.0.retain(|id, (_, t)| {
        *t += time.delta_secs() / FLIGHT;
        if *t < 1.0 {
            return true;
        }
        if let Some(thing) = play.loose.iter().find(|l| l.id == *id) {
            let at = Vec2::new(thing.x, thing.y);
            if map.grid.is_water(at.into(), 1.0) {
                fx.sounds.play_at("splash", 0.45, 1.3);
                fx.puff(Puff::Water, at, 2.0, 12);
            } else {
                fx.sounds.play_at("place", 0.5, if thing.what.is_small() { 1.6 } else { 1.1 });
                fx.puff(Puff::Dust, at, 1.0, 4);
            }
        }
        false
    });
}

fn stir(time: Res<Time>, map: Res<Map>, mode: Res<State<Mode>>, mut play: ResMut<Play>, mut party: ResMut<Party>, mut happened: MessageWriter<Happened>) {
    let news = play.bypass_change_detection().stir(time.delta_secs(), &Land { grid: &map.grid, river: &map.river });
    if **mode == Mode::World || !news.is_empty() {
        play.set_changed();
    }
    if !news.is_empty() {
        let changed = Happening::Changed(news.into_iter().map(|(thing, change)| (thing.id, (thing.x, thing.y), change)).collect());
        party.tell(changed.clone());
        happened.write(Happened(party.seat(), changed));
    }
}

/// What others have thrown.
fn listen(mut happened: MessageReader<Happened>, mut airborne: ResMut<Airborne>) {
    for Happened(_, happening) in happened.read() {
        if let Happening::Thrown { id, from } = happening {
            airborne.throw(*id, Vec2::from(*from));
        }
    }
}

fn change(mut happened: MessageReader<Happened>, player: Single<&Player>, airborne: Res<Airborne>, mut fx: Scenery) {
    let changes = happened.read().filter_map(|Happened(_, what)| if let Happening::Changed(changes) = what { Some(changes) } else { None });
    for &(id, at, change) in changes.flatten() {
        let at = Vec2::from(at);
        let near = nearness(at, player.at, 300.0);
        match change {
            Change::CaughtFire => {
                fx.sounds.play_at("kiln_light", near, 1.2);
                fx.puff(Puff::Ember, at, 6.0, 14);
            }
            Change::BurnedDown => {
                fx.sounds.play_at("rustle", 0.5 * near, 0.7);
                fx.puff(Puff::Smoke, at, 4.0, 5);
            }
            Change::Baked => {
                fx.sounds.play_at("glint", near, 0.8);
                fx.text(at, tr!("a-brick"), GOLD);
            }
            Change::WentOut => {
                fx.sounds.play_at("quench", 0.7 * near, 1.2);
                fx.puff(Puff::Steam, at, 6.0, 10);
            }
            Change::Sank => {
                for _ in 0..3 {
                    fx.puff(Puff::Steam, at, 0.0, 2);
                }
            }
            Change::FedTheFire if !airborne.0.contains_key(&id) => {
                fx.sounds.play_at("kiln_light", 0.8 * near, 1.0);
                fx.puff(Puff::Ember, at, 12.0, 22);
            }
            Change::FedTheFire => {}
        }
    }
}

fn smoke(time: Res<Time>, play: Res<Play>, player: Single<&Player>, mut loops: ResMut<Loops>, mut smoke: Local<f32>, mut fx: Scenery) {
    let fires = play.loose.iter().filter(|l| l.burning).map(|l| Vec2::new(l.x, l.y)).chain(play.fires.iter().filter(|f| f.lit).map(|f| Vec2::new(f.x, f.y)));
    let loud = fires.map(|at| nearness(at, player.at, 170.0)).fold(0.0, f32::max);
    if loud > 0.02 {
        loops.want("roast_fire", 0.5 * loud);
    }
    *smoke -= time.delta_secs();
    if *smoke > 0.0 {
        return;
    }
    *smoke = 0.28;
    for thing in play.loose.iter().filter(|l| l.is_smoking()) {
        let at = Vec2::new(thing.x, thing.y);
        if at.distance(player.at) < SIGHT {
            fx.puff(Puff::Smoke, at, if thing.burning { 16.0 } else { 6.0 }, 1);
            if thing.burning {
                fx.puff(Puff::Ember, at, 8.0, 1);
            }
        }
    }
}

fn tint(thing: &Loose) -> Color {
    let black = if thing.what.burns().is_some() { 0.75 * thing.done } else { 0.25 * thing.done };
    let hot = ((thing.heat - 90.0) / 400.0).clamp(0.0, 1.0);
    let wet = 0.22 * thing.wet;
    let light = 1.0 - black;
    match thing.sunk {
        true => Color::srgba(0.4, 0.66, 0.85, 0.5),
        false => Color::srgb(light * (1.0 - wet) + 0.35 * hot, light * (1.0 - wet), light * (1.0 - 0.3 * hot)),
    }
}

/// One picture for each thing, wherever it is by now.
fn show(
    mut commands: Commands,
    time: Res<Time>,
    play: Res<Play>,
    map: Res<Map>,
    sheets: Res<Sheets>,
    airborne: Res<Airborne>,
    mut shown: Local<HashMap<u32, Shown>>,
    mut sprites: Query<(&mut Transform, &mut Sprite)>,
) {
    let mut left = std::mem::take(&mut *shown);
    for thing in play.loose.iter().filter(|l| l.id > 0) {
        let old = left.remove(&thing.id).filter(|old| {
            let same = old.what == thing.what;
            if !same {
                commands.entity(old.entity).despawn();
            }
            same
        });
        let mut now = old.unwrap_or_else(|| {
            let sprite = sheets.tagged("pack_things", thing.what.id());
            let transform = Transform::from_translation(place(Vec2::new(thing.x, thing.y)));
            Shown { entity: commands.spawn((sprite, Anchor(Vec2::new(0.0, -0.25)), transform)).id(), what: thing.what, flames: None }
        });
        if thing.burning && now.flames.is_none() {
            let flames = commands.spawn((sheets.looping_from("flare", "burn", thing.id as f32 * 0.13), Transform::from_xyz(0.0, -2.0, 0.02))).id();
            commands.entity(now.entity).add_child(flames).insert(Lamp { radius: 46.0, height: 10.0 });
            now.flames = Some(flames);
        } else if !thing.burning
            && let Some(flames) = now.flames.take()
        {
            commands.entity(flames).despawn();
            commands.entity(now.entity).remove::<Lamp>();
        }
        if let Ok((mut transform, mut sprite)) = sprites.get_mut(now.entity) {
            let at = Vec2::new(thing.x, thing.y);
            let mut to = place(at);
            let mut turn = 0.0;
            if let Some(&(from, t)) = airborne.0.get(&thing.id) {
                let way = from.lerp(at, t.min(1.0));
                to = place(way) + Vec3::new(0.0, 12.0 * (1.0 - t) + 70.0 * t * (1.0 - t), 0.5);
                turn = (1.0 - t) * 5.0 * (from.x - at.x).signum();
            } else if thing.sunk {
                to.z = 0.6;
            } else if thing.wet >= 1.0 && map.grid.is_water(at.into(), 1.0) {
                let t = time.elapsed_secs() * 2.0 + thing.id as f32;
                to += Vec3::new(0.0, 1.2 * t.sin() - 2.0, 0.0);
                turn = 0.12 * (0.7 * t).sin() + thing.id as f32 * 1.7;
            }
            let rotation = Quat::from_rotation_z(turn);
            if transform.translation != to || transform.rotation != rotation {
                transform.translation = to;
                transform.rotation = rotation;
            }
            let color = tint(thing);
            if sprite.color != color {
                sprite.color = color;
            }
        }
        shown.insert(thing.id, now);
    }
    left.into_values().for_each(|old| commands.entity(old.entity).despawn());
}

/// Campfires burn, or lie there cold and black.
fn campfires(mut commands: Commands, play: Res<Play>, map: Res<Map>, mut fires: Query<(&mut Animation, Has<Lamp>)>) {
    for placed in map.things.iter().filter(|t| t.thing == Thing::Campfire) {
        let lit = play.fire_at(placed.at.into()).is_none_or(|i| play.fires[i].lit);
        let Ok((mut animation, shines)) = fires.get_mut(placed.entity) else { continue };
        if lit != shines {
            let mut fire = commands.entity(placed.entity);
            if lit { fire.insert(Lamp { radius: 80.0, height: 14.0 }) } else { fire.remove::<Lamp>() };
        }
        if (animation.tag() == "fire") != lit {
            animation.play(if lit { "fire" } else { "cold" });
        }
    }
}

/// What can be done with a campfire, and whether it is only for fun.
pub fn verb(play: &Play, fire: usize) -> (&'static str, bool) {
    match (play.fires[fire].lit, play.firewood().is_some()) {
        (true, true) => (tr!("fire-add"), false),
        (true, false) => (tr!("fire-warm"), true),
        (false, _) if play.has_leftovers(fire) => (tr!("fire-rake"), false),
        (false, true) => (tr!("fire-light"), false),
        (false, false) => (tr!("fire-needs-wood"), true),
    }
}

/// Feeds a campfire, lights it, or rakes it out. False if there is nothing to do but look at it.
pub fn tend(fx: &mut Fx, play: &mut Play, fire: usize, at: Vec2) -> bool {
    if !play.fires[fire].lit && play.has_leftovers(fire) {
        play.rake_out(fire);
        fx.sounds.play("rake");
        fx.puff(Puff::Smoke, at, 4.0, 6);
        return true;
    }
    let fed = play.feed_fire(fire);
    if fed {
        fx.sounds.play("kiln_light");
        fx.puff(Puff::Ember, at, 12.0, 24);
    }
    fed
}

pub fn stamp(fx: &mut Fx, play: &mut Play, id: u32, at: Vec2) {
    let Some(left) = play.stamp_out(id) else { return };
    fx.sounds.play_at("quench", 0.6, 1.3);
    fx.sounds.play("step_dirt");
    fx.puff(Puff::Smoke, at, 4.0, 8);
    fx.puff(Puff::Ember, at, 3.0, 8);
    fx.text(at, if left == Material::Charcoal { tr!("charcoal") } else { tr!("scorched") }, GOLD);
}
