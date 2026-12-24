//! Milk into the cup, seen from above, with a sketchbook next to it that shows how it could look.

use bevy::{prelude::*, sprite::Anchor, window::PrimaryWindow};
use coffee_text::{self as text, tr};
use coffee_sim::{
    brew::CUP,
    latte::{FRAMES, N, Pattern, Pour, SKETCH, Star, Surface},
};

use super::{Bench, Held};
use crate::{
    Eye, Mode,
    controls::Control,
    fx::{Fx, Puff},
    games::{
        open_overlay,
        scene::{Hands, Remarks, at, canvas, footer, node, paint, stage},
    },
    sound::Loops,
    ui::{CREAM, INK, RUST, Ui, set_text},
};

const LIFT: f32 = 26.0;
const LIFT_SPEED: f32 = 5.0;
const MIDDLE: Vec2 = Vec2::new(286.0, 135.0);
const RADIUS: f32 = N as f32 / 2.0;
const BOOK: Vec2 = Vec2::new(18.0, 34.0);
const PAGE: (usize, usize) = (116, 150);
/// How long the finished picture stays before it is poured again.
const REST: f32 = 2.6;

#[derive(Resource, Default)]
struct Session {
    surface: Option<Surface>,
    from: f32,
    served: bool,
}

/// What the player is doing with the pitcher, in cup coordinates.
#[derive(Resource, Default)]
pub struct Hand {
    pub at: Vec2,
    pub pouring: bool,
    pub lifted: bool,
    height: f32,
}

/// The open page of the sketchbook, and how long it has been looked at.
#[derive(Resource, Default)]
struct Book {
    page: usize,
    time: f32,
}

#[derive(Resource)]
struct Pictures {
    cup: Handle<Image>,
    page: Handle<Image>,
}

#[derive(Component)]
struct Pitcher;
#[derive(Component)]
struct Stream;
#[derive(Component)]
struct FillBar;
#[derive(Component)]
struct PageName;
#[derive(Component)]
struct PageNote;

/// Present while a script drives the hand instead of the mouse.
#[derive(Resource)]
pub struct Autopilot;

pub fn plugin(app: &mut App) {
    app.init_resource::<Session>()
        .init_resource::<Hand>()
        .init_resource::<Book>()
        .add_systems(Startup, |mut commands: Commands, mut images: ResMut<Assets<Image>>| {
            let (cup, page) = (canvas(&mut images, N, N), canvas(&mut images, PAGE.0, PAGE.1));
            commands.insert_resource(Pictures { cup, page });
        })
        .add_systems(OnEnter(Mode::Pour), enter)
        .add_systems(OnExit(Mode::Pour), |mut window: Single<&mut bevy::window::CursorOptions, With<PrimaryWindow>>| window.visible = true)
        .add_systems(FixedUpdate, simulate.run_if(in_state(Mode::Pour)))
        .add_systems(Update, (read_hand.run_if(not(resource_exists::<Autopilot>)), show_hand, show_cup, leaf, serve).chain().run_if(in_state(Mode::Pour)));
}

fn enter(
    mut commands: Commands,
    ui: Ui,
    bench: Res<Bench>,
    pictures: Res<Pictures>,
    camera: Single<Entity, With<Eye>>,
    mut book: ResMut<Book>,
    mut cursor: Single<&mut bevy::window::CursorOptions, With<PrimaryWindow>>,
) {
    cursor.visible = false;
    book.time = 0.0;
    let Held::Milk(milk) = bench.held else { return };
    let from = (bench.cup.volume() / CUP).min(0.95);
    commands.insert_resource(Session { surface: Some(Surface::new(from, milk.foam)), from, served: false });
    commands.insert_resource(Hand::default());
    open_overlay(&mut commands, *camera, Mode::Pour).with_children(|scene| {
        let on_cup = |z| at(MIDDLE.x, MIDDLE.y, z);
        scene.spawn((ui.sheets.still("table_top", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        scene.spawn((ui.sheets.still("cup_top", 0), on_cup(1.0)));
        scene.spawn((Sprite::from_image(pictures.cup.clone()), on_cup(2.0)));
        scene.spawn((ui.sheets.still("sketchbook", 0), Anchor::TOP_LEFT, at(BOOK.x, BOOK.y, 1.0)));
        scene.spawn((Sprite::from_image(pictures.page.clone()), Anchor::TOP_LEFT, at(BOOK.x + 18.0, BOOK.y + 25.0, 1.1)));
        scene.spawn((Stream, Sprite::from_color(Color::srgb_u8(0xff, 0xfa, 0xea), Vec2::ONE), Anchor::BOTTOM_CENTER, Visibility::Hidden, on_cup(3.0)));
        scene.spawn((Pitcher, ui.sheets.still("pitcher", 0), Anchor::BOTTOM_CENTER, on_cup(4.0)));
    });
    stage(&mut commands, Mode::Pour).with_children(|stage| {
        stage.spawn(Node { justify_content: JustifyContent::Center, ..node(BOOK.x + 18.0, BOOK.y + 26.0, 116.0, 16.0) }).with_child((PageName, ui.text("", 40.0, INK)));
        stage.spawn(node(BOOK.x + 24.0, BOOK.y + 142.0, 70.0, 30.0)).with_child((PageNote, ui.text("", 27.0, RUST)));
        let glass = Node { border: px(3).all(), align_items: AlignItems::End, ..node(442.0, 68.0, 9.0, 134.0) };
        stage.spawn((glass, BorderColor::all(INK), BackgroundColor(Color::srgb_u8(0x4a, 0x21, 0x14)))).with_child((FillBar, Node { width: percent(100), height: percent(0), ..default() }, BackgroundColor(CREAM)));
        footer(stage, &ui, tr!("pour-keys"));
    });
}

fn read_hand(time: Res<Time>, hands: Hands, mut hand: ResMut<Hand>) {
    if hands.moved()
        && let Some(p) = hands.pointer()
    {
        hand.at = (p - MIDDLE) / RADIUS;
    }
    hand.at = (hand.at + hands.arrows() * 0.9 * time.delta_secs()).clamp_length_max(2.6);
    hand.pouring = hands.held();
    hand.lifted = hands.mouse.pressed(MouseButton::Right) || hands.keys.pressed(Control::Sprint);
}

fn simulate(time: Res<Time>, mut hand: ResMut<Hand>, mut session: ResMut<Session>) {
    let dt = time.delta_secs();
    let target = hand.lifted as u8 as f32;
    hand.height += (target - hand.height).clamp(-LIFT_SPEED * dt, LIFT_SPEED * dt);
    let served = session.served;
    let Some(surface) = session.surface.as_mut().filter(|_| !served) else { return };
    let flow = (hand.pouring && hand.at.length() < 0.95) as u8 as f32;
    surface.step(dt, Pour { x: hand.at.x, y: hand.at.y, height: hand.height, flow });
}

fn show_hand(
    hand: Res<Hand>,
    session: Res<Session>,
    mut loops: ResMut<Loops>,
    mut pitcher: Single<(&mut Transform, &mut Visibility), (With<Pitcher>, Without<Stream>)>,
    mut stream: Single<(&mut Transform, &mut Visibility, &mut Sprite), With<Stream>>,
) {
    let spot = (MIDDLE + hand.at * RADIUS).round();
    let spout = spot.y - (3.0 + LIFT * hand.height).round();
    pitcher.0.translation = at(spot.x, spout + 2.0, 4.0).translation;
    pitcher.1.set_if_neq(if session.served { Visibility::Hidden } else { Visibility::Inherited });
    let flowing = hand.pouring && !session.served && hand.at.length() < 0.95 && session.surface.as_ref().is_some_and(|s| !s.is_full());
    if flowing {
        loops.want("milk", 0.7);
    }
    stream.1.set_if_neq(if flowing { Visibility::Inherited } else { Visibility::Hidden });
    stream.0.translation = at(spot.x, spot.y, 3.0).translation;
    stream.2.custom_size = Some(Vec2::new(4.0 - (2.0 * hand.height).round(), spot.y - spout + 1.0));
}

const BAYER: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

/// Milk shades from bare crema to pure foam; the crema itself lightens as milk mixes in.
fn shade(milk: f32, fill: f32, x: usize, y: usize) -> [u8; 3] {
    const CREMA: [[u8; 3]; 4] = [[0x5a, 0x2a, 0x17], [0x7a, 0x3f, 0x1f], [0x98, 0x57, 0x2a], [0xa9, 0x68, 0x35]];
    const FOAM: [[u8; 3]; 4] = [[0xcf, 0x8f, 0x4f], [0xe3, 0xb9, 0x80], [0xf6, 0xe0, 0xba], [0xff, 0xfa, 0xea]];
    let dither = BAYER[y % 4][x % 4] / 16.0;
    if milk < 0.2 {
        return CREMA[((fill * 7.0 + dither * 0.8) as usize).min(3)];
    }
    FOAM[(((milk - 0.2) / 0.65 * 3.0 + dither * 0.5) as usize).min(3)]
}

fn show_cup(session: Res<Session>, pictures: Res<Pictures>, mut images: ResMut<Assets<Image>>, mut bar: Single<&mut Node, With<FillBar>>) {
    let Some(surface) = &session.surface else { return };
    let fill = surface.fill();
    bar.height = percent(fill * 100.0);
    // A fuller cup shows a wider surface.
    let level = 0.8 + 0.2 * fill;
    paint(&mut images, &pictures.cup, |x, y| {
        let to_cup = |i: usize| (i as f32 + 0.5) / RADIUS - 1.0;
        let radius = to_cup(x).hypot(to_cup(y));
        match surface.milk(x, y) {
            Some(_) if radius > level => [0xd0, 0xa1, 0x84, 0xff],
            Some(_) if radius > level - 0.035 => [0x4a, 0x21, 0x14, 0xff],
            Some(milk) => {
                let [r, g, b] = shade(milk, fill, x, y);
                [r, g, b, 0xff]
            }
            None => [0; 4],
        }
    });
}

/// The sketchbook: the picture pours itself, with a dot for the jug. A filled dot is low, a ring is high.
fn leaf(
    time: Res<Time>,
    hands: Hands,
    pictures: Res<Pictures>,
    mut book: ResMut<Book>,
    mut images: ResMut<Assets<Image>>,
    mut name: Single<&mut Text, (With<PageName>, Without<PageNote>)>,
    mut note: Single<&mut Text, With<PageNote>>,
    mut fx: Fx,
) {
    book.time += time.delta_secs();
    if hands.keys.just_pressed(Control::Swap) {
        *book = Book { page: (book.page + 1) % Pattern::ALL.len(), time: 0.0 };
        fx.sounds.play("page");
    }
    let pattern = Pattern::ALL[book.page];
    if book.time > pattern.seconds() + REST {
        book.time = 0.0;
    }
    let jug = pattern.hand(book.time);
    set_text(&mut name, text::name("pattern", pattern.name()));
    set_text(&mut note, match jug {
        Some(jug) if jug.flow == 0.0 => "wait",
        Some(jug) if jug.height > 0.5 => tr!("pour-high"),
        Some(_) => tr!("pour-low"),
        None => tr!("pour-like-this"),
    });
    let film = pattern.frame(((book.time / pattern.seconds()).min(1.0) * (FRAMES - 1) as f32) as usize);
    let done = pattern.frame(FRAMES - 1);
    let cup = |picture: &[u8], dx: f32, dy: f32, radius: f32| {
        let distance = dx.hypot(dy) / radius;
        if distance > 1.0 {
            return None;
        }
        if distance > 1.0 - 1.6 / radius {
            return Some([0x4a, 0x2a, 0x24, 0xff]);
        }
        let to = |v: f32| (((v / radius + 1.0) / 2.0 * SKETCH as f32) as usize).min(SKETCH - 1);
        let milk = picture[to(dy) * SKETCH + to(dx)];
        Some(if milk > 120 { [0xff, 0xfb, 0xee, 0xff] } else if milk > 50 { [0xdd, 0xb0, 0x7c, 0xff] } else { [0xa5, 0x66, 0x3a, 0xff] })
    };
    paint(&mut images, &pictures.page, |x, y| {
        let (dx, dy) = (x as f32 + 0.5 - 58.0, y as f32 + 0.5 - 66.0);
        if let Some(jug) = jug {
            let distance = (dx - jug.x * 46.0).hypot(dy - jug.y * 46.0);
            let marked = if jug.height > 0.5 { (3.5..5.5).contains(&distance) } else { distance < 3.6 };
            if marked && jug.flow > 0.0 {
                return [0x2c, 0x6a, 0x86, 0xff];
            }
        }
        cup(film, dx, dy, 46.0).or_else(|| cup(done, dx - 38.0, dy - 64.0, 17.0)).unwrap_or([0; 4])
    });
}

fn serve(
    mut commands: Commands,
    hands: Hands,
    ui: Ui,
    overlay: Single<Entity, With<super::super::Overlay>>,
    mut session: ResMut<Session>,
    mut bench: ResMut<Bench>,
    mut next: ResMut<NextState<Mode>>,
    mut remarks: Remarks,
    mut fx: Fx,
) {
    if !hands.keys.any_just_pressed([Control::Use, Control::Enter]) {
        return;
    }
    let Held::Milk(milk) = bench.held else {
        next.set(Mode::Bench);
        return;
    };
    let Some(surface) = &session.surface else { return };
    let poured = surface.fill() - session.from;
    if poured < 0.03 {
        next.set(Mode::Bench);
        return;
    }
    let score = surface.score();
    session.served = true;
    bench.cup.pour_milk(milk, poured * CUP, score.star);
    (bench.held, bench.milk) = (Held::Nothing, None);
    let Some(pattern) = score.pattern else {
        fx.sounds.play("cup_down");
        remarks.say(tr!("pour-plain"));
        return;
    };
    let picture = text::name("pattern", pattern.name());
    remarks.say(&if score.star == Star::None { tr!("pour-picture", picture = picture) } else { tr!("pour-star", picture = picture, star = text::name("star", score.star)) });
    fx.sounds.play(["star1", "star2", "star3", "star4", "star5"][score.star as usize]);
    if score.star > Star::None {
        fx.puff(Puff::Spark, hands.over(MIDDLE.x, MIDDLE.y), 0.0, 20);
        let star = (ui.sheets.still("stars", score.star as usize - 1), at(MIDDLE.x + 82.0, MIDDLE.y - 76.0, 8.0).with_scale(Vec3::splat(3.0)));
        commands.entity(*overlay).with_child(star);
    }
}
