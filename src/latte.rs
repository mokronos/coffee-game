use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    sprite::Anchor,
    window::PrimaryWindow,
};
use coffee_sim::latte::{Cup, N, Pattern, Pour, Score, Star};

use crate::{PixelFont, Scene, Wallet, anim::Sheets};

const LIFT: f32 = 26.0;
const LIFT_SPEED: f32 = 5.0;
const BASE_PRICE: f32 = 4.0;

#[derive(Resource, Default)]
struct Session {
    cup: Cup,
    served: bool,
}

/// What the player is doing with the pitcher, in cup coordinates.
#[derive(Resource, Default)]
pub struct Hand {
    pub at: Vec2,
    pub pouring: bool,
    pub lifted: bool,
    pub height: f32,
}

#[derive(Resource)]
struct Surface(Handle<Image>);

#[derive(Component)]
struct Pitcher;
#[derive(Component)]
struct Stream;
#[derive(Component)]
struct Hint;
#[derive(Component)]
struct FillBar;
#[derive(Component)]
struct ResultPanel;

pub fn plugin(app: &mut App) {
    app.init_resource::<Session>()
        .init_resource::<Hand>()
        .add_systems(Startup, make_surface)
        .add_systems(OnEnter(Scene::Latte), enter)
        .add_systems(OnExit(Scene::Latte), |mut window: Single<&mut bevy::window::CursorOptions, With<PrimaryWindow>>| window.visible = true)
        .add_systems(FixedUpdate, simulate.run_if(in_state(Scene::Latte)))
        .add_systems(
            Update,
            (read_hand.run_if(not(resource_exists::<Autopilot>)), show_hand, paint, hint, keys)
                .chain()
                .run_if(in_state(Scene::Latte)),
        );
}

/// Present while a script drives the hand instead of the mouse.
#[derive(Resource)]
pub struct Autopilot;

fn make_surface(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let size = Extent3d { width: N as u32, height: N as u32, depth_or_array_layers: 1 };
    let image = Image::new(
        size,
        TextureDimension::D2,
        vec![0; N * N * 4],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    commands.insert_resource(Surface(images.add(image)));
}

fn text(font: &PixelFont, size: f32) -> impl Bundle + use<> {
    (
        TextFont { font: font.0.clone().into(), font_size: size.into(), ..default() },
        TextColor(Color::srgb_u8(0xff, 0xfa, 0xea)),
    )
}

fn enter(
    mut commands: Commands,
    sheets: Res<Sheets>,
    font: Res<PixelFont>,
    surface: Res<Surface>,
    mut cursor: Single<&mut bevy::window::CursorOptions, With<PrimaryWindow>>,
) {
    cursor.visible = false;
    commands.insert_resource(Session::default());
    commands.insert_resource(Hand::default());
    let here = DespawnOnExit(Scene::Latte);
    commands.spawn((sheets.still("table_top", 0), here.clone()));
    commands.spawn((sheets.still("cup_top", 0), Transform::from_xyz(0.0, 0.0, 1.0), here.clone()));
    commands.spawn((Sprite::from_image(surface.0.clone()), Transform::from_xyz(0.0, 0.0, 2.0), here.clone()));
    commands.spawn((
        Stream,
        Sprite::from_color(Color::srgb_u8(0xff, 0xfa, 0xea), Vec2::ONE),
        Anchor::BOTTOM_CENTER,
        Visibility::Hidden,
        Transform::from_xyz(0.0, 0.0, 3.0),
        here.clone(),
    ));
    commands.spawn((Pitcher, sheets.still("pitcher", 0), Anchor::BOTTOM_CENTER, Transform::from_xyz(0.0, 0.0, 4.0), here.clone()));
    commands.spawn((
        Hint,
        Text::default(),
        text(&font, 28.0),
        Node { position_type: PositionType::Absolute, top: px(16), left: px(20), width: px(360), ..default() },
        here.clone(),
    ));
    commands.spawn((
        Text::new("Left mouse: pour\nSpace or right mouse: lift\nE: serve    R: new cup\nEsc: back to shop"),
        text(&font, 22.0),
        Node { position_type: PositionType::Absolute, bottom: px(14), left: px(20), ..default() },
        here.clone(),
    ));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(28),
            top: percent(25),
            width: px(24),
            height: percent(50),
            border: px(3).all(),
            align_items: AlignItems::End,
            ..default()
        },
        BorderColor::all(Color::srgb_u8(0x2b, 0x1a, 0x24)),
        BackgroundColor(Color::srgb_u8(0x4a, 0x21, 0x14)),
        here,
        children![(
            FillBar,
            Node { width: percent(100), height: percent(0), ..default() },
            BackgroundColor(Color::srgb_u8(0xff, 0xfa, 0xea)),
        )],
    ));
}

fn read_hand(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut hand: ResMut<Hand>,
) {
    let (camera, transform) = *camera;
    if let Some(cursor) = window.cursor_position()
        && let Ok(world) = camera.viewport_to_world_2d(transform, cursor)
    {
        hand.at = Vec2::new(world.x, -world.y) / (N as f32 / 2.0);
    }
    hand.pouring = mouse.pressed(MouseButton::Left);
    hand.lifted = mouse.pressed(MouseButton::Right) || keys.pressed(KeyCode::Space);
}

fn simulate(time: Res<Time>, mut hand: ResMut<Hand>, mut session: ResMut<Session>) {
    let dt = time.delta_secs();
    let target = hand.lifted as u8 as f32;
    hand.height += (target - hand.height).clamp(-LIFT_SPEED * dt, LIFT_SPEED * dt);
    if session.served {
        return;
    }
    let over_cup = hand.at.length() < 0.95;
    let flow = (hand.pouring && over_cup) as u8 as f32 * (1.0 - 0.3 * hand.height);
    session.cup.step(dt, Pour { x: hand.at.x, y: hand.at.y, height: hand.height, flow });
}

fn show_hand(
    hand: Res<Hand>,
    session: Res<Session>,
    mut pitcher: Single<(&mut Transform, &mut Visibility), (With<Pitcher>, Without<Stream>)>,
    mut stream: Single<(&mut Transform, &mut Visibility, &mut Sprite), With<Stream>>,
) {
    let spot = (hand.at * Vec2::new(1.0, -1.0) * N as f32 / 2.0).round();
    let spout = spot.y + (3.0 + LIFT * hand.height).round();
    pitcher.0.translation = Vec3::new(spot.x, spout - 2.0, 4.0);
    *pitcher.1 = if session.served { Visibility::Hidden } else { Visibility::Inherited };
    let flowing = hand.pouring && !session.served && !session.cup.is_full() && hand.at.length() < 0.95;
    *stream.1 = if flowing { Visibility::Inherited } else { Visibility::Hidden };
    stream.0.translation = Vec3::new(spot.x, spot.y, 3.0);
    stream.2.custom_size = Some(Vec2::new(4.0 - (2.0 * hand.height).round(), spout - spot.y + 1.0));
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

fn paint(session: Res<Session>, surface: Res<Surface>, mut images: ResMut<Assets<Image>>) {
    let Some(mut image) = images.get_mut(&surface.0) else { return };
    let Some(data) = image.data.as_mut() else { return };
    let cup = &session.cup;
    let level = 0.9 + 0.1 * cup.fill();
    for y in 0..N {
        for x in 0..N {
            let to_cup = |i: usize| (i as f32 + 0.5) / (N as f32 / 2.0) - 1.0;
            let (cx, cy) = (to_cup(x), to_cup(y));
            let radius = cx.hypot(cy);
            let pixel = match cup.milk(x, y) {
                Some(_) if radius > level => [0xd0, 0xa1, 0x84, 0xff],
                Some(_) if radius > level - 0.035 => [0x4a, 0x21, 0x14, 0xff],
                Some(milk) => {
                    let [r, g, b] = shade(milk, cup.fill(), x, y);
                    [r, g, b, 0xff]
                }
                None => [0; 4],
            };
            data[(y * N + x) * 4..][..4].copy_from_slice(&pixel);
        }
    }
}

fn hint(
    session: Res<Session>,
    mut hint: Single<&mut Text, With<Hint>>,
    mut bar: Single<&mut Node, With<FillBar>>,
) {
    let fill = session.cup.fill();
    bar.height = percent(fill * 100.0);
    let message = match fill {
        _ if session.served => "",
        f if f < 0.35 => "Lift the pitcher and pour in circles to mix the milk in.",
        f if f < 0.85 => "Now get low. Pour in one spot for a heart, or in short stacked pours for a tulip.",
        f if f < 1.0 => "Lift again and pull straight down through the middle.",
        _ => "The cup is full. Press E to serve!",
    };
    if hint.0 != message {
        hint.0 = message.into();
    }
}

fn describe(score: &Score) -> String {
    let star = match score.star {
        Star::None => return "Plain latte".into(),
        Star::Bronze => "Bronze star",
        Star::Silver => "Silver star",
        Star::Gold => "Gold star",
        Star::Diamond => "Diamond star",
    };
    let pattern = match score.pattern {
        Pattern::Plain => "latte",
        Pattern::Blob => "milk blob",
        Pattern::Heart => "heart",
        Pattern::Tulip => "tulip",
    };
    format!("{star} {pattern}")
}

fn price(star: Star) -> u32 {
    let bonus = match star {
        Star::None => 1.0,
        Star::Bronze => 1.25,
        Star::Silver => 1.75,
        Star::Gold => 2.5,
        Star::Diamond => 4.0,
    };
    (BASE_PRICE * bonus) as u32
}

fn keys(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    sheets: Res<Sheets>,
    font: Res<PixelFont>,
    panels: Query<Entity, With<ResultPanel>>,
    mut session: ResMut<Session>,
    mut wallet: ResMut<Wallet>,
    mut next: ResMut<NextState<Scene>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(Scene::Shop);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        *session = Session::default();
        panels.iter().for_each(|panel| commands.entity(panel).despawn());
    }
    if !keys.just_pressed(KeyCode::KeyE) || session.served || session.cup.fill() < 0.3 {
        return;
    }
    session.served = true;
    let score = session.cup.score();
    let earned = price(score.star);
    wallet.0 += earned;
    let percent_of = |v: f32| (v * 100.0).round();
    commands.spawn((
        ResultPanel,
        DespawnOnExit(Scene::Latte),
        Node {
            position_type: PositionType::Absolute,
            top: px(16),
            left: px(20),
            width: px(330),
            padding: px(18).all(),
            border: px(4).all(),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            ..default()
        },
        BackgroundColor(Color::srgb_u8(0x6b, 0x3a, 0x2e)),
        BorderColor::all(Color::srgb_u8(0x2b, 0x1a, 0x24)),
        children![
            (Text::new(describe(&score)), text(&font, 34.0)),
            (Text::new(format!("+{earned} coins")), text(&font, 28.0)),
            (
                Text::new(format!(
                    "Shape {}%\nSymmetry {}%\nCentering {}%\n\nR: pour another",
                    percent_of(score.shape),
                    percent_of(score.symmetry),
                    percent_of(score.centering),
                )),
                text(&font, 22.0),
            ),
        ],
    ));
    if score.star > Star::None {
        commands.spawn((
            ResultPanel,
            DespawnOnExit(Scene::Latte),
            sheets.still("stars", score.star as usize - 1),
            Transform::from_xyz(78.0, 78.0, 5.0).with_scale(Vec3::splat(3.0)),
        ));
    }
}
