use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::{farm::RIPE, map::Grid};
use serde::Deserialize;

use crate::{
    Play,
    anim::{Animation, Sheets},
    player::Player,
};

#[derive(Deserialize)]
struct WorldFile<'a> {
    width: f32,
    height: f32,
    cell: f32,
    #[serde(borrow)]
    walls: Vec<&'a str>,
    #[serde(borrow)]
    props: Vec<Prop<'a>>,
    spots: Vec<Spot>,
    lights: Vec<(f32, f32, f32)>,
}

#[derive(Deserialize)]
struct Prop<'a> {
    sheet: &'a str,
    tag: Option<&'a str>,
    frame: Option<usize>,
    x: f32,
    y: f32,
    /// Draw as if it stood here instead.
    sort: Option<f32>,
    #[serde(default)]
    flat: bool,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpotKind {
    Home,
    Roast,
    Brew,
    Sign,
    Queue,
    Seat,
    Plot,
    Well,
    Bed,
    Wash,
    Market,
    Entrance,
    Vendor,
    Wild,
    Cat,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Spot {
    pub kind: SpotKind,
    pub index: usize,
    x: f32,
    y: f32,
    stand_x: f32,
    stand_y: f32,
}

impl Spot {
    pub fn at(&self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }

    pub fn stand(&self) -> Vec2 {
        Vec2::new(self.stand_x, self.stand_y)
    }
}

/// The valley. All coordinates are map pixels with y pointing down.
#[derive(Resource)]
pub struct Map {
    pub size: Vec2,
    pub grid: Grid,
    pub spots: Vec<Spot>,
    pub lights: Vec<(f32, f32, f32)>,
}

impl Map {
    pub fn spot(&self, kind: SpotKind, index: usize) -> &Spot {
        self.spots.iter().find(|s| s.kind == kind && s.index == index).expect("the map has this spot")
    }

    pub fn path(&self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        let path = self.grid.path(from.into(), to.into()).unwrap_or_else(|| vec![to.into()]);
        path.into_iter().map(Vec2::from).collect()
    }
}

/// A machine that is worked in close-up.
#[derive(Component, PartialEq, Eq, Clone, Copy)]
pub enum Station {
    Mill,
    Roaster,
    Grinder,
    Espresso,
}

/// Things whose look follows the game state.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Shows {
    Soil(usize),
    Bush(usize),
    Bed(usize),
    Wild(usize),
    Sign,
}

#[derive(Component)]
struct Canopy {
    at: Vec2,
    height: f32,
}

pub const GLOW_LAYER: f32 = 600.0;
pub const BUBBLE_LAYER: f32 = 400.0;

/// Stands something on the map; what is further south is drawn in front.
pub fn place(at: Vec2) -> Vec3 {
    Vec3::new(at.x, -at.y, 1.0 + at.y * 0.1)
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, (show_state, thin_canopies));
}

fn build(mut commands: Commands, assets: Res<AssetServer>, sheets: Res<Sheets>) {
    let world: WorldFile<'static> = serde_json::from_str(include_str!("../assets/world.json")).expect("the generated map is valid");
    commands.spawn((Sprite::from_image(assets.load("ground.png")), Anchor::TOP_LEFT, Transform::default()));

    let mut counts = [0; 3];
    let mut next = |kind: usize| {
        counts[kind] += 1;
        counts[kind] - 1
    };
    for (i, prop) in world.props.iter().enumerate() {
        let at = Vec2::new(prop.x, prop.y);
        let mut transform = Transform::from_translation(place(at));
        if prop.flat {
            transform.translation.z = 0.5;
        } else if let Some(sort) = prop.sort {
            transform.translation.z = place(Vec2::Y * sort).z;
        }
        let mut entity = match prop.tag {
            Some(tag) => commands.spawn((sheets.looping_from(prop.sheet, tag, i as f32 * 0.37), transform)),
            None => commands.spawn((sheets.still(prop.sheet, prop.frame.unwrap_or(0)), Anchor::BOTTOM_CENTER, transform)),
        };
        match prop.sheet {
            "plot" => {
                let plot = next(0);
                entity.insert(Shows::Soil(plot));
                commands.spawn((
                    Shows::Bush(plot),
                    sheets.looping_from("coffee_plant", "sway", plot as f32 * 0.3),
                    Transform::from_translation(place(at - Vec2::Y * 8.0)),
                    Visibility::Hidden,
                ));
            }
            "drying_bed" => _ = entity.insert(Shows::Bed(next(1))),
            "wild_coffee" => _ = entity.insert(Shows::Wild(next(2))),
            "chalkboard" => _ = entity.insert(Shows::Sign),
            "water_mill" => _ = entity.insert(Station::Mill),
            "roaster" => _ = entity.insert(Station::Roaster),
            "grinder" => _ = entity.insert(Station::Grinder),
            "espresso_machine" => _ = entity.insert(Station::Espresso),
            "oak" | "birch" | "maple" | "blossom" | "pine" | "parasol" => {
                entity.insert(Canopy { at, height: sheets.size(prop.sheet).y });
            }
            _ => {}
        }
    }
    let vendor = world.spots.iter().find(|s| s.kind == SpotKind::Vendor).expect("the map has a vendor");
    commands.spawn((sheets.looping("basil", "idle"), Transform::from_translation(place(vendor.at()))));

    commands.insert_resource(Map {
        size: Vec2::new(world.width, world.height),
        grid: Grid::new(&world.walls, world.cell),
        spots: world.spots,
        lights: world.lights,
    });
}

fn show_state(play: Res<Play>, mut things: Query<(&Shows, &mut Sprite, &mut Visibility, Option<&mut Animation>)>) {
    for (shows, mut sprite, mut visibility, animation) in &mut things {
        let mut visible = true;
        let mut frame = None;
        match *shows {
            Shows::Soil(i) => {
                visible = i < play.plots.len();
                frame = play.plots.get(i).map(|p| p.watered as usize);
            }
            Shows::Bush(i) => {
                let bush = play.plots.get(i).and_then(|p| p.bush);
                visible = bush.is_some();
                if let (Some(bush), Some(mut animation)) = (bush, animation) {
                    if bush.growth >= RIPE {
                        animation.play("sway");
                    } else {
                        animation.hold("grow", bush.growth as usize);
                    }
                }
            }
            Shows::Bed(i) => {
                visible = i < play.beds.len();
                frame = play.beds.get(i).map(|bed| match bed.dryness {
                    _ if bed.beans.is_none() => 0,
                    d if d < 0.45 => 1,
                    d if d < 1.0 => 2,
                    _ => 3,
                });
            }
            Shows::Wild(i) => frame = Some((play.wild[i] > 0) as usize),
            Shows::Sign => frame = Some(play.open as usize),
        }
        visibility.set_if_neq(if visible { Visibility::Inherited } else { Visibility::Hidden });
        if let (Some(frame), Some(atlas)) = (frame, &mut sprite.texture_atlas)
            && atlas.index != frame
        {
            atlas.index = frame;
        }
    }
}

/// Trees turn see-through while the player is behind them.
fn thin_canopies(time: Res<Time>, player: Single<&Player>, mut trees: Query<(&Canopy, &mut Sprite)>) {
    for (tree, mut sprite) in &mut trees {
        let offset = tree.at - player.at;
        let hidden = offset.x.abs() < 30.0 && offset.y > 2.0 && offset.y < tree.height + 6.0;
        let alpha = sprite.color.alpha();
        let target = if hidden { 0.45 } else { 1.0 };
        if (alpha - target).abs() > 0.005 {
            sprite.color.set_alpha(alpha + (target - alpha) * (time.delta_secs() * 9.0).min(1.0));
        }
    }
}
