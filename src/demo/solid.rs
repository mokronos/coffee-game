//! Runs into one of everything that stands in the valley, from all four sides.

use std::collections::BTreeMap;

use bevy::prelude::*;
use coffee_sim::{decor, game::Upgrade};

use super::{Step, act, after_start, hour, key, put, shot, wait};
use crate::{
    Play,
    controls::Control,
    player::{BODY, Player},
    world::Map as Valley,
};

const SIDES: [(Control, Vec2); 4] = [(Control::Right, Vec2::X), (Control::Left, Vec2::NEG_X), (Control::Down, Vec2::Y), (Control::Up, Vec2::NEG_Y)];
/// Every frame covers this much more ground than in the game, which makes it easier to slip through.
const HASTE: f32 = 5.0;
const RUN_UP: f32 = 12.0;

#[derive(Resource, Default)]
struct Tally {
    walks: usize,
    wrong: usize,
}

fn is_free(map: &Valley, at: Vec2) -> bool {
    !map.grid.blocks_swimmer(at.into(), BODY.0, BODY.1)
}

/// A point inside the foot of what stands here.
fn middle(map: &Valley, at: Vec2) -> Option<Vec2> {
    let points = (0..=56).step_by(4).flat_map(|dx| [dx as f32, -dx as f32]).flat_map(|dx| [-2.0, -3.0].map(|dy| at + Vec2::new(dx, dy)));
    points.into_iter().find(|p| map.grid.blocks_swimmer((*p).into(), 0.0, 0.0))
}

/// The last free place in front of it for somebody who walks this way.
fn edge(map: &Valley, middle: Vec2, way: Vec2) -> Option<Vec2> {
    (2..70).map(|d| middle - way * d as f32).find(|p| is_free(map, *p))
}

fn start(map: &Valley, at: Vec2, way: Vec2) -> Option<Vec2> {
    let edge = edge(map, middle(map, at)?, way)?;
    (0..=RUN_UP as i32).all(|d| is_free(map, edge - way * d as f32)).then(|| edge - way * RUN_UP)
}

/// Runs against the first one that can be reached from this side.
fn bump(name: String, places: Vec<Vec2>, (code, way): (Control, Vec2)) -> Step {
    let mut run: Option<(Vec2, Vec2, usize)> = None;
    Box::new(move |world, t| {
        let map = world.resource::<Valley>();
        let Some((from, last, still)) = &mut run else {
            let Some(from) = places.iter().find_map(|at| start(map, *at, way)) else { return true };
            let wet = map.grid.depth(from.into()) > 0.0 && !map.grid.is_below_bridge(from.into());
            put(world, from);
            let mut player = world.query::<&mut Player>().single_mut(world).expect("there is a player");
            (player.in_water, player.velocity) = (wet, Vec2::ZERO);
            key(world, Control::Sprint, true);
            key(world, code, true);
            run = Some((from, from, 0));
            return false;
        };
        let at = world.query::<&Player>().single(world).expect("there is a player").at;
        let map = world.resource::<Valley>();
        let inside = !is_free(map, at);
        *still = if at.distance(*last) < 0.2 { *still + 1 } else { 0 };
        *last = at;
        let over = inside || *still > 2 || (at - *from).dot(way) > 60.0 || t > 0.6;
        if !over {
            return false;
        }
        let short = at.distance(*from) < RUN_UP - 4.0;
        key(world, code, false);
        key(world, Control::Sprint, false);
        let mut tally = world.resource_mut::<Tally>();
        tally.walks += 1;
        if inside || short {
            tally.wrong += 1;
            error!("demo check FAILED: {} {name} at {at} walking {code:?}", if inside { "inside" } else { "stopped before" });
        }
        true
    })
}

/// Everything that can be walked around, with all the places where it stands.
fn things() -> BTreeMap<String, Vec<Vec2>> {
    let world: serde_json::Value = serde_json::from_str(include_str!("../../assets/world.json")).expect("the generated map is valid");
    let mut things: BTreeMap<String, Vec<Vec2>> = BTreeMap::new();
    for prop in world["props"].as_array().expect("the map has props") {
        let number = |name: &str| prop[name].as_f64().unwrap_or(0.0) as f32;
        let name = format!("{} {}", prop["sheet"].as_str().unwrap_or_default(), number("frame"));
        things.entry(name).or_default().push(Vec2::new(number("x"), number("y")));
    }
    for piece in decor::starting().iter().filter(|p| !p.kind.is_flat()) {
        things.entry(format!("{:?}", piece.kind)).or_default().push(Vec2::new(piece.x as f32, piece.y as f32));
    }
    things
}

/// Stands as close as possible to one of them.
fn beside(sheet: &'static str, n: usize, way: Vec2, name: &'static str) -> Vec<Step> {
    let places = things().remove(sheet).unwrap_or_default();
    let stand = act(move |world| {
        let map = world.resource::<Valley>();
        let at = places.iter().filter(|at| start(map, **at, way).is_some()).nth(n).and_then(|at| edge(map, middle(map, *at)?, way));
        put(world, at.unwrap_or_else(|| panic!("no room beside a {sheet}")));
    });
    vec![stand, wait(0.9), shot(name)]
}

/// One half of the things each, so that both can be played at the same time.
pub fn scene(half: usize) -> Vec<Step> {
    let mut steps = vec![
        act(|world| {
            let mut play = world.resource_mut::<Play>();
            play.upgrades.extend(Upgrade::ALL);
            play.plots.resize(15, Default::default());
            play.beds.resize(3, Default::default());
            world.init_resource::<Tally>();
        }),
        hour(10.0),
        wait(0.3),
        act(|world| world.resource_mut::<Time<Virtual>>().set_relative_speed(HASTE)),
    ];
    for (name, places) in things().into_iter().skip(half).step_by(2) {
        steps.extend(SIDES.map(|side| bump(name.clone(), places.clone(), side)));
    }
    steps.push(act(|world| {
        world.resource_mut::<Time<Virtual>>().set_relative_speed(1.0);
        let tally = world.resource::<Tally>();
        info!("demo {} walks against things, {} went wrong", tally.walks, tally.wrong);
    }));
    steps.push(hour(10.0));
    if half == 0 {
        return after_start(steps);
    }
    let cloth = things()["picnic 0"][0];
    for (x, y, name) in [(-14.0, -12.0, "solid_picnic_on"), (6.0, -31.0, "solid_picnic_behind"), (6.0, -14.0, "solid_picnic_front")] {
        steps.extend([act(move |world| put(world, cloth + Vec2::new(x, y))), wait(0.9), shot(name)]);
    }
    for (sheet, n, way, name) in [
        ("bush 0", 100, Vec2::Y, "solid_bush"), ("boulder 1", 3, Vec2::Y, "solid_boulder_north"), ("boulder 1", 3, Vec2::X, "solid_boulder_west"), ("giant_log 0", 0, Vec2::Y, "solid_giant_log"),
        ("cart 0", 0, Vec2::NEG_X, "solid_cart"), ("hollow_oak 0", 0, Vec2::X, "solid_hollow_oak"), ("ore_rock 0", 1, Vec2::X, "solid_ore"), ("well 0", 0, Vec2::Y, "solid_well"),
        ("Chair", 2, Vec2::Y, "solid_chair"), ("campfire 0", 0, Vec2::X, "solid_campfire"), ("laundry 0", 0, Vec2::Y, "solid_laundry"), ("windpump 0", 0, Vec2::NEG_X, "solid_windpump"),
    ] {
        steps.extend(beside(sheet, n, way, name));
    }
    after_start(steps)
}
