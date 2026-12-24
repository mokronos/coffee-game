//! The great tree and the twelve small ones, and how you notice that something has grown.

use std::collections::BTreeSet;

use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*, sprite::Anchor, ui::UiGlobalTransform};
use coffee_sim::{
    arbor,
    material::Material,
    rng::Rng,
    skills::{BRANCHES, Size, Skill, Which},
};

use crate::{
    Mode, Play, VIEW,
    anim::Sheets,
    controls::Control,
    fx::{Fx, Puff},
    games::{
        open_overlay,
        scene::{Hands, at, stage},
    },
    list::is_under,
    player::Player,
    ui::{CREAM, GOLD, INK, PICKED, PixelFont, RUST, SOFT, Ui},
    world::{Map, SpotKind},
};

/// Picture pixels for each step on the tree, from close to all of it.
const ZOOMS: [f32; 3] = [1.0, 0.45, 0.19];
const SAPLING: f32 = 0.9;
const SAPLING_MIDDLE: Vec2 = Vec2::new(0.0, -60.0);
/// Buds are pictures of their own from here on, and painted dots below.
const CLOSE_ENOUGH: f32 = 0.8;
const NEAR_STONES: f32 = 110.0;
const SPROUT_SECONDS: f32 = 0.42;
const LEAVES: usize = 10;
const SKY: (usize, usize) = (640, 400);

/// What is looked at. It stays the same between visits.
#[derive(Resource)]
pub struct Eye {
    which: Which,
    zoom: usize,
    /// The place on the tree in the middle of the screen.
    at: Vec2,
    pick: usize,
    /// How much larger or smaller the last zoom level still looks.
    stretch: f32,
    follows: bool,
    grab: Option<(Vec2, bool)>,
    totals: bool,
    /// A light on its way along a twig to what was just taken.
    sprout: Option<(Vec<Vec2>, f32)>,
    /// At the six stones.
    near: bool,
    stale: bool,
}

impl Default for Eye {
    fn default() -> Self {
        Self { which: Which::Great, zoom: 0, at: Vec2::ZERO, pick: 0, stretch: 1.0, follows: true, grab: None, totals: false, sprout: None, near: false, stale: true }
    }
}

impl Eye {
    #[cfg(feature = "dev")]
    pub fn choose(&mut self, id: u16) {
        self.pick = self.which.tree().find(id).unwrap_or(self.pick);
        self.follows = true;
    }

    fn scale(&self) -> f32 {
        if self.which == Which::Great { ZOOMS[self.zoom] } else { SAPLING }
    }

    fn spot(&self, i: usize) -> Vec2 {
        self.which.tree().nodes[i].at.into()
    }

    /// The middle of the free part of the screen.
    fn middle(&self) -> Vec2 {
        if self.which == Which::Great { Vec2::new(240.0, 114.0) } else { Vec2::new(225.0, 114.0) }
    }

    fn on_screen(&self, spot: Vec2) -> Vec2 {
        self.middle() + (spot - self.at) * self.scale() * self.stretch
    }

    fn on_tree(&self, screen: Vec2) -> Vec2 {
        self.at + (screen - self.middle()) / (self.scale() * self.stretch)
    }

    /// The great tree only grows at the stones.
    fn may_grow(&self) -> bool {
        self.near || self.which != Which::Great
    }

    fn look_at(&mut self, which: Which, play: &Play) {
        let tree = which.tree();
        let taken = play.skills.taken(which);
        if which != self.which || taken.is_empty() {
            self.pick = (0..tree.nodes.len()).find(|&i| tree.can_take(i, taken)).unwrap_or(0);
        }
        self.which = which;
        self.at = match which {
            Which::Of(_) => SAPLING_MIDDLE,
            Which::Great if taken.is_empty() => Vec2::ZERO,
            Which::Great => self.spot(self.pick),
        };
        self.follows = which != Which::Great;
        self.stretch = 1.0;
        self.sprout = None;
        self.stale = true;
    }
}

#[derive(Component)]
struct Sky;
/// Moves with the tree. Everything on it is placed in tree steps times the scale.
#[derive(Component)]
struct Crown;
#[derive(Component)]
struct Aim;
#[derive(Component)]
struct Runner;
#[derive(Component)]
struct Trail(f32);
#[derive(Component)]
struct Glowfly(Vec2, f32);
#[derive(Component)]
struct Card;
#[derive(Component)]
struct Header;
#[derive(Component)]
struct Totals;
#[derive(Component)]
struct Tabs;
#[derive(Component)]
struct Tab(Which);

/// The night never changes, so it is painted once.
#[derive(Resource)]
struct Night(Handle<Image>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Eye>()
        .add_systems(OnEnter(Mode::Skills), open)
        .add_systems(Update, (steer, sprout, redraw, trail, frame, write, float).chain().run_if(in_state(Mode::Skills)))
        .add_systems(Update, notice.run_if(in_state(Mode::World)));
}

pub fn image(width: usize, height: usize, pixels: Vec<u8>) -> Image {
    use bevy::{
        asset::RenderAssetUsages,
        render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    };
    let size = Extent3d { width: width as u32, height: height as u32, depth_or_array_layers: 1 };
    Image::new(size, TextureDimension::D2, pixels, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

fn open(
    mut commands: Commands,
    ui: Ui,
    play: Res<Play>,
    map: Res<Map>,
    player: Single<&Player>,
    camera: Single<Entity, With<crate::Eye>>,
    night: Option<Res<Night>>,
    mut images: ResMut<Assets<Image>>,
    mut eye: ResMut<Eye>,
    mut fx: Fx,
) {
    fx.sounds.play("page");
    eye.near = player.at.distance(map.spot(SpotKind::Stones, 0).at()) < NEAR_STONES;
    eye.totals = false;
    let which = if eye.near { Which::Great } else { eye.which };
    eye.look_at(which, &play);
    let sky = night.map_or_else(
        || {
            let handle = images.add(image(SKY.0, SKY.1, arbor::night(SKY.0, SKY.1)));
            commands.insert_resource(Night(handle.clone()));
            handle
        },
        |night| night.0.clone(),
    );
    open_overlay(&mut commands, *camera, Mode::Skills).with_children(|scene| {
        scene.spawn((Sky, Sprite::from_image(sky), Transform::from_xyz(0.0, 0.0, 1.0)));
        scene.spawn((Crown, Transform::from_xyz(0.0, 0.0, 2.0), Visibility::default()));
        let mut dice = Rng::new(0xf1e5);
        for _ in 0..16 {
            let home = Vec2::new(dice.range(0.0, VIEW.x), dice.range(20.0, 220.0));
            let phase = dice.range(0.0, 60.0);
            scene.spawn((Glowfly(home, phase), ui.sheets.looping_from("firefly", "glow", phase), Transform::from_xyz(0.0, 0.0, 9.0)));
        }
    });
    let mut keys = "W A S D or mouse  choose      E  let it grow      Q  zoom      R  next tree      C  all bonuses      Esc  back".to_string();
    if eye.near {
        keys = keys.replace("      Q", "      X  give back      Q");
    }
    stage(&mut commands, Mode::Skills).with_children(|stage| {
        let corner = Node { position_type: PositionType::Absolute, top: px(12), left: px(12), width: px(388), padding: UiRect::axes(px(26), px(18)), flex_direction: FlexDirection::Column, row_gap: px(5), ..default() };
        stage.spawn((Header, ui.frame(false), corner));
        stage.spawn((Card, ui.frame(true), Node { position_type: PositionType::Absolute, width: px(400), padding: UiRect::axes(px(28), px(20)), flex_direction: FlexDirection::Column, row_gap: px(5), ..default() }));
        stage.spawn((Tabs, Node { position_type: PositionType::Absolute, bottom: px(50), width: percent(100), justify_content: JustifyContent::Center, column_gap: px(6), ..default() }));
        let line = Node { position_type: PositionType::Absolute, bottom: px(10), width: percent(100), justify_content: JustifyContent::Center, ..default() };
        stage.spawn(line).with_child((Node { padding: UiRect::axes(px(14), px(4)), ..default() }, BackgroundColor(INK.with_alpha(0.8)), children![ui.text(keys, 22.0, CREAM)]));
        stage.spawn((
            Totals,
            ui.frame(true),
            Visibility::Hidden,
            GlobalZIndex(3),
            Node { position_type: PositionType::Absolute, left: px(150), top: px(24), width: px(1140), padding: UiRect::axes(px(46), px(30)), flex_direction: FlexDirection::Column, row_gap: px(10), ..default() },
        ));
    });
}

/// The next node in this direction, with a preference for those on a twig from here.
fn beyond(which: Which, from: usize, way: Vec2) -> Option<usize> {
    let tree = which.tree();
    let here = Vec2::from(tree.nodes[from].at);
    let cost = |i: usize| {
        let step = Vec2::from(tree.nodes[i].at) - here;
        let ahead = step.normalize_or_zero().dot(way);
        let linked = tree.twigs.iter().any(|&(a, b)| (a, b) == (from, i) || (b, a) == (from, i));
        (ahead > 0.45).then(|| step.length() * (2.4 - 1.4 * ahead) * if linked { 0.55 } else { 1.0 })
    };
    (0..tree.nodes.len()).filter(|&i| i != from).filter_map(|i| cost(i).map(|c| (i, c))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
}

fn steer(
    time: Res<Time>,
    hands: Hands,
    scroll: Res<AccumulatedMouseScroll>,
    window: Single<&Window>,
    tabs: Query<(&Tab, &ComputedNode, &UiGlobalTransform)>,
    mut play: ResMut<Play>,
    mut eye: ResMut<Eye>,
    mut next: ResMut<NextState<Mode>>,
    mut fx: Fx,
) {
    use Control::*;
    let dt = time.delta_secs();
    let keys = &hands.keys;
    if keys.just_pressed(Color) || eye.totals && keys.just_pressed(Back) {
        eye.totals = !eye.totals;
        fx.sounds.play("page");
        return;
    }
    if eye.totals {
        return;
    }
    if keys.just_pressed(Back) || keys.just_pressed(Skills) {
        fx.sounds.play("ui_yes");
        next.set(Mode::World);
        return;
    }

    let mut zoom = eye.zoom;
    if keys.just_pressed(Swap) {
        zoom = (zoom + 1) % ZOOMS.len();
    } else if scroll.delta.y > 0.0 {
        zoom = zoom.saturating_sub(1);
    } else if scroll.delta.y < 0.0 {
        zoom = (zoom + 1).min(ZOOMS.len() - 1);
    }
    if zoom != eye.zoom && eye.which == Which::Great {
        eye.stretch = ZOOMS[eye.zoom] / ZOOMS[zoom];
        eye.zoom = zoom;
        eye.follows = true;
        eye.stale = true;
        fx.sounds.play("ui_move");
    }

    let over_tab = tabs.iter().find(|(_, node, transform)| is_under(&window, node, transform)).map(|(tab, ..)| tab.0);
    let turned = keys.just_pressed(Turn).then(|| {
        let all: Vec<Which> = Which::all().collect();
        let i = all.iter().position(|&w| w == eye.which).unwrap_or(0);
        all[(i + if keys.pressed(Sprint) { all.len() - 1 } else { 1 }) % all.len()]
    });
    if let Some(which) = turned.or(over_tab.filter(|_| hands.clicked())).filter(|&w| w != eye.which) {
        eye.look_at(which, &play);
        fx.sounds.play("page");
        return;
    }

    let way = [(Up, Vec2::NEG_Y), (Down, Vec2::Y), (Left, Vec2::NEG_X), (Right, Vec2::X)].into_iter().find(|(key, _)| keys.just_pressed(*key));
    if let Some(i) = way.and_then(|(_, way)| beyond(eye.which, eye.pick, way)) {
        eye.pick = i;
        eye.follows = true;
        fx.sounds.play("ui_move");
    }

    let mut wants = keys.just_pressed(Use) || keys.just_pressed(Enter) || keys.just_pressed(Space);
    let pointer = hands.pointer().filter(|_| over_tab.is_none());
    if let Some(pointer) = pointer {
        let spot = eye.on_tree(pointer);
        let reach = (13.0 / eye.scale()).min(30.0);
        let tree = eye.which.tree();
        let under = (0..tree.nodes.len()).map(|i| (i, eye.spot(i).distance(spot))).filter(|(_, far)| *far < reach).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i);
        if hands.moved() && !hands.mouse.pressed(MouseButton::Left) && let Some(i) = under && i != eye.pick {
            eye.pick = i;
            eye.follows = false;
            fx.sounds.play("ui_move");
        }
        if hands.clicked() {
            eye.grab = Some((pointer, false));
        }
        if let Some((last, dragged)) = eye.grab {
            let moved = last - pointer;
            if dragged || moved.length() > 3.0 {
                let scale = eye.scale();
                eye.at += moved / scale;
                eye.follows = false;
                eye.grab = Some((pointer, true));
            }
            if hands.mouse.just_released(MouseButton::Left) {
                wants |= !dragged && under == Some(eye.pick);
            }
        }
    }
    if !hands.mouse.pressed(MouseButton::Left) {
        eye.grab = None;
    }

    if eye.follows {
        let target = if eye.which == Which::Great { eye.spot(eye.pick) } else { SAPLING_MIDDLE };
        let step = (target - eye.at) * (1.0 - (-7.0 * dt).exp());
        eye.at += step;
    }
    let reach = if eye.which == Which::Great { Vec2::splat(560.0) } else { Vec2::new(0.0, 60.0) };
    let room = (reach - VIEW * 0.4 / eye.scale()).max(Vec2::new(0.0, if eye.which == Which::Great { 0.0 } else { 60.0 }));
    eye.at = eye.at.clamp(-room, room);
    eye.stretch += (1.0 - eye.stretch) * (1.0 - (-11.0 * dt).exp());
    if (eye.stretch - 1.0).abs() < 0.01 {
        eye.stretch = 1.0;
    }

    let (which, i) = (eye.which, eye.pick);
    if wants && eye.sprout.is_none() {
        let way = which.tree().way(i, play.skills.taken(which));
        if eye.may_grow() && play.skills.take(which, i) {
            eye.sprout = Some((course(which, &way), 0.0));
            fx.sounds.play("plant");
        } else {
            fx.sounds.play("ui_no");
        }
    } else if keys.just_pressed(Remove) && eye.near {
        if play.unlearn(which, i) {
            let spot = eye.on_screen(eye.spot(i));
            fx.sounds.play("lift");
            fx.puff(Puff::Leaf, hands.over(spot.x, spot.y + 8.0), 8.0, 16);
            eye.stale = true;
        } else {
            fx.sounds.play("ui_no");
        }
    }
}

/// Points close together along the twigs that join these nodes, in tree steps.
fn course(which: Which, way: &[usize]) -> Vec<Vec2> {
    let tree = which.tree();
    let Some(&first) = way.first() else { return Vec::new() };
    let mut points = Vec::new();
    if tree.roots.contains(&first) && way.len() == 1 {
        let to = Vec2::from(tree.nodes[first].at);
        let from = if which == Which::Great { to * 0.25 } else { to + Vec2::Y * 18.0 };
        points.extend((0..8).map(|k| from.lerp(to, k as f32 / 8.0)));
    }
    for pair in way.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(|i| Vec2::from(tree.nodes[i].at));
        let steps = (a.distance(b) / 6.0).ceil();
        points.extend((0..steps as usize).map(|k| Vec2::from(arbor::along(tree, pair[0], pair[1], k as f32 / steps))));
    }
    points.push(tree.nodes[way[way.len() - 1]].at.into());
    points
}

/// Something taken blossoms when the light has reached it.
fn sprout(time: Res<Time>, hands: Hands, mut eye: ResMut<Eye>, runner: Option<Single<(&mut Transform, &mut Visibility), With<Runner>>>, mut fx: Fx) {
    let scale = eye.scale();
    let Some((points, age)) = &mut eye.sprout else { return };
    *age += time.delta_secs() / SPROUT_SECONDS;
    let Some(&end) = points.last() else { return };
    if *age < 1.0 {
        let spot = points[(points.len() as f32 * *age) as usize];
        if let Some(runner) = runner {
            let (mut transform, mut visibility) = runner.into_inner();
            transform.translation = (spot * scale * Vec2::new(1.0, -1.0)).extend(8.0);
            *visibility = Visibility::Inherited;
        }
        let spot = eye.on_screen(spot);
        fx.puff(Puff::Spark, hands.over(spot.x, spot.y + 2.0), 2.0, 1);
        return;
    }
    eye.sprout = None;
    eye.stale = true;
    let spot = eye.on_screen(end);
    let here = hands.over(spot.x, spot.y + 8.0);
    match eye.which.tree().nodes[eye.pick].size {
        Size::Bud => {
            fx.sounds.play("pop");
            fx.sounds.play("star1");
            fx.puff(Puff::Leaf, here, 8.0, 12);
            fx.puff(Puff::Spark, here, 8.0, 10);
        }
        Size::Blossom => {
            fx.sounds.play("discover");
            fx.puff(Puff::Steam, here, 8.0, 10);
            fx.puff(Puff::Leaf, here, 8.0, 22);
            fx.puff(Puff::Spark, here, 8.0, 26);
        }
        Size::Lantern => {
            fx.sounds.play("wish");
            fx.puff(Puff::Ember, here, 8.0, 34);
            fx.puff(Puff::Spark, here, 8.0, 34);
        }
    }
}

fn redraw(
    mut commands: Commands,
    sheets: Res<Sheets>,
    font: Res<PixelFont>,
    play: Res<Play>,
    mut eye: ResMut<Eye>,
    mut images: ResMut<Assets<Image>>,
    crown: Single<Entity, With<Crown>>,
) {
    if !std::mem::take(&mut eye.stale) {
        return;
    }
    let (which, scale) = (eye.which, eye.scale());
    let (tree, taken) = (which.tree(), play.skills.taken(which));
    let picture = arbor::paint(which, taken, scale);
    let middle = Vec2::new(picture.width as f32 / 2.0 - picture.origin.0, picture.origin.1 - picture.height as f32 / 2.0);
    let on = |spot: Vec2, z: f32| Transform::from_xyz((spot.x * scale).round(), (-spot.y * scale).round(), z);
    commands.entity(*crown).despawn_children().with_children(|crown| {
        crown.spawn((Sprite::from_image(images.add(image(picture.width, picture.height, picture.pixels))), Transform::from_translation(middle.extend(0.0))));
        crown.spawn((Aim, sheets.looping("aim", "pulse"), Transform::default()));
        crown.spawn((Runner, sheets.tagged("halo", "blossom"), Transform::default(), Visibility::Hidden));
        if which == Which::Great {
            for (b, name) in BRANCHES.into_iter().enumerate() {
                let way = Vec2::from_angle(std::f32::consts::TAU * (b as f32 / 6.0 - 0.25));
                let grown = tree.nodes.iter().any(|n| n.branch == b && taken.contains(&n.id));
                let mut stone = sheets.tagged("rune", if grown { "lit" } else { "dark" });
                if let Some(atlas) = &mut stone.texture_atlas {
                    atlas.index += b;
                }
                crown.spawn((stone, on(way * 527.0, 1.0)));
                if scale > 0.3 {
                    let color = if grown { GOLD } else { Color::srgb_u8(0x8f, 0xb4, 0xd8) };
                    let text = (Text2d::new(name), TextFont { font: font.0.clone().into(), font_size: 48.0.into(), ..default() }, TextColor(color));
                    crown.spawn((text, Anchor::CENTER_LEFT, on(way * 527.0, 1.0) * Transform::from_xyz(16.0, 0.0, 0.0).with_scale(Vec3::splat(0.25))));
                }
            }
        }
        if scale < CLOSE_ENOUGH {
            return;
        }
        let ripe = eye.may_grow() && play.skills.points(which) > 0;
        for (i, node) in tree.nodes.iter().enumerate() {
            let size = match node.size {
                Size::Bud => ["bud_shut", "bud_open", "bud_full"],
                Size::Blossom => ["blossom_shut", "blossom_open", "blossom_full"],
                Size::Lantern => ["lantern_shut", "lantern_open", "lantern_full"],
            };
            let state = if taken.contains(&node.id) { 2 } else { (ripe && tree.can_take(i, taken)) as usize };
            let feet = Vec2::from(node.at) + Vec2::new(0.0, 13.0 / scale);
            crown.spawn((sheets.looping_from("growth", size[state], i as f32 * 0.31), on(feet, 5.0)));
            if state == 2 {
                let halo = ["bud", "blossom", "lantern"][node.size as usize];
                crown.spawn((sheets.tagged("halo", halo), on(node.at.into(), 4.0)));
            }
        }
    });
}

/// Lights along the cheapest way to the chosen node.
fn trail(
    mut commands: Commands,
    time: Res<Time>,
    sheets: Res<Sheets>,
    play: Res<Play>,
    eye: Res<Eye>,
    crown: Single<Entity, With<Crown>>,
    mut lights: Query<(Entity, &Trail, &mut Sprite)>,
    mut last: Local<Option<(Which, usize, usize, usize)>>,
) {
    let taken = play.skills.taken(eye.which);
    let now = Some((eye.which, eye.pick, eye.zoom, taken.len()));
    // The tree throws the lights away when it is drawn again.
    if *last != now || lights.is_empty() && eye.sprout.is_none() {
        *last = now;
        lights.iter().for_each(|(entity, ..)| commands.entity(entity).despawn());
        let tree = eye.which.tree();
        if taken.contains(&tree.nodes[eye.pick].id) {
            return;
        }
        let way = tree.way(eye.pick, taken);
        let steps = way.iter().filter(|&&i| !taken.contains(&tree.nodes[i].id)).count();
        let color = if eye.may_grow() && play.skills.points(eye.which) as usize >= steps { GOLD } else { Color::srgb_u8(0xa9, 0xd2, 0xf0) };
        let every = (0.5 / eye.scale()).ceil() as usize;
        let scale = eye.scale();
        commands.entity(*crown).with_children(|crown| {
            for &i in way.iter().filter(|&&i| i != eye.pick && !taken.contains(&tree.nodes[i].id)) {
                let spot = eye.spot(i) * scale;
                let mut halo = sheets.tagged("halo", "blossom");
                halo.color = color;
                crown.spawn((Trail(0.0), halo, Transform::from_xyz(spot.x.round(), -spot.y.round(), 3.5).with_scale(Vec3::splat(if scale > 0.3 { 0.9 } else { 0.3 }))));
            }
            for (k, spot) in course(eye.which, &way).into_iter().enumerate().step_by(every) {
                crown.spawn((Trail(k as f32), Sprite::from_color(color, Vec2::splat(if scale > 0.3 { 2.0 } else { 1.0 })), Transform::from_xyz((spot.x * scale).round(), (-spot.y * scale).round(), 3.0)));
            }
        });
        return;
    }
    for (_, trail, mut sprite) in &mut lights {
        let wave = (trail.0 * 0.45 - time.elapsed_secs() * 7.0).sin() * 0.5 + 0.5;
        sprite.color.set_alpha(0.4 + 0.6 * wave * wave);
    }
}

fn frame(eye: Res<Eye>, mut crown: Single<&mut Transform, With<Crown>>, mut sky: Single<&mut Transform, (With<Sky>, Without<Crown>)>, aim: Option<Single<&mut Transform, (With<Aim>, Without<Sky>, Without<Crown>)>>) {
    let root = eye.on_screen(Vec2::ZERO).round();
    crown.translation = at(root.x, root.y, 2.0).translation;
    crown.scale = Vec3::new(eye.stretch, eye.stretch, 1.0);
    let drift = (-eye.at * 0.1).clamp(Vec2::splat(-60.0), Vec2::splat(60.0)).round();
    sky.translation = Vec3::new(drift.x, -drift.y, 1.0);
    if let Some(mut aim) = aim {
        let scale = eye.scale();
        let size = if scale < 0.3 { 0.5 } else if scale < CLOSE_ENOUGH { 0.75 } else { 1.0 };
        let spot = eye.spot(eye.pick) * scale;
        aim.translation = Vec3::new(spot.x.round(), -spot.y.round() - 19.5 * size, 7.0);
        aim.scale = Vec3::splat(size);
    }
}

fn float(time: Res<Time>, mut flies: Query<(&Glowfly, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (Glowfly(home, phase), mut transform) in &mut flies {
        let wander = Vec2::new((t * 0.31 + phase).sin() * 34.0 + (t * 0.83 + phase * 2.0).sin() * 9.0, (t * 0.43 + phase * 1.7).cos() * 20.0);
        let spot = *home + wander;
        transform.translation = at(spot.x, spot.y, 9.0).translation;
    }
}

/// Why a node cannot be taken, or how.
fn verdict(eye: &Eye, play: &Play, taken: &BTreeSet<u16>) -> (String, bool) {
    let tree = eye.which.tree();
    let node = &tree.nodes[eye.pick];
    if taken.contains(&node.id) {
        let crystals = play.materials(Material::Crystal);
        return match () {
            _ if !eye.near => ("It has grown. Only at the six stones it can be given back.".into(), false),
            _ if !tree.can_give_back(eye.pick, taken) => ("It has grown, and others hang on it.".into(), false),
            _ if crystals == 0 => ("It has grown. The stones want a crystal to take it back.".into(), false),
            _ => (format!("X: give it back for 1 crystal (you have {crystals})"), true),
        };
    }
    let steps = tree.way(eye.pick, taken).iter().filter(|&&i| !taken.contains(&tree.nodes[i].id)).count();
    let points = play.skills.points(eye.which) as usize;
    let cost = if steps == 1 { "1 point".to_string() } else { format!("{steps} points along the lights") };
    match () {
        _ if !eye.may_grow() => ("Not from here. Walk to the six stones and press E there.".into(), false),
        _ if steps == 1 && points > 0 => ("E or click: let it grow (1 point)".into(), true),
        _ if points == 0 => (format!("{cost}. You have none left."), false),
        _ if points < steps => (format!("{cost}. You have {points}."), false),
        _ => (format!("{cost}. Start where they begin."), false),
    }
}

type Seen = (Which, usize, u32, u32, usize, bool, u32);

fn write(
    mut commands: Commands,
    ui: Ui,
    play: Res<Play>,
    map: Res<Map>,
    player: Single<&Player>,
    eye: Res<Eye>,
    header: Single<Entity, With<Header>>,
    tabs: Single<(Entity, Option<&Children>), With<Tabs>>,
    totals: Single<(Entity, &mut Visibility), With<Totals>>,
    card: Single<(Entity, &mut Node), With<Card>>,
    mut last: Local<Option<Seen>>,
) {
    let which = eye.which;
    let taken = play.skills.taken(which);
    let (level, points) = (play.skills.level(which), play.skills.points(which));
    let node = &which.tree().nodes[eye.pick];

    let (card, mut place) = card.into_inner();
    let spot = eye.on_screen(eye.spot(eye.pick)) * 3.0;
    let beside = if spot.x < 960.0 { spot.x + 64.0 } else { spot.x - 464.0 };
    // Trees that are seen whole leave room next to them.
    let far = which != Which::Great || eye.scale() < 0.3;
    place.left = px(if far { 1028.0 } else { beside.clamp(12.0, 1028.0) });
    if far {
        place.top = px(180);
        place.bottom = auto();
    } else if spot.y < 330.0 {
        place.top = px((spot.y - 46.0).max(12.0));
        place.bottom = auto();
    } else {
        place.top = auto();
        place.bottom = px((764.0 - spot.y).clamp(150.0, 480.0));
    }

    let now = Some((which, eye.pick, level.done, points, taken.len(), eye.totals, play.materials(Material::Crystal)));
    let (tabs, drawn) = tabs.into_inner();
    if *last == now && drawn.is_some() {
        return;
    }
    *last = now;

    commands.entity(card).despawn_children().with_children(|card| {
        card.spawn(ui.text(node.name, 36.0, INK));
        let kind = match (node.size, which) {
            (Size::Bud, Which::Great) => format!("Bud on the branch of {}", BRANCHES[node.branch]),
            (Size::Bud, _) => "Bud".into(),
            (Size::Blossom, _) => "Blossom".into(),
            (Size::Lantern, _) => "Lantern: changes how you do things".into(),
        };
        card.spawn(ui.text(kind, 22.0, RUST));
        for line in node.lines() {
            card.spawn(ui.text(line, 27.0, INK));
        }
        let (text, good) = verdict(&eye, &play, taken);
        let color = if good { Color::srgb_u8(0x2f, 0x6b, 0x3a) } else { RUST };
        let sign = Node { margin: px(8).top(), padding: UiRect::axes(px(12), px(6)), ..default() };
        card.spawn((sign, BackgroundColor(color))).with_child(ui.text(text, 24.0, CREAM));
    });

    commands.entity(*header).despawn_children().with_children(|header| {
        header.spawn(Node { align_items: AlignItems::Center, column_gap: px(12), ..default() }).with_children(|row| {
            row.spawn(match which {
                Which::Great => ui.tagged("emblem", "tree", 2.0),
                Which::Of(skill) => ui.icon(skill.icon(), 2.0),
            });
            row.spawn(ui.text(which.name(), 34.0, CREAM));
            row.spawn(ui.text(format!("Level {}", level.level), 26.0, SOFT));
        });
        header.spawn(Node { column_gap: px(1), ..default() }).with_children(|row| {
            let grown = (level.done as usize * LEAVES).div_ceil(level.step as usize);
            (0..LEAVES).for_each(|i| _ = row.spawn(ui.tagged("leaflet", if i < grown { "on" } else { "off" }, 2.5)));
        });
        let full = taken.len() == which.tree().nodes.len();
        let left = match points {
            _ if full => "Everything here has grown.".into(),
            0 => format!("{} of {} to the next point", level.done, level.step),
            _ if !eye.may_grow() => format!("{points} to spend at the six stones"),
            1 => "1 point to spend".into(),
            n => format!("{n} points to spend"),
        };
        header.spawn(ui.text(left, 26.0, GOLD));
        let how = match which {
            Which::Of(skill) => format!("You get better by {}.", skill.grows_by()),
            Which::Great if eye.near => "It grows from everything you live through. The stones are listening.".into(),
            Which::Great => {
                let way = Map::bearing(player.at, map.spot(SpotKind::Stones, 0).at());
                format!("You can only spend its points at the six stones, {way} of here. The small trees below grow anywhere.")
            }
        };
        header.spawn(ui.text(how, 22.0, SOFT));
    });

    commands.entity(tabs).despawn_children().with_children(|tabs| {
        for other in Which::all() {
            let here = other == which;
            let points = play.skills.points(other);
            let face = Node { width: px(76), height: px(56), align_items: AlignItems::Center, justify_content: JustifyContent::Center, column_gap: px(6), border: px(3).all(), ..default() };
            let color = if here { Color::srgb_u8(0x5b, 0x34, 0x28) } else { INK.with_alpha(0.75) };
            tabs.spawn((Tab(other), face, BackgroundColor(color), BorderColor::all(if here { GOLD } else { PICKED }))).with_children(|tab| {
                tab.spawn(match other {
                    Which::Great => ui.tagged("emblem", "tree", 2.0),
                    Which::Of(skill) => ui.icon(skill.icon(), 2.0),
                });
                if points > 0 {
                    tab.spawn(ui.text(format!("{points}"), 28.0, GOLD));
                }
            });
        }
    });

    let (totals, mut visibility) = totals.into_inner();
    *visibility = if eye.totals { Visibility::Inherited } else { Visibility::Hidden };
    if eye.totals {
        let (stats, perks) = play.skills.sum();
        commands.entity(totals).despawn_children().with_children(|page| {
            page.spawn(ui.text("What has grown so far, on all trees together", 36.0, INK));
            if stats.is_empty() && perks.is_empty() {
                page.spawn(ui.text("Nothing yet. Every job teaches you something.", 26.0, RUST));
            }
            page.spawn(Node { flex_wrap: FlexWrap::Wrap, row_gap: px(1), column_gap: px(20), ..default() }).with_children(|list| {
                for (stat, by) in stats {
                    list.spawn(Node { width: px(510), column_gap: px(12), ..default() }).with_children(|line| {
                        line.spawn((ui.text(format!("{:.0}%", by * 100.0), 23.0, RUST), Node { width: px(52), flex_shrink: 0.0, ..default() }));
                        line.spawn((ui.text(stat.about(), 23.0, INK), Node { flex_basis: px(0), flex_grow: 1.0, ..default() }));
                    });
                }
            });
            if !perks.is_empty() {
                let names: Vec<&str> = perks.iter().map(|p| p.name()).collect();
                page.spawn(ui.text(format!("Lanterns: {}", names.join(", ")), 23.0, INK));
            }
            page.spawn(ui.text("C: back to the tree", 22.0, RUST));
        });
    }
}

/// Says that a skill has reached another level, one after the other.
fn notice(time: Res<Time>, play: Res<Play>, player: Single<&Player>, mut fx: Fx, mut known: Local<Vec<u32>>, mut waiting: Local<Vec<(Which, u32)>>, mut rest: Local<f32>) {
    let levels: Vec<u32> = Which::all().map(|w| play.skills.level(w).level).collect();
    // Another save, or the first frame.
    if known.len() != levels.len() || known.iter().zip(&levels).any(|(old, new)| old > new) {
        *known = levels;
        waiting.clear();
        return;
    }
    for ((which, old), &new) in Which::all().zip(known.iter_mut()).zip(&levels) {
        if new > *old {
            *old = new;
            if waiting.is_empty() {
                // What was done has its own words over the player first.
                *rest = rest.max(0.9);
            }
            waiting.retain(|(w, _)| *w != which);
            waiting.push((which, new));
        }
    }
    *rest -= time.delta_secs();
    if *rest > 0.0 || waiting.is_empty() {
        return;
    }
    *rest = 1.1;
    let (which, level) = waiting.remove(0);
    let sprite = match which {
        Which::Great => fx.sheets.tagged("emblem", "tree"),
        Which::Of(skill) => fx.sheets.tagged("icons", Skill::icon(skill)),
    };
    fx.lift(player.at, sprite);
    fx.text(player.at - Vec2::Y * 2.0, format!("{} {level}", which.name()), GOLD);
    fx.puff(Puff::Leaf, player.at, 20.0, 5);
    fx.sounds.play("star4");
}
