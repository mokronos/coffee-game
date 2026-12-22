//! The copper pot in hot sand: push it down and it heats up, lift it and it calms down.

use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::{
    beans::Form,
    brew::{Extra, POT, RISEN},
};

use super::{Bench, Held, ground_color};
use crate::{
    Mode,
    controls::Control,
    fx::{Fx, Puff},
    games::{
        open_overlay,
        scene::{Hands, Remarks, at, canvas, footer, grain, mix, paint, rect, stage},
    },
    sound::Loops,
    ui::Ui,
};

const SIZE: (usize, usize) = (204, 98);
const LEFT: f32 = 178.0;
const AXIS: i32 = 62;
const BRIM: usize = 6;
/// Half width of the pot inside, from the brim down to the floor.
const WIDTHS: [u8; 79] = [
    30, 29, 29, 28, 28, 27, 27, 27, 26, 26, 26, 25, 24, 23, 23, 23, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 23, 23, 23, 23, 24, 25, 26, 27, 28, 30, 30, 31, 31, 32, 34, 35, 37, 38, 38, 39, 39, 40, 41, 42, 43, 43, 44, 44,
    44, 44, 45, 45, 45, 45, 46, 46, 46, 46, 46, 46, 46, 45, 45, 45, 45, 45, 45, 45, 45, 44, 44, 44,
];

#[derive(Resource)]
struct Brew(Handle<Image>);
#[derive(Component)]
struct Pot;
#[derive(Component)]
struct Tap;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, |mut commands: Commands, mut images: ResMut<Assets<Image>>| commands.insert_resource(Brew(canvas(&mut images, SIZE.0, SIZE.1))))
        .add_systems(OnEnter(Mode::Sand), enter)
        .add_systems(Update, (cook, show).chain().run_if(in_state(Mode::Sand)));
}

fn enter(mut commands: Commands, ui: Ui, brew: Res<Brew>, camera: Single<Entity, With<Camera2d>>) {
    open_overlay(&mut commands, *camera, Mode::Sand).with_children(|scene| {
        scene.spawn((ui.sheets.still("stove_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        scene.spawn((Pot, ui.sheets.still("pot_big", 0), Anchor::TOP_LEFT, at(LEFT, 78.0, 1.0))).with_child((Sprite::from_image(brew.0.clone()), Anchor::TOP_LEFT, Transform::from_xyz(0.0, 0.0, 0.1)));
        scene.spawn((Tap, rect(Color::srgb_u8(0xa9, 0xdc, 0xe6), 237.0, 0.0, 5.0, 100.0, 1.5), Visibility::Hidden));
        scene.spawn((ui.sheets.still("sand_front", 0), Anchor::TOP_LEFT, at(32.0, 170.0, 3.0)));
    });
    stage(&mut commands, Mode::Sand).with_children(|stage| footer(stage, &ui, "Hold Space or left mouse: push it into the sand    Hold W or right mouse: water    E: pour it out    Esc: back"));
}

fn cook(
    time: Res<Time>,
    hands: Hands,
    mut bench: ResMut<Bench>,
    mut next: ResMut<NextState<Mode>>,
    mut tap: Single<&mut Visibility, With<Tap>>,
    mut loops: ResMut<Loops>,
    mut remarks: Remarks,
    mut fx: Fx,
) {
    let dt = time.delta_secs();
    let pot = &mut bench.pot;
    if hands.keys.any_just_pressed([Control::Use, Control::Enter]) {
        if let Some(coffee) = pot.finish() {
            bench.held = Held::Coffee(coffee);
            bench.pot = Default::default();
            bench.on = super::Tool::Cup;
            fx.sounds.play("pour_out");
        }
        next.set(Mode::Bench);
        return;
    }
    let pouring = hands.second() && pot.water < POT;
    tap.set_if_neq(if pouring { Visibility::Inherited } else { Visibility::Hidden });
    if pouring {
        pot.fill(dt);
        loops.want("kettle_pour", 0.8);
    }
    let (rises, foam) = (pot.rises, pot.foam);
    let over = pot.advance(dt, hands.held());
    let brim = 78.0 + 54.0 * pot.depth + 6.0;
    if over {
        fx.sounds.play("boil_over");
        fx.shake.0 = 0.5;
        fx.puff(Puff::Soil, hands.over(LEFT + 36.0, brim + 20.0), 10.0, 14);
        fx.puff(Puff::Steam, hands.over(LEFT + 62.0, brim), 0.0, 12);
        remarks.say("Over the edge! The sand hisses.");
    }
    if foam <= RISEN && pot.foam > RISEN {
        fx.sounds.play("foam_rise");
    }
    if pot.rises > rises {
        fx.puff(Puff::Steam, hands.over(LEFT + 62.0, brim), 0.0, 4);
    }
    if pot.heat > 90.0 {
        loops.want("boil", ((pot.heat - 90.0) / 10.0).clamp(0.2, 1.0) * 0.8);
    }
    if pot.water > 5.0 && fx.dice.0.unit() < (pot.heat - 55.0) / 45.0 * 0.12 {
        let aside = fx.dice.0.range(-16.0, 16.0);
        fx.puff(Puff::Steam, hands.over(LEFT + 62.0 + aside, brim), 0.0, 1);
    }
}

/// How many pixels deep the pot is filled.
fn level(water: f32) -> usize {
    let area = |w: u8| (w as f32).powi(2);
    let whole: f32 = WIDTHS.iter().map(|&w| area(w)).sum();
    let mut left = water / POT * whole * 0.86;
    let rows = WIDTHS.iter().rev().take_while(|&&w| {
        left -= area(w);
        left > 0.0
    });
    rows.count()
}

fn show(time: Res<Time>, bench: Res<Bench>, brew: Res<Brew>, mut images: ResMut<Assets<Image>>, mut place: Single<&mut Transform, With<Pot>>) {
    let pot = &bench.pot;
    let now = time.elapsed_secs();
    let shiver = if pot.heat > 98.0 && pot.water > 5.0 { (now * 40.0).sin() * 0.6 } else { 0.0 };
    place.translation = at(LEFT + shiver.round(), (78.0 + 54.0 * pot.depth).round(), 1.0).translation;
    let floor = BRIM + WIDTHS.len();
    let surface = floor - level(pot.water);
    // At its limit the foam stands a little above the brim.
    let foam = surface as f32 - pot.foam.min(1.05) * (surface as f32 - BRIM as f32 + 3.0);
    let fruit = pot.charge.filter(|c| c.is_fruit());
    let water = [0x8f, 0xc4, 0xcc];
    let drink = match (pot.charge, fruit) {
        (None, _) => water,
        (_, Some(c)) => {
            let done = ((pot.steeped + pot.boiled * 2.0) / 14.0).min(1.0);
            let end = if c.form == Form::Unripe { [0x9d, 0xb8, 0x4a] } else { [0xb8, 0x58, 0x2a] };
            let [r, g, b, _] = mix(water, end, done);
            [r, g, b]
        }
        (Some(c), _) => ground_color(&c).map(|v| (v as f32 * 0.62) as u8),
    };
    let boil = ((pot.heat - 88.0) / 12.0).clamp(0.0, 1.0);
    let tick = (now * 9.0) as usize;
    let floating = pot.extras[Extra::Cinnamon as usize] as usize * 2 + pot.extras[Extra::Flower as usize] as usize * 2;
    paint(&mut images, &brew.0, |x, y| {
        let inside = (BRIM.saturating_sub(3)..floor).contains(&y);
        let half = WIDTHS[y.saturating_sub(BRIM).min(WIDTHS.len() - 1)] as i32;
        let dx = x as i32 - AXIS;
        if !inside || dx.abs() >= half || pot.water <= 0.0 {
            return [0; 4];
        }
        if y < surface {
            let bumps = grain(x / 3, tick / 3) * 3.0;
            if (y as f32) < foam + bumps || pot.foam < 0.04 {
                return [0; 4];
            }
            return mix([0xb0, 0x74, 0x3a], [0xee, 0xc4, 0x84], grain(x / 2, (y + tick) / 2));
        }
        if fruit.is_some() && y + 12 > floor {
            let (cx, cy) = ((x / 8) as f32 * 8.0 + 4.0, (floor - (floor - y) / 6 * 6) as f32 - 3.0);
            if (x as f32 - cx).hypot(y as f32 - cy) < 3.4 {
                let skin = if fruit.is_some_and(|c| c.form == Form::Unripe) { [0x6b, 0xa0, 0x46] } else { [0xc2, 0x44, 0x3f] };
                return mix(skin, [0xff, 0xe0, 0xc0], if (y as f32) < cy - 1.0 { 0.3 } else { 0.0 });
            }
        }
        if y < surface + 3 && floating > 0 && (x / 9) % 5 < floating.min(4) && x % 9 < 6 {
            return if pot.extras[Extra::Flower as usize] > 0 { [0xe8, 0xa0, 0xb8, 0xff] } else { [0x9a, 0x54, 0x2c, 0xff] };
        }
        let bubble = grain(x / 2, (y + tick * 3) / 2) < boil * 0.16;
        let depth = (y - surface) as f32 / (floor - surface).max(1) as f32;
        if bubble { mix(drink, [0xff, 0xff, 0xff], 0.4) } else { mix(drink, [0x1c, 0x0e, 0x0c], if y < surface + 2 { 0.0 } else { 0.12 + depth * 0.25 }) }
    });
}
