use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::{
    decor::{self, Kind, Piece},
    farm::RIPE,
    game::Upgrade,
    guide::Place,
    map::Grid,
    material::Material,
    pastimes::Thing,
    river::River,
    stash::Barrel,
    weather::Sky,
};
use serde::Deserialize;

use crate::{
    Mode, Play,
    anim::{Animation, Sheets, picture},
    bedtime::{Bed, Cover},
    fx::{Fx, Puff},
    games::Smithing,
    home,
    player::Player,
    light::Lamp,
    sound::{Loops, Mood},
    tools::Tools,
    touch::Placed,
    weather::Air,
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
    /// Where they are seen, their radius, and how high they hang.
    lights: Vec<(f32, f32, f32, f32)>,
    #[serde(borrow)]
    critters: Vec<(&'a str, f32, f32)>,
    #[serde(borrow)]
    areas: Vec<Area<'a>>,
    river: Course,
    fall: [f32; 4],
    /// The inside of the cafe.
    roof: [f32; 4],
    /// The floor of the cottage.
    home: [f32; 4],
}

#[derive(Deserialize)]
struct Course {
    points: Vec<(f32, f32)>,
    half: f32,
    fall: (f32, f32),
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
    /// Only there once this has been bought.
    upgrade: Option<Upgrade>,
    /// Where it then stands in the way.
    #[serde(default)]
    feet: Vec<coffee_sim::map::Rect>,
}

#[derive(Deserialize, Clone, Copy)]
pub struct Area<'a> {
    pub name: &'a str,
    ambience: &'a str,
    rect: [f32; 4],
}

impl Area<'_> {
    pub fn rect(&self) -> Rect {
        let [x0, y0, x1, y1] = self.rect;
        Rect::new(x0, y0, x1, y1)
    }
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpotKind {
    Home,
    Roast,
    Brew,
    Sign,
    Queue,
    Plot,
    Well,
    Bed,
    Wash,
    Market,
    Entrance,
    Vendor,
    Wild,
    Cat,
    Bench,
    Kiln,
    Wheel,
    Workbench,
    Board,
    Stones,
    Forage,
    /// A bush with a recipe page in it.
    Page,
    /// Can be felled.
    Tree,
    /// Can be opened with a pick.
    Rock,
    /// The hot spring.
    Spring,
    Forge,
    /// A chest that takes whatever is in the pack.
    Store,
    WaterBed,
    /// The magic mirror.
    Mirror,
    /// Out of the cottage.
    Way,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Spot {
    pub kind: SpotKind,
    pub index: usize,
    /// What can be found here.
    pub item: Option<Material>,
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
    pub river: River,
    roof: Rect,
    home: Rect,
    pub spots: Vec<Spot>,
    pub areas: Vec<Area<'static>>,
    pub critters: Vec<(&'static str, f32, f32)>,
    /// Everything that can be touched just for fun.
    pub things: Vec<Placed>,
    /// Seats at the tables that stand in the cafe right now.
    pub seats: Vec<Vec2>,
    rows: Vec<&'static str>,
    /// The upper left and the lower right corner of the waterfall.
    pub fall: [Vec2; 2],
    /// What stands in the way once it has been bought.
    bought: Vec<(Shows, coffee_sim::map::Rect)>,
}

impl Map {
    pub fn spot(&self, kind: SpotKind, index: usize) -> &Spot {
        self.spots.iter().find(|s| s.kind == kind && s.index == index).expect("the map has this spot")
    }

    pub fn path(&self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        let path = self.grid.path(from.into(), to.into()).unwrap_or_else(|| vec![to.into()]);
        path.into_iter().map(Vec2::from).collect()
    }

    pub fn area(&self, at: Vec2) -> Option<&Area<'static>> {
        self.areas.iter().find(|a| a.rect().contains(at))
    }

    pub fn place(&self, place: Place) -> Vec2 {
        let (kind, index) = match place {
            Place::Plot(i) => (SpotKind::Plot, i),
            Place::Mill => (SpotKind::Wash, 0),
            Place::Bed(i) => (SpotKind::Bed, i),
            Place::Roaster => (SpotKind::Roast, 0),
            Place::Machine => (SpotKind::Brew, 0),
            Place::Sign => (SpotKind::Sign, 0),
            Place::Market => (SpotKind::Market, 0),
            Place::Forest(i) => (SpotKind::Wild, i),
            Place::Home => (SpotKind::Home, 0),
            Place::Board => (SpotKind::Board, 0),
            Place::Wheel => (SpotKind::Wheel, 0),
            Place::Kiln => (SpotKind::Kiln, 0),
            Place::Workbench => (SpotKind::Workbench, 0),
            Place::Forge => (SpotKind::Forge, 0),
            Place::Stones => (SpotKind::Stones, 0),
        };
        self.spot(kind, index).stand()
    }

    /// The way from one place to another in words.
    pub fn bearing(from: Vec2, to: Vec2) -> &'static str {
        const WINDS: [&str; 8] = ["east", "south-east", "south", "south-west", "west", "north-west", "north", "north-east"];
        let way = to - from;
        WINDS[(way.to_angle() / std::f32::consts::FRAC_PI_4).round().rem_euclid(8.0) as usize]
    }

    /// Where no rain falls.
    pub fn is_dry(&self, at: Vec2) -> bool {
        self.roof.contains(at) || self.is_inside(at)
    }

    /// In the cottage.
    pub fn is_inside(&self, at: Vec2) -> bool {
        self.home.inflate(ROOM).contains(at)
    }

    /// Where somebody is on the picture of the valley.
    pub fn outside(&self, at: Vec2) -> Vec2 {
        if self.is_inside(at) { self.spot(SpotKind::Home, 0).stand() } else { at }
    }

    /// Where the camera looks while it follows somebody, and how much it shows.
    pub fn view(&self, player: &Player) -> (Vec2, f32) {
        if self.is_inside(player.at) { (self.home.center() - Vec2::Y * WALLPAPER / 2.0, ROOM_ZOOM) } else { (player.at + player.velocity * 0.22 - Vec2::Y * 14.0, 1.0) }
    }

    /// The sound of a step here.
    pub fn footstep(&self, at: Vec2) -> &'static str {
        let cell = (at / self.grid.cell).max(Vec2::ZERO).as_uvec2();
        match self.rows.get(cell.y as usize).and_then(|row| row.as_bytes().get(cell.x as usize)) {
            Some(b':') => "step_dirt",
            Some(b'=') => "step_stone",
            Some(b'_' | b'-') => "step_wood",
            _ => "step_grass",
        }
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
    Find(usize, Material),
    Kiln,
    Forge,
    Stone(usize),
    /// A handmade cup on the wall.
    Cup(usize),
    Owned(Upgrade),
    Sprinkler(usize),
    Beetle,
    /// Something pale between the leaves.
    Page(usize),
    /// A tree that can be felled, or its stump.
    Timber(usize),
    Ore(usize),
    /// Rays of the sun between the trees.
    Sunbeam,
    /// A crate, and the picture of what is in it.
    Crate(IVec2, usize),
    Barrel(IVec2),
    AxeStump(IVec2),
}

impl Shows {
    fn is_owned(self, play: &Play) -> bool {
        match self {
            Self::Owned(upgrade) => play.has(upgrade),
            Self::Sprinkler(plot) => play.has(Upgrade::Sprinkler) && plot < play.plots.len(),
            _ => true,
        }
    }
}

/// A piece of the player's furniture, by its place in the list.
#[derive(Component)]
pub struct Furniture;

/// Rustles when somebody brushes past.
#[derive(Component)]
struct Shrub {
    at: Vec2,
    touched: bool,
}

#[derive(Component)]
struct Canopy {
    at: Vec2,
    size: Vec2,
}

pub const GLOW_LAYER: f32 = 600.0;
pub const BUBBLE_LAYER: f32 = 400.0;
pub const FLOOR: f32 = 0.5;
/// Pixels per second in the middle of the river. A quick swimmer still gets upstream, but not away from the waterfall.
const CURRENT: f32 = 40.0;
/// Around the floor of the cottage, how high its back wall is, and how close the camera is.
const ROOM: f32 = 60.0;
const WALLPAPER: f32 = 52.0;
const ROOM_ZOOM: f32 = 0.8;
const COLOR_TAGS: [&str; decor::COLORS] = ["red", "teal", "blue", "gold"];

/// Stands something on the map; what is further south is drawn in front.
pub fn place(at: Vec2) -> Vec3 {
    Vec3::new(at.x, -at.y, 1.0 + at.y * 0.1)
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, build).add_systems(Update, (show_state, thin_canopies, crawl, hum, rustle)).add_systems(Update, furnish.run_if(resource_changed::<Play>));
}

fn build(mut commands: Commands, assets: Res<AssetServer>, sheets: Res<Sheets>) {
    let world: WorldFile<'static> = serde_json::from_str(include_str!("../assets/world.json")).expect("the generated map is valid");
    commands.spawn((Sprite::from_image(picture(&assets, "ground.png")), Anchor::TOP_LEFT, Transform::default()));

    let mut counts = [0; 8];
    let mut next = |kind: usize| {
        counts[kind] += 1;
        counts[kind] - 1
    };
    let (mut things, mut bought) = (Vec::new(), Vec::new());
    for (i, prop) in world.props.iter().enumerate() {
        let at = Vec2::new(prop.x, prop.y);
        let mut transform = Transform::from_translation(place(at));
        if prop.flat {
            transform.translation.z = FLOOR;
        } else if let Some(sort) = prop.sort {
            transform.translation.z = place(Vec2::Y * sort).z;
        }
        let mut entity = match prop.tag {
            Some(tag) => commands.spawn((sheets.looping_from(prop.sheet, tag, i as f32 * 0.37), transform)),
            None => commands.spawn((sheets.still(prop.sheet, prop.frame.unwrap_or(0)), Anchor::BOTTOM_CENTER, transform)),
        };
        if let Some(thing) = Thing::of(prop.sheet) {
            things.push(Placed { thing, at, entity: entity.id(), tag: prop.tag.unwrap_or("") });
        }
        if let Some(upgrade) = prop.upgrade {
            let shows = if prop.sheet == "sprinkler" { Shows::Sprinkler(next(4)) } else { Shows::Owned(upgrade) };
            entity.insert(shows);
            bought.extend(prop.feet.iter().map(|&foot| (shows, foot)));
        }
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
            "wares" => _ = entity.insert(Shows::Cup(next(3))),
            "standing_stone" => _ = entity.insert(Shows::Stone(next(5))),
            "rake_beetle" => _ = entity.insert(Shows::Beetle),
            "kiln" => _ = entity.insert(Shows::Kiln),
            "forge" => _ = entity.insert(Shows::Forge),
            "bush" => _ = entity.insert(Shrub { at, touched: false }),
            "chalkboard" => _ = entity.insert(Shows::Sign),
            "water_mill" => _ = entity.insert(Station::Mill),
            "roaster" => _ = entity.insert(Station::Roaster),
            "grinder" => _ = entity.insert(Station::Grinder),
            "espresso_machine" => _ = entity.insert(Station::Espresso),
            "ore_rock" | "iron_rock" | "sky_rock" | "crystal" => _ = entity.insert(Shows::Ore(next(6))),
            "timber" | "ironbark" | "moonwood" => _ = entity.insert((Shows::Timber(next(7)), Canopy { at, size: sheets.size(prop.sheet) })),
            "cottage_door" => _ = entity.insert(home::Door::default()),
            "home_window" => _ = entity.insert(home::Window),
            "water_bed" => _ = entity.insert(Bed(at)),
            "bed_cover" => _ = entity.insert((Cover(at), Visibility::Hidden)),
            "magic_mirror" => _ = entity.insert(Shows::Owned(Upgrade::Mirror)),
            "light_shaft" => _ = entity.insert(Shows::Sunbeam),
            "crate" => _ = entity.insert(Shows::Crate(at.as_ivec2(), prop.frame.unwrap_or(1))),
            "axe_stump" => _ = entity.insert(Shows::AxeStump(at.as_ivec2())),
            "barrel" => _ = entity.insert(Shows::Barrel(at.as_ivec2())),
            "oak" | "birch" | "birch_tree" | "maple" | "blossom" | "pine" | "cedar" | "willow" | "moor_pine" | "poplar" | "cypress" | "fruit_tree" | "hollow_oak" | "arch" | "swing" | "crane" => {
                entity.insert(Canopy { at, size: sheets.size(prop.sheet) });
            }
            _ => {}
        }
    }
    for spot in world.spots.iter().filter(|s| s.kind == SpotKind::Forage) {
        if let Some(item) = spot.item {
            let transform = Transform::from_translation(place(spot.at()));
            commands.spawn((Shows::Find(spot.index, item), sheets.looping_from("forage", item.id(), spot.index as f32 * 0.4), transform));
        }
    }
    for spot in world.spots.iter().filter(|s| s.kind == SpotKind::Page) {
        let transform = Transform::from_translation(place(spot.at() + Vec2::Y) + Vec3::new(6.0, 5.0, 0.0));
        commands.spawn((Shows::Page(spot.index), sheets.looping_from("paper_find", "glint", spot.index as f32 * 0.7), transform));
    }
    for &(x, y, radius, height) in &world.lights {
        commands.spawn((Lamp { radius, height }, Transform::from_xyz(x, -y - height, 0.0)));
    }
    let vendor = world.spots.iter().find(|s| s.kind == SpotKind::Vendor).expect("the map has a vendor");
    commands.spawn((sheets.looping("basil", "idle"), Transform::from_translation(place(vendor.at()))));

    commands.insert_resource(Map {
        size: Vec2::new(world.width, world.height),
        grid: Grid::new(&world.walls, world.cell),
        river: River::new(&world.river.points, world.river.half, CURRENT, Some(world.river.fall)),
        roof: Rect::new(world.roof[0], world.roof[1], world.roof[2], world.roof[3]),
        home: Rect::new(world.home[0], world.home[1], world.home[2], world.home[3]),
        spots: world.spots,
        areas: world.areas,
        critters: world.critters,
        things,
        seats: Vec::new(),
        fall: [Vec2::new(world.fall[0], world.fall[1]), Vec2::new(world.fall[2], world.fall[3])],
        rows: world.walls,
        bought,
    });
}

/// A sprite of a piece of furniture, standing or lying on its transform.
pub fn piece_sprite(commands: &mut Commands, sheets: &Sheets, piece: &Piece) -> Entity {
    let color = piece.color as usize % decor::COLORS;
    let at = Vec2::new(piece.x as f32, piece.y as f32);
    let mut transform = Transform::from_translation(place(at));
    if piece.kind.is_flat() {
        transform.translation.z = FLOOR + 0.1;
    }
    let sheet = piece.kind.sheet();
    if sheets.has(sheet, COLOR_TAGS[color]) {
        commands.spawn((sheets.looping_from(sheet, COLOR_TAGS[color], at.x * 0.1), transform)).id()
    } else if piece.kind == Kind::BirdBath {
        commands.spawn((sheets.looping(sheet, "splash"), transform)).id()
    } else {
        commands.spawn((sheets.still(sheet, color), Anchor::BOTTOM_CENTER, transform)).id()
    }
}

/// Puts the furniture where the player wants it.
fn furnish(
    mut commands: Commands,
    play: Res<Play>,
    sheets: Res<Sheets>,
    mut map: ResMut<Map>,
    old: Query<Entity, With<Furniture>>,
    mut last: Local<Option<(Vec<Piece>, Vec<coffee_sim::map::Rect>)>>,
) {
    let now = (play.decor.clone(), walls(&map, &play));
    if last.as_ref() == Some(&now) {
        return;
    }
    *last = Some(now);
    old.iter().for_each(|entity| commands.entity(entity).despawn());
    for piece in &play.decor {
        let entity = piece_sprite(&mut commands, &sheets, piece);
        commands.entity(entity).insert(Furniture);
        let at = Vec2::new(piece.x as f32, piece.y as f32);
        match piece.kind {
            Kind::Lamp => _ = commands.spawn((Furniture, Lamp { radius: 56.0, height: 44.0 }, Transform::from_xyz(at.x, -at.y, 0.0))),
            Kind::Parasol => _ = commands.entity(entity).insert(Canopy { at, size: sheets.size("parasol") }),
            _ => {}
        }
    }
    block(&mut map, &play);
    map.seats = decor::seats(&play.decor).into_iter().map(|(x, y)| Vec2::new(x as f32, y as f32)).collect();
}

/// Everything that has been put up and must be walked around.
fn walls(map: &Map, play: &Play) -> Vec<coffee_sim::map::Rect> {
    let beds = (0..play.beds.len()).map(|i| {
        let at = map.spot(SpotKind::Bed, i).at().as_ivec2();
        (at.x - 36, at.y - 12, at.x + 36, at.y)
    });
    let bought = map.bought.iter().filter(|(shows, _)| shows.is_owned(play)).map(|&(_, foot)| foot);
    decor::solid(&play.decor).chain(bought).chain(beds).collect()
}

pub fn block(map: &mut Map, play: &Play) {
    let walls = walls(map, play);
    map.grid.furnish(walls.into_iter());
}

fn show_state(
    play: Res<Play>,
    air: Res<Air>,
    tools: Res<Tools>,
    mode: Res<State<Mode>>,
    time: Res<Time>,
    smithing: Option<Res<Smithing>>,
    mut commands: Commands,
    mut things: Query<(Entity, &Shows, &mut Sprite, &mut Visibility, Option<&mut Animation>, Option<&Lamp>)>,
) {
    for (entity, shows, mut sprite, mut visibility, animation, lamp) in &mut things {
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
            Shows::Page(i) => visible = play.is_hidden(i),
            Shows::Timber(i) => frame = Some(!play.can_fell(i) as usize),
            Shows::Ore(i) => frame = Some(if play.can_open(i) { tools.cracks(i) } else { 1 }),
            Shows::Sunbeam => visible = (8.0..17.0).contains(&play.hour) && air.sky.cloud.max(air.sky.fog) < 0.4,
            Shows::Crate(at, full) => frame = Some(if play.is_full(at.as_vec2().into()) { full } else { 0 }),
            Shows::AxeStump(at) => frame = Some(!play.has_axe(at.as_vec2().into()) as usize),
            Shows::Barrel(at) => frame = Some((play.barrel(at.as_vec2().into()) != Barrel::Empty) as usize),
            Shows::Find(i, item) => visible = play.is_lying_there(i, item),
            Shows::Kiln => {
                if let Some(mut animation) = animation {
                    animation.play(if play.kiln.is_burning() { "fire" } else { "cold" });
                }
            }
            Shows::Forge => {
                if let Some(mut animation) = animation {
                    animation.play(if smithing.as_ref().is_some_and(|s| s.day == play.day) { "fire" } else { "cold" });
                }
            }
            Shows::Stone(i) => {
                let lit = i < play.granted.len();
                if let Some(mut animation) = animation {
                    animation.play(if lit { "lit" } else { "dark" });
                }
                if lit && lamp.is_none() {
                    commands.entity(entity).insert(Lamp { radius: 38.0, height: 20.0 });
                } else if !lit && lamp.is_some() {
                    commands.entity(entity).remove::<Lamp>();
                }
            }
            Shows::Cup(i) => {
                visible = i < play.cupboard.len();
                frame = play.cupboard.get(i).map(|v| v.frame());
            }
            Shows::Owned(_) => visible = shows.is_owned(&play),
            Shows::Sprinkler(_) => {
                visible = shows.is_owned(&play);
                if let Some(mut animation) = animation {
                    // They only rain at dawn.
                    animation.play(if play.hour < 7.5 { "spray" } else { "idle" });
                }
            }
            Shows::Beetle => {
                visible = play.has(Upgrade::AutoRake);
                if let Some(mut animation) = animation {
                    animation.speed = (**mode == Mode::World && time.delta_secs() > 0.0) as u8 as f32;
                }
            }
        }
        visibility.set_if_neq(if visible { Visibility::Inherited } else { Visibility::Hidden });
        if let (Some(frame), Some(atlas)) = (frame, &mut sprite.texture_atlas)
            && atlas.index != frame
        {
            atlas.index = frame;
        }
    }
}

/// The rake beetle walks up and down along the beds.
fn crawl(time: Res<Time>, mode: Res<State<Mode>>, play: Res<Play>, map: Res<Map>, mut beetles: Query<(&Shows, &mut Transform, &mut Sprite)>) {
    if mode.hides_valley() || !play.has(Upgrade::AutoRake) {
        return;
    }
    let (first, last) = (map.spot(SpotKind::Bed, 0).at(), map.spot(SpotKind::Bed, play.beds.len() - 1).at());
    let (from, length) = (first.x - 30.0, last.x - first.x + 60.0);
    let way = (time.elapsed_secs() * 13.0) % (2.0 * length);
    for (_, mut transform, mut sprite) in beetles.iter_mut().filter(|(shows, ..)| **shows == Shows::Beetle) {
        let x = if way < length { way } else { 2.0 * length - way };
        transform.translation = place(Vec2::new(from + x, first.y + 3.0));
        sprite.flip_x = way > length;
    }
}

/// How well something at a distance can be heard.
pub fn nearness(at: Vec2, ear: Vec2, reach: f32) -> f32 {
    (1.0 - at.distance(ear) / reach).max(0.0).powi(2)
}

/// What fits to the hour, the weather and the place.
fn pieces(hour: f32, sky: &Sky, place: &str) -> Vec<&'static str> {
    if sky.thunder > 0.3 {
        return vec!["music_storm"];
    }
    let mut pieces = match hour {
        h if h < 10.0 => vec!["music_morning", "music_dew"],
        h if h < 17.0 => vec!["music_day", "music_errand"],
        h if h < 20.5 => vec!["music_evening", "music_porch"],
        _ => vec!["music_night", "music_stars"],
    };
    if sky.rain > 0.2 {
        pieces = vec!["music_rain", pieces[1]];
    } else if sky.wind > 0.6 {
        pieces = vec!["music_wind", pieces[1]];
    }
    if place == "amb_forest" || sky.fog > 0.4 {
        pieces.push("music_forest");
    }
    pieces
}

/// Sounds of the place and the weather, the music, and machines close by.
fn hum(mode: Res<State<Mode>>, play: Res<Play>, map: Res<Map>, air: Res<Air>, player: Single<&Player>, story: Option<Res<crate::story::Tale>>, mut mood: ResMut<Mood>, mut loops: ResMut<Loops>) {
    let sky = &air.outside;
    let inside = map.is_inside(player.at);
    let place = match map.area(map.outside(player.at)).map_or("meadow", |area| area.ambience) {
        "forest" => "amb_forest",
        "river" => "amb_river",
        "village" => "amb_village",
        "cafe" => "amb_cafe",
        _ => "amb_meadow",
    };
    mood.music = match **mode {
        Mode::Loading | Mode::Night => vec![],
        Mode::Story if story.is_some_and(|s| s.festival) => vec!["music_festival"],
        Mode::Title | Mode::Story => vec!["music_title"],
        _ => pieces(play.hour, sky, place),
    };
    mood.sudden = matches!(**mode, Mode::Loading | Mode::Night | Mode::Title | Mode::Story) || sky.thunder > 0.3;
    let dark = ((play.hour - 18.6) / 1.4).clamp(0.0, 1.0);
    let day = if place == "amb_river" { 1.0 } else { 1.0 - 0.8 * dark };
    let roof = if inside { 0.45 } else if map.is_dry(player.at) { 0.6 } else { 1.0 };
    let walls = if inside { 0.3 } else { 1.0 };
    let pours = ((sky.rain - 0.65) / 0.25).clamp(0.0, 1.0);
    let blows = ((sky.wind - 0.3) / 0.5).clamp(0.0, 1.0);
    let still = (1.0 - 0.6 * sky.rain) * (1.0 - 0.5 * blows) * (1.0 - 0.4 * sky.fog);
    mood.ambience.clear();
    mood.ambience.extend([
        (place, day * still * walls),
        ("amb_rain", sky.rain * (1.0 - pours) * roof),
        ("amb_downpour", pours * roof),
        ("amb_wind", blows * roof),
        ("amb_heat", sky.heat * (1.0 - dark) * walls),
        ("amb_night", dark * still * walls),
    ]);
    mood.ambience.retain(|(_, volume)| *volume > 0.0);
    if **mode != Mode::World {
        return;
    }
    let mut near = |name, kind, volume: f32| {
        let volume = volume * nearness(map.spot(kind, 0).at(), player.at, 240.0);
        if volume > 0.02 {
            loops.want(name, volume);
        }
    };
    near("mill_wheel", SpotKind::Wash, 0.7);
    if play.kiln.is_burning() {
        near("roast_fire", SpotKind::Kiln, 0.7);
    }
    near("roast_fire", SpotKind::Roast, 0.35);
    if inside {
        loops.want("roast_fire", 0.12);
    }
    let [top, foot] = map.fall;
    let volume = nearness(player.at.clamp(top, foot), player.at, 330.0);
    if volume > 0.01 {
        loops.want("waterfall", volume);
    }
}

fn rustle(player: Single<&Player>, mut shrubs: Query<(Entity, &mut Shrub)>, mut fx: Fx) {
    for (entity, mut shrub) in &mut shrubs {
        let offset = shrub.at - player.at;
        let touched = offset.x.abs() < 20.0 && (-6.0..14.0).contains(&offset.y);
        if touched == shrub.touched {
            continue;
        }
        shrub.touched = touched;
        if player.velocity.length() > 15.0 {
            fx.squash(entity);
            fx.sounds.play("rustle");
            fx.puff(Puff::Leaf, shrub.at, 12.0, if touched { 4 } else { 2 });
        }
    }
}

/// Trees turn see-through while the player is behind them.
fn thin_canopies(time: Res<Time>, play: Res<Play>, player: Single<&Player>, mut trees: Query<(&Canopy, &mut Sprite, Option<&Shows>)>) {
    for (tree, mut sprite, shows) in &mut trees {
        let felled = matches!(shows, Some(&Shows::Timber(i)) if !play.can_fell(i));
        let offset = tree.at - player.at;
        // Whoever swings an axe stands beside the trunk, not behind it.
        let front = if matches!(shows, Some(Shows::Timber(_))) { 12.0 } else { 2.0 };
        let hidden = !felled && offset.x.abs() < tree.size.x * 0.42 && offset.y > front && offset.y < tree.size.y + 6.0;
        let alpha = sprite.color.alpha();
        let target = if hidden { 0.45 } else { 1.0 };
        if (alpha - target).abs() > 0.005 {
            sprite.color.set_alpha(alpha + (target - alpha) * (time.delta_secs() * 9.0).min(1.0));
        }
    }
}
