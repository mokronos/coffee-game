//! The small map in the corner, the big one on M, and the arrow to the next step.

use coffee_text::{self as text, tr};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    Mode, Play,
    anim::{Sheets, picture},
    controls::{Control, Controls, YES},
    discoveries::Guide,
    guests::{Guest, Phase},
    hud::Goal,
    player::Player,
    quiet::{Door, News},
    sound::Sounds,
    together::{Mate, Party, SEATS, buddy::COLOURS},
    ui::{CREAM, GOLD, INK, SHADE, SOFT, Ui, set_text, spacer},
    weather::Air,
    world::{Area, BUBBLE_LAYER, Map, SpotKind, place},
};

/// Map pixels per pixel of the picture.
const SCALE: f32 = 4.0;
const CORNER: Vec2 = Vec2::new(138.0, 102.0);
const CORNER_ZOOM: f32 = 2.0;
const BIG_ZOOM: f32 = 1.08;
/// Seconds for which the name of a place lights up.
const GLOW: f32 = 2.4;
const ROSE: Color = Color::srgb(0.95, 0.5, 0.55);

#[derive(Component)]
pub struct Minimap;
#[derive(Component)]
struct Picture;
/// The name of the place, above the small map.
#[derive(Component)]
struct Here;
/// A mark on the small or the big map.
#[derive(Component, Clone, Copy, PartialEq)]
enum Mark {
    Me,
    Target,
    /// One of `PLACES`.
    Place(usize),
    /// An area where nobody has been yet.
    Unknown(usize),
    Rainbow,
    Guest(usize),
    /// The friend at this seat.
    Mate(u8),
}
/// What the marks are on, so that they can be put by their middle.
#[derive(Component)]
struct Half(f32);

/// Places with work to do, and their icons.
const PLACES: [(SpotKind, &str); 12] = [
    (SpotKind::Plot, "cherry_valley"),
    (SpotKind::Wash, "drop"),
    (SpotKind::Bed, "green_valley"),
    (SpotKind::Roast, "medium_valley"),
    (SpotKind::Brew, "espresso"),
    (SpotKind::Market, "coin"),
    (SpotKind::Wheel, "vase"),
    (SpotKind::Kiln, "brick"),
    (SpotKind::Workbench, "hammer"),
    (SpotKind::Forge, "iron"),
    (SpotKind::Home, "moon"),
    (SpotKind::Stones, "wish"),
];
const GUESTS: usize = 8;

/// Everything the marks have to know.
#[derive(SystemParam)]
struct Sights<'w, 's> {
    map: Res<'w, Map>,
    play: Res<'w, Play>,
    goal: Res<'w, Goal>,
    air: Res<'w, Air>,
    player: Single<'w, 's, &'static Player>,
    guests: Query<'w, 's, &'static Guest>,
    party: Res<'w, Party>,
}

impl Sights<'_, '_> {
    /// Where a mark belongs, if it is to be seen at all.
    fn at(&self, mark: Mark) -> Option<Vec2> {
        let known = |at: Vec2| self.map.area(at).is_none_or(|area| self.play.skills.knows(area.name));
        match mark {
            Mark::Me => Some(self.map.outside(self.player.at)),
            Mark::Target => self.goal.at,
            Mark::Place(i) => Some(self.map.spot(PLACES[i].0, 0).at()).filter(|at| known(*at)),
            Mark::Unknown(i) => Some(&self.map.areas[i]).filter(|area| !self.play.skills.knows(area.name)).map(middle),
            Mark::Rainbow => self.air.rainbow.filter(|_| self.play.awaits_rainbow()),
            Mark::Mate(seat) => self.party.mates.get(&seat).and_then(Mate::at).map(|at| self.map.outside(at)),
            Mark::Guest(i) => self.guests.iter().filter(|g| g.has_ordered() || g.phase == Phase::Ordering).nth(i).map(|g| g.at),
        }
    }

    /// Whether something waits there to be done.
    fn calls(&self, mark: Mark) -> bool {
        let play = &self.play;
        match mark {
            Mark::Place(i) => match PLACES[i].0 {
                SpotKind::Plot => play.plots.iter().any(|p| p.is_ripe() || p.is_thirsty()),
                SpotKind::Bed => play.beds.iter().any(|b| b.beans.is_some() && (b.is_dry() || b.wants_turning())),
                SpotKind::Kiln => play.kiln.is_finished(),
                SpotKind::Home => play.can_sleep(),
                _ => false,
            },
            _ => true,
        }
    }
}

fn middle(area: &Area) -> Vec2 {
    if area.name == "Cloud Forest" { Vec2::new(1000.0, 90.0) } else { area.rect().center() }
}

fn marks(picture: &mut ChildSpawnerCommands, ui: &Ui, areas: usize, big: bool) {
    let free = Node { position_type: PositionType::Absolute, ..default() };
    let mut put = |mark: Mark, half: f32, what: &mut dyn FnMut(&mut ChildSpawnerCommands)| {
        let mut entity = picture.spawn((mark, Half(half), free.clone(), Visibility::Hidden));
        if big {
            entity.insert(Big);
        }
        entity.with_children(|mark| what(mark));
    };
    let icon = if big { 1.5 } else { 1.0 };
    if !big {
        (0..areas).for_each(|i| put(Mark::Unknown(i), 26.0, &mut |mark| {
            let node = Node { width: px(52), height: px(52), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() };
            mark.spawn(node).with_child((ui.text("?", 30.0, CREAM), TextShadow::default()));
        }));
    }
    for (i, (_, name)) in PLACES.into_iter().enumerate() {
        put(Mark::Place(i), 8.0 * icon, &mut |mark| _ = mark.spawn(ui.icon(name, icon)));
    }
    let mut dot = |mark: Mark, size: f32, color: Color, round: bool| {
        let node = Node { width: px(size), height: px(size), border: px(3).all(), border_radius: BorderRadius::all(px(if round { size / 2.0 } else { 0.0 })), ..default() };
        put(mark, size / 2.0, &mut |place| _ = place.spawn((node.clone(), BackgroundColor(color), BorderColor::all(INK))));
    };
    (0..GUESTS).for_each(|i| dot(Mark::Guest(i), 10.0, ROSE, true));
    dot(Mark::Target, 12.0, GOLD, false);
    (0..SEATS as u8).for_each(|seat| dot(Mark::Mate(seat), 12.0, COLOURS[seat as usize], true));
    dot(Mark::Me, 12.0, CREAM, true);
    put(Mark::Rainbow, 12.0, &mut |mark| _ = mark.spawn(ui.icon("rainbow", 1.5)));
}
#[derive(Component)]
struct Big;
#[derive(Component)]
struct Pointer;

pub fn plugin(app: &mut App) {
    app.add_systems(PostStartup, build)
        .add_systems(Update, (follow, point, arrive.run_if(in_state(Mode::World))))
        .add_systems(OnEnter(Mode::Chart), unfold)
        .add_systems(Update, (mark, fold).run_if(in_state(Mode::Chart)));
}

fn build(mut commands: Commands, ui: Ui, assets: Res<AssetServer>, map: Res<Map>) {
    let frame = Node { position_type: PositionType::Absolute, bottom: px(14), right: px(14), padding: px(14).all(), ..default() };
    commands.spawn((Minimap, ui.frame(false), frame)).with_children(|frame| {
        let size = CORNER * CORNER_ZOOM;
        let image = ImageNode::new(picture(&assets, "map.png")).with_rect(Rect::from_corners(Vec2::ZERO, CORNER));
        frame.spawn((Picture, image, Node { width: px(size.x), height: px(size.y), overflow: Overflow::clip(), ..default() })).with_children(|picture| {
            marks(picture, &ui, map.areas.len(), false);
            let line = Node { position_type: PositionType::Absolute, bottom: px(0), width: percent(100), justify_content: JustifyContent::Center, ..default() };
            picture.spawn((line, BackgroundColor(SHADE))).with_child((Here, UiTransform::default(), ui.text("", 20.0, CREAM)));
        });
    });
    commands.spawn((Pointer, ui.sheets.still("arrow", 0), Transform::default(), Visibility::Hidden));
}

/// The name of a place lights up when you come to it, and a new place is noted down.
fn arrive(time: Res<Time<Real>>, map: Res<Map>, mut play: ResMut<Play>, mut news: ResMut<News>, player: Single<&Player>, here: Single<(&mut UiTransform, &mut TextColor), With<Here>>, mut last: Local<&'static str>, mut glow: Local<f32>) {
    let name = map.area(map.outside(player.at)).map_or("", |area| area.name);
    if *last != name {
        *last = name;
        *glow = 1.0;
        if !name.is_empty() && !play.skills.knows(name) {
            play.visit(name);
            news.ring(Door::Map);
        }
    }
    if *glow > 0.0 {
        *glow = (*glow - time.delta_secs() / GLOW).max(0.0);
        let (mut transform, mut color) = here.into_inner();
        transform.scale = Vec2::splat(1.0 + 0.2 * *glow);
        color.0 = CREAM.mix(&GOLD, glow.min(0.5) * 2.0);
    }
}

type Marks<'w, 's, F> = Query<'w, 's, (&'static Mark, &'static Half, &'static mut Node, &'static mut Visibility, &'static Children), F>;

/// Puts every mark where it belongs. Places where nothing waits are pale.
fn arrange<F: bevy::ecs::query::QueryFilter>(sights: &Sights, marks: &mut Marks<F>, icons: &mut Query<&mut ImageNode, Without<Picture>>, to: impl Fn(Vec2) -> Vec2, room: Vec2) {
    for (mark, half, mut node, mut visibility, children) in marks {
        let at = sights.at(*mark).map(&to);
        let stays = matches!(mark, Mark::Me | Mark::Mate(_) | Mark::Target | Mark::Rainbow);
        let at = at.map(|at| if stays { at.clamp(Vec2::splat(6.0), room - 6.0) } else { at }).filter(|at| stays || at.cmpgt(Vec2::splat(half.0)).all() && at.cmplt(room - half.0).all());
        visibility.set_if_neq(if at.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        let Some(at) = at else { continue };
        let (left, top) = (px((at.x - half.0).round()), px((at.y - half.0).round()));
        if node.left != left || node.top != top {
            (node.left, node.top) = (left, top);
        }
        let mut pictures = icons.iter_many_mut(children);
        while let Some(picture) = pictures.fetch_next() {
            let Ok(mut picture) = picture else { continue };
            let color = if sights.calls(*mark) { Color::WHITE } else { Color::srgba(0.72, 0.7, 0.76, 0.8) };
            if picture.color != color {
                picture.color = color;
            }
        }
    }
}

fn follow(sights: Sights, mut picture: Single<&mut ImageNode, With<Picture>>, mut icons: Query<&mut ImageNode, Without<Picture>>, mut marks: Marks<Without<Big>>, mut here: Single<&mut Text, With<Here>>) {
    let corner = (sights.map.outside(sights.player.at) / SCALE - CORNER / 2.0).clamp(Vec2::ZERO, sights.map.size / SCALE - CORNER).round();
    let rect = Rect::from_corners(corner, corner + CORNER);
    if picture.rect != Some(rect) {
        picture.rect = Some(rect);
    }
    set_text(&mut here, sights.map.area(sights.map.outside(sights.player.at)).map_or("", |area| text::name("place", area.name)));
    arrange(&sights, &mut marks, &mut icons, |at| (at / SCALE - corner) * CORNER_ZOOM, CORNER * CORNER_ZOOM);
}

/// An arrow around the player, as long as the goal is out of sight.
fn point(
    time: Res<Time>,
    mode: Res<State<Mode>>,
    goal: Res<Goal>,
    sheets: Res<Sheets>,
    player: Single<&Player>,
    pointer: Single<(&mut Transform, &mut Visibility, &mut Sprite), With<Pointer>>,
) {
    let (mut transform, mut visibility, mut sprite) = pointer.into_inner();
    let way = goal.at.map(|at| at - player.at).filter(|way| way.length() > 95.0 && **mode == Mode::World && player.rest.is_none());
    visibility.set_if_neq(if way.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let Some(way) = way else { return };
    let eighth = std::f32::consts::FRAC_PI_4;
    let direction = (way.to_angle() / eighth).round().rem_euclid(8.0) as usize;
    let frame = sheets.atlas("arrow", "arrow").index + direction;
    if let Some(atlas) = &mut sprite.texture_atlas
        && atlas.index != frame
    {
        atlas.index = frame;
    }
    let reach = 34.0 + 2.5 * (time.elapsed_secs() * 4.0).sin();
    let at = player.at - Vec2::Y * 16.0 + Vec2::from_angle(direction as f32 * eighth) * reach;
    transform.translation = Vec3::new(at.x, -at.y, place(at).z + BUBBLE_LAYER);
}

fn unfold(mut commands: Commands, ui: Ui, map: Res<Map>, assets: Res<AssetServer>, play: Res<Play>, guide: Res<Guide>, goal: Res<Goal>, mut sounds: Sounds) {
    sounds.play("page");
    let size = map.size / SCALE * BIG_ZOOM;
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    let curtain = commands.spawn((DespawnOnExit(Mode::Chart), whole, BackgroundColor(SHADE))).id();
    commands.spawn((ChildOf(curtain), ui.window(size.x + 60.0, size.y + 110.0))).with_children(|panel| {
        panel.spawn((ImageNode::new(picture(&assets, "map.png")), Node { width: px(size.x), height: px(size.y), align_self: AlignSelf::Center, flex_shrink: 0.0, ..default() })).with_children(|picture| {
            marks(picture, &ui, 0, true);
            for area in &map.areas {
                let at = middle(area) / SCALE * BIG_ZOOM;
                let node = Node { position_type: PositionType::Absolute, left: px((at.x - 95.0).clamp(0.0, size.x - 190.0)), top: px(at.y + 10.0), width: px(190), justify_content: JustifyContent::Center, ..default() };
                let known = play.skills.knows(area.name);
                let words = match play.untried(area.name, &guide) {
                    _ if !known => "?".into(),
                    0 => text::name("place", area.name).into(),
                    n => format!("{} ({n})", text::name("place", area.name)),
                };
                picture.spawn(node).with_child((ui.text(words, if known { 21.0 } else { 34.0 }, if known { CREAM } else { SOFT }), BackgroundColor(SHADE), Node { padding: UiRect::axes(px(6), px(0)), ..default() }));
            }
        });
        panel.spawn(spacer());
        panel.spawn(Node { column_gap: px(24), ..default() }).with_children(|row| {
            row.spawn(ui.text(tr!("map-day", day = play.day, weather = text::inside(play.weather().name())), 22.0, GOLD));
            let key = if goal.text.is_empty() { tr!("map-key").into() } else { tr!("map-key-goal", goal = goal.text) };
            row.spawn(ui.text(key, 22.0, SOFT));
        });
    });
}

fn mark(sights: Sights, mut icons: Query<&mut ImageNode, Without<Picture>>, mut marks: Marks<With<Big>>) {
    arrange(&sights, &mut marks, &mut icons, |at| at / SCALE * BIG_ZOOM, sights.map.size / SCALE * BIG_ZOOM);
}

fn fold(controls: Res<Controls>, mouse: Res<ButtonInput<MouseButton>>, mut next: ResMut<NextState<Mode>>) {
    if controls.any_just_pressed([Control::Map, Control::Back]) || controls.any_just_pressed(YES) || mouse.just_pressed(MouseButton::Left) {
        next.set(Mode::World);
    }
}
