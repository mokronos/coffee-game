//! The potter's bench: choose a cup, then shape it on the turning wheel.

use bevy::{
    asset::RenderAssetUsages,
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    sprite::Anchor,
    window::PrimaryWindow,
};
use coffee_sim::pottery::{Body, CLAY_PER_POT, Glaze, Kiln, RINGS, Shape, Vessel, Wheel};

use super::{open_overlay, outcome};
use crate::{
    Mode, Play,
    controls::{Control, Controls},
    fx::{Fx, Puff},
    list::List,
    menu::quality_words,
    player::Focus,
    sound::{Loops, Sounds},
    ui::{CREAM, Caption, GOLD, LiveStars, SOFT, Ui, live_stars, lower_panel, set_text, spacer},
};

const WIDTH: usize = 200;
const HEIGHT: usize = 170;
/// Screen pixels of the scene for a wall radius of 1, and for the full height of each shape.
const RADIUS: f32 = 62.0;
const TALL: [f32; 3] = [104.0, 96.0, 74.0];
/// Where the pot stands in the scene, from its middle.
const WHEEL_TOP: Vec2 = Vec2::new(0.0, 135.0 - 200.0);

#[derive(Resource, Clone, Copy)]
struct Plan {
    shape: usize,
    body: usize,
    glaze: usize,
}

impl Plan {
    fn vessel(self, quality: f32) -> Vessel {
        Vessel { shape: Shape::ALL[self.shape], body: Body::ALL[self.body], glaze: Glaze::ALL[self.glaze], quality }
    }
}

#[derive(Resource)]
struct Throwing {
    wheel: Wheel,
    width: f32,
    spin: f32,
    done: bool,
}

#[derive(Resource)]
struct Clay(Handle<Image>);
#[derive(Component)]
struct Choices;

pub fn plugin(app: &mut App) {
    app.insert_resource(Plan { shape: 1, body: 0, glaze: 0 })
        .add_systems(Startup, make_clay)
        .add_systems(OnEnter(Mode::Potter), open)
        .add_systems(Update, (choose, show).chain().run_if(in_state(Mode::Potter)))
        .add_systems(OnEnter(Mode::Throw), enter)
        .add_systems(Update, (shape, paint).chain().run_if(in_state(Mode::Throw)));
}

fn make_clay(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let size = Extent3d { width: WIDTH as u32, height: HEIGHT as u32, depth_or_array_layers: 1 };
    let image = Image::new(size, TextureDimension::D2, vec![0; WIDTH * HEIGHT * 4], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
    commands.insert_resource(Clay(images.add(image)));
}

fn open(mut commands: Commands, ui: Ui, mut list: ResMut<List>) {
    *list = List::new(4);
    commands.spawn((DespawnOnExit(Mode::Potter), Choices, ui.window(820.0, 520.0)));
}

fn choose(controls: Res<Controls>, mut list: ResMut<List>, mut plan: ResMut<Plan>, mut play: ResMut<Play>, mut next: ResMut<NextState<Mode>>, mut sounds: Sounds) {
    if controls.just_pressed(Control::Back) {
        sounds.play("ui_no");
        next.set(Mode::World);
        return;
    }
    let sideways = controls.just_pressed(Control::Right) as usize + 11 * controls.just_pressed(Control::Left) as usize;
    let taken = list.chosen().is_some();
    if list.row == 3 {
        if taken {
            let Vessel { body, glaze, .. } = plan.vessel(0.0);
            let ready = play.take_clay(body, glaze);
            sounds.play(if ready { "ui_yes" } else { "ui_no" });
            if ready {
                next.set(Mode::Throw);
            }
        }
        return;
    }
    let step = if taken { 1 } else { sideways };
    if step == 0 {
        return;
    }
    sounds.play("ui_move");
    // 11 is one step back for 2, 3 and 4 choices.
    match list.row {
        0 => plan.shape = (plan.shape + step) % 3,
        1 => plan.body = (plan.body + step) % 2,
        _ => plan.glaze = (plan.glaze + step) % 4,
    }
    list.set_changed();
}

fn show(mut commands: Commands, ui: Ui, plan: Res<Plan>, play: Res<Play>, panel: Single<(Entity, Ref<Choices>)>) {
    if !plan.is_changed() && !panel.1.is_added() {
        return;
    }
    let cup = plan.vessel(1.0);
    let have = |material| play.materials(material);
    let glaze = match cup.glaze.material() {
        Some(material) => format!("1 {}, you have {}", material.name().to_lowercase(), have(material)),
        None => "clear, costs nothing".into(),
    };
    let clay = format!("{CLAY_PER_POT} {}, you have {}", cup.body.material().name().to_lowercase(), have(cup.body.material()));
    let problem = match () {
        _ if play.kiln.is_finished() => Some("The kiln is full of finished cups. Open it first."),
        _ if play.kiln.is_burning() => Some("The kiln is burning. Come back when it has cooled down."),
        _ if play.kiln.pots.len() >= Kiln::ROOM => Some("The kiln is full. Light it first."),
        _ if have(cup.body.material()) < CLAY_PER_POT => Some("Not enough clay. Dig some at the bank, it's just south-east of here."),
        _ if !play.can_throw(cup.body, cup.glaze) => Some("Something for this glaze is missing."),
        _ => None,
    };
    commands.entity(panel.0).despawn_children().with_children(|panel| {
        panel.spawn(ui.text("At the potter's wheel", 38.0, CREAM));
        panel.spawn(Node { column_gap: px(30), align_items: AlignItems::Center, margin: px(10).vertical(), ..default() }).with_children(|head| {
            head.spawn(ui.picture("wares", cup.frame(), 7.0));
            head.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() }).with_children(|column| {
                column.spawn(ui.text(format!("A {}", cup.name()), 32.0, GOLD));
                column.spawn(ui.text(cup.shape.about(), 25.0, SOFT));
                column.spawn(ui.text(format!("Worth up to {} coins at the market.", cup.price()), 25.0, SOFT));
                column.spawn(ui.text(format!("{} of {} waiting in the kiln", play.kiln.pots.len(), Kiln::ROOM), 25.0, SOFT));
            });
        });
        let rows = [("Shape", cup.shape.name().to_string(), cup.shape.about().to_string()), ("Clay", cup.body.name().into(), clay), ("Glaze", cup.glaze.name().into(), glaze)];
        for (i, (name, value, note)) in rows.into_iter().enumerate() {
            ui.row(panel, i).with_children(|row| {
                row.spawn((Node { width: px(110), ..default() }, children![ui.text(name, 30.0, CREAM)]));
                row.spawn((Node { width: px(230), ..default() }, children![ui.text(format!("< {value} >"), 30.0, GOLD)]));
                row.spawn(ui.text(note, 24.0, SOFT));
            });
        }
        ui.row(panel, 3).with_children(|row| {
            row.spawn(ui.text(problem.unwrap_or("Sit down at the wheel"), 30.0, if problem.is_some() { SOFT } else { CREAM }));
        });
        panel.spawn(spacer());
        panel.spawn(ui.text("W/S: choose    A/D: change    E: start    Esc: leave", 22.0, SOFT));
    });
}

fn enter(mut commands: Commands, ui: Ui, plan: Res<Plan>, clay: Res<Clay>, camera: Single<Entity, With<Camera2d>>, mut focus: ResMut<Focus>) {
    focus.on = None;
    let cup = plan.vessel(0.0);
    commands.insert_resource(Throwing { wheel: Wheel::new(cup.shape, cup.body), width: 0.6, spin: 0.0, done: false });
    open_overlay(&mut commands, *camera, Mode::Throw).with_children(|scene| {
        scene.spawn((ui.sheets.still("wheel_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        scene.spawn((Sprite::from_image(clay.0.clone()), Anchor::BOTTOM_CENTER, Transform::from_translation(WHEEL_TOP.extend(1.0))));
    });
    commands.spawn((DespawnOnExit(Mode::Throw), lower_panel(&ui))).with_children(|panel| {
        panel.spawn((Caption, ui.text("", 30.0, CREAM)));
        live_stars(panel, &ui);
        panel.spawn(ui.text("Keep your hands on the dotted line. Move the mouse in and out, or use A/D.", 23.0, SOFT));
    });
}

fn shape(
    time: Res<Time>,
    controls: Res<Controls>,
    motion: Res<AccumulatedMouseMotion>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    plan: Res<Plan>,
    ui: Ui,
    mut game: ResMut<Throwing>,
    mut play: ResMut<Play>,
    mut caption: Single<&mut Text, With<Caption>>,
    mut stars: LiveStars,
    mut loops: ResMut<Loops>,
    #[cfg(feature = "dev")] eyes: Option<ResMut<crate::demo::Eyes>>,
    mut fx: Fx,
) {
    if game.done {
        return;
    }
    let dt = time.delta_secs();
    let keys = controls.pressed(Control::Right) as i8 - controls.pressed(Control::Left) as i8;
    game.width += keys as f32 * dt * 0.55;
    let (camera, view) = *camera;
    if motion.delta != Vec2::ZERO
        && keys == 0
        && let Some(world) = window.cursor_position().and_then(|c| camera.viewport_to_world_2d(view, c).ok())
    {
        game.width = (world.x - view.translation().x).abs() / RADIUS;
    }
    game.width = game.width.clamp(0.2, 1.1);
    game.spin += dt * 9.0;
    let width = game.width;
    game.wheel.step(dt, width);
    loops.want("wheel_spin", 0.8);
    let wheel = &game.wheel;
    stars.show(wheel.score());
    let off = width - wheel.shape.radius(wheel.hands());
    #[cfg(feature = "dev")]
    if let Some(mut eyes) = eyes {
        eyes.0 = off;
    }
    let left = coffee_sim::pottery::PASSES - 1 - wheel.pass();
    let words = match off {
        _ if wheel.wobble > 0.12 && wheel.wobble > 0.5 * off.abs() => "Slowly! Hasty hands make it wobble",
        o if o > 0.09 => "Too wide, press in a little",
        o if o < -0.09 => "Too narrow, let it open up",
        _ => match left {
            0 => "Last pull. Steady...",
            1 => "Lovely. One more pull after this",
            _ => "Lovely, keep following the line",
        },
    };
    set_text(&mut caption, words);
    if !game.wheel.is_done() {
        return;
    }
    game.done = true;
    let score = game.wheel.score();
    let cup = plan.vessel(score);
    play.kiln.pots.push(cup);
    let eye = view.translation();
    fx.puff(Puff::Spark, Vec2::new(eye.x, -(eye.y + WHEEL_TOP.y)), 50.0, 24);
    let why = match () {
        _ if game.wheel.wobble > 0.15 => "Quick movements made it wobble. ",
        _ if game.wheel.likeness() < 0.75 => "The wall is a bit off the line. ",
        _ => "",
    };
    let light = if play.kiln.pots.len() == 1 { "It waits in the kiln. Light it with 2 wood, it has room for more." } else { "It waits in the kiln with the others." };
    outcome(&mut fx.commands, &ui, Mode::Throw, None, &format!("A {}", cup.name()), score, &format!("{} {why}{light}", quality_words(score)));
}

const EARTH: [[u8; 3]; 5] = [[0x6b, 0x3a, 0x2e], [0x96, 0x57, 0x3a], [0xb9, 0x76, 0x4b], [0xd2, 0x95, 0x64], [0xe8, 0xb5, 0x82]];
const WHITE: [[u8; 3]; 5] = [[0x9a, 0x8f, 0x9e], [0xc3, 0xb8, 0xbd], [0xdf, 0xd6, 0xd2], [0xf2, 0xeb, 0xe2], [0xff, 0xfa, 0xf2]];
const SKIN: [[u8; 3]; 3] = [[0xb9, 0x6a, 0x4c], [0xe3, 0xa0, 0x78], [0xf6, 0xc4, 0x9c]];

/// Draws the clay, the outline to follow and both hands.
fn paint(game: Res<Throwing>, plan: Res<Plan>, clay: Res<Clay>, mut images: ResMut<Assets<Image>>) {
    let Some(mut image) = images.get_mut(&clay.0) else { return };
    let Some(data) = image.data.as_mut() else { return };
    data.fill(0);
    let mut put = |x: i32, y: i32, [r, g, b]: [u8; 3], alpha: u8| {
        if (0..WIDTH as i32).contains(&x) && (0..HEIGHT as i32).contains(&y) {
            data[((HEIGHT as i32 - 1 - y) as usize * WIDTH + x as usize) * 4..][..4].copy_from_slice(&[r, g, b, alpha]);
        }
    };
    let wheel = &game.wheel;
    let tones = if plan.body == 0 { EARTH } else { WHITE };
    let middle = WIDTH as i32 / 2;
    let tall = TALL[plan.shape];
    let height = (tall * wheel.height()) as i32;
    let radius_at = |k: f32| {
        let at = k.clamp(0.0, 1.0) * (RINGS - 1) as f32;
        let i = (at as usize).min(RINGS - 2);
        wheel.radius[i] + (wheel.radius[i + 1] - wheel.radius[i]) * (at - i as f32)
    };
    let shake = |y: i32| (wheel.wobble * 26.0 * (game.spin * 1.3 + y as f32 * 0.05).sin()).round() as i32;
    let shade = |across: f32| match across {
        a if a < -0.82 => 1,
        a if a < -0.6 => 3,
        a if a < -0.3 => 4,
        a if a < 0.25 => 3,
        a if a < 0.68 => 2,
        _ => 1,
    };
    for y in 0..height {
        let half = radius_at(y as f32 / height as f32) * RADIUS;
        let half_px = half.round() as i32;
        let groove = (y as f32 * 0.55 + (game.spin * 0.7).sin()).sin() > 0.72;
        for x in -half_px..=half_px {
            let across = x as f32 / half.max(1.0);
            let streak = (across.asin() * 2.0 + game.spin + y as f32 * 0.16).sin() > 0.93;
            let mut tone = shade(across);
            if groove || streak {
                tone = tone.max(1) - 1;
            }
            let edge = x.abs() == half_px || y == 0;
            put(middle + x + shake(y), y, if edge { [0x3a, 0x1f, 0x28] } else { tones[tone] }, 255);
        }
    }
    // The opening on top.
    let rim = radius_at(1.0) * RADIUS;
    let depth = (rim * 0.2).max(3.0);
    for dy in -(depth as i32)..=depth as i32 {
        let half = rim * (1.0 - (dy as f32 / depth).powi(2)).max(0.0).sqrt();
        let inner = (rim - 5.0) * (1.0 - (dy as f32 / (depth - 1.5).max(1.0)).powi(2)).max(0.0).sqrt();
        for x in -(half as i32)..=half as i32 {
            let color = if (x.abs() as f32) < inner { tones[(dy > 0) as usize] } else { tones[4] };
            put(middle + x + shake(height), height + dy, color, 255);
        }
    }
    if game.done {
        return;
    }
    let goal_height = tall as i32;
    for y in (0..goal_height).filter(|y| y / 3 % 2 == 0) {
        // The line belongs to the height that the wall has right now, so that the hands can follow it.
        let half = (wheel.shape.radius(y as f32 / goal_height as f32) * RADIUS).round() as i32;
        let at = y * height / goal_height;
        for side in [-1, 1] {
            put(middle + side * half, at, [0xff, 0xe5, 0x8a], 255);
            put(middle + side * (half + side.signum()), at, [0xff, 0xe5, 0x8a], 160);
        }
    }
    let grip = (height as f32 * wheel.hands()) as i32;
    let reach = (wheel.width * RADIUS).round() as i32;
    for side in [-1, 1] {
        for dy in -9i32..=9 {
            for dx in 0i32..=30 {
                let palm = ((dx - 9) as f32 / 10.0).powi(2) + (dy as f32 / 9.5).powi(2) <= 1.0;
                let arm = dx > 9 && (dy + 1 + (dx - 9) / 4).abs() <= 5;
                if palm || arm {
                    let edge = palm && !arm && ((dx - 9) as f32 / 9.0).powi(2) + (dy as f32 / 8.5).powi(2) > 1.0;
                    let finger = palm && dx < 9 && dy.rem_euclid(5) == 0;
                    let sleeve = dx > 22;
                    let color = match () {
                        _ if edge => [0x3a, 0x1f, 0x28],
                        _ if sleeve => [0x2f, 0x7f, 0x7a],
                        _ if finger => SKIN[0],
                        _ if dy > 2 => SKIN[2],
                        _ => SKIN[1],
                    };
                    put(middle + side * (reach + 1 + dx), grip + dy + 4, color, 255);
                }
            }
        }
    }
}
