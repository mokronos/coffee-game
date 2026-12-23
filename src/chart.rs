//! The small map in the corner, the big one on M, and the arrow to the next step.

use bevy::prelude::*;

use crate::{
    Mode, Play,
    anim::{Sheets, picture},
    controls::{Control, Controls, YES},
    hud::Goal,
    player::Player,
    sound::Sounds,
    ui::{CREAM, GOLD, INK, SHADE, SOFT, Ui, spacer},
    world::{BUBBLE_LAYER, Map, place},
};

/// Map pixels per pixel of the picture.
const SCALE: f32 = 4.0;
const CORNER: Vec2 = Vec2::new(104.0, 78.0);
const CORNER_ZOOM: f32 = 2.0;
const BIG_ZOOM: f32 = 1.08;

#[derive(Component)]
pub struct Minimap;
#[derive(Component)]
struct Picture;
/// A mark on the small or the big map.
#[derive(Component, Clone, Copy, PartialEq)]
enum Mark {
    Me,
    Target,
}
#[derive(Component)]
struct Big;
#[derive(Component)]
struct Pointer;

pub fn plugin(app: &mut App) {
    app.add_systems(PostStartup, build)
        .add_systems(Update, (follow, point))
        .add_systems(OnEnter(Mode::Chart), unfold)
        .add_systems(Update, (mark, fold).run_if(in_state(Mode::Chart)));
}

fn dot(mark: Mark) -> impl Bundle {
    let (size, color) = if mark == Mark::Me { (12, CREAM) } else { (12, GOLD) };
    let node = Node { position_type: PositionType::Absolute, width: px(size), height: px(size), border: px(3).all(), border_radius: BorderRadius::all(px(if mark == Mark::Me { 6 } else { 0 })), ..default() };
    (mark, node, BackgroundColor(color), BorderColor::all(INK))
}

fn build(mut commands: Commands, ui: Ui, assets: Res<AssetServer>) {
    let frame = Node { position_type: PositionType::Absolute, bottom: px(14), right: px(14), padding: px(14).all(), ..default() };
    commands.spawn((Minimap, ui.frame(false), frame)).with_children(|frame| {
        let size = CORNER * CORNER_ZOOM;
        let image = ImageNode::new(picture(&assets, "map.png")).with_rect(Rect::from_corners(Vec2::ZERO, CORNER));
        frame.spawn((Picture, image, Node { width: px(size.x), height: px(size.y), ..default() })).with_children(|picture| {
            picture.spawn(dot(Mark::Target));
            picture.spawn(dot(Mark::Me));
        });
    });
    commands.spawn((Pointer, ui.sheets.still("arrow", 0), Transform::default(), Visibility::Hidden));
}

fn put(node: &mut Mut<Node>, at: Vec2) {
    let (left, top) = (px((at.x - 6.0).round()), px((at.y - 6.0).round()));
    if node.left != left || node.top != top {
        (node.left, node.top) = (left, top);
    }
}

fn follow(
    map: Res<Map>,
    player: Single<&Player>,
    goal: Res<Goal>,
    mut picture: Single<&mut ImageNode, With<Picture>>,
    mut marks: Query<(&Mark, &mut Node, &mut Visibility), Without<Big>>,
) {
    let size = map.size / SCALE;
    let corner = (player.at / SCALE - CORNER / 2.0).clamp(Vec2::ZERO, size - CORNER).round();
    let rect = Rect::from_corners(corner, corner + CORNER);
    if picture.rect != Some(rect) {
        picture.rect = Some(rect);
    }
    for (mark, mut node, mut visibility) in &mut marks {
        let at = if *mark == Mark::Me { Some(player.at) } else { goal.at };
        visibility.set_if_neq(if at.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        let at = (at.unwrap_or(player.at) / SCALE - corner) * CORNER_ZOOM;
        put(&mut node, at.clamp(Vec2::splat(4.0), CORNER * CORNER_ZOOM - 4.0));
    }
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

fn unfold(mut commands: Commands, ui: Ui, map: Res<Map>, assets: Res<AssetServer>, play: Res<Play>, goal: Res<Goal>, mut sounds: Sounds) {
    sounds.play("page");
    let size = map.size / SCALE * BIG_ZOOM;
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    let curtain = commands.spawn((DespawnOnExit(Mode::Chart), whole, BackgroundColor(SHADE))).id();
    commands.spawn((ChildOf(curtain), ui.window(size.x + 60.0, size.y + 110.0))).with_children(|panel| {
        panel.spawn((ImageNode::new(picture(&assets, "map.png")), Node { width: px(size.x), height: px(size.y), align_self: AlignSelf::Center, flex_shrink: 0.0, ..default() })).with_children(|picture| {
            for area in &map.areas {
                let middle = if area.name == "Cloud Forest" { Vec2::new(1000.0, 90.0) } else { area.rect().center() };
                let at = middle / SCALE * BIG_ZOOM;
                let node = Node { position_type: PositionType::Absolute, left: px((at.x - 95.0).clamp(0.0, size.x - 190.0)), top: px(at.y - 12.0), width: px(190), justify_content: JustifyContent::Center, ..default() };
                picture.spawn(node).with_child((ui.text(area.name, 22.0, CREAM), BackgroundColor(SHADE), Node { padding: UiRect::axes(px(6), px(0)), ..default() }));
            }
            picture.spawn((Big, dot(Mark::Target)));
            picture.spawn((Big, dot(Mark::Me)));
        });
        panel.spawn(spacer());
        panel.spawn(Node { column_gap: px(24), ..default() }).with_children(|row| {
            row.spawn(ui.text(format!("Day {}", play.day), 22.0, GOLD));
            let gold = if goal.at.is_some() { "    Gold: the next useful step" } else { "" };
            row.spawn(ui.text(format!("White: you{gold}    M or Esc: fold up"), 22.0, SOFT));
        });
    });
}

fn mark(player: Single<&Player>, goal: Res<Goal>, mut marks: Query<(&Mark, &mut Node, &mut Visibility), With<Big>>) {
    for (mark, mut node, mut visibility) in &mut marks {
        let at = if *mark == Mark::Me { Some(player.at) } else { goal.at };
        visibility.set_if_neq(if at.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        put(&mut node, at.unwrap_or_default() / SCALE * BIG_ZOOM);
    }
}

fn fold(controls: Res<Controls>, mouse: Res<ButtonInput<MouseButton>>, mut next: ResMut<NextState<Mode>>) {
    if controls.any_just_pressed([Control::Map, Control::Back]) || controls.any_just_pressed(YES) || mouse.just_pressed(MouseButton::Left) {
        next.set(Mode::World);
    }
}
