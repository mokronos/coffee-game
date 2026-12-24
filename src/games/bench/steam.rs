//! The steam wand: near the surface it blows air into the milk, deeper down it spins it silky.

use bevy::{prelude::*, sprite::Anchor};

use super::{Bench, Held};
use crate::{
    Eye, Mode,
    controls::Control,
    fx::{Fx, Puff},
    games::{
        open_overlay,
        scene::{Hands, Remarks, at, canvas, footer, grain, mix, paint, stage, turned},
    },
    sound::Loops,
    ui::Ui,
};

const TIP: Vec2 = Vec2::new(240.0, 128.0);
const LEFT: f32 = 190.0;
/// The inside of the jug on its own picture.
const INNER: (f32, f32, usize, usize) = (18.0, 14.0, 64, 72);
const MILK: f32 = 30.0;
/// So close below the surface the wand still draws air.
const SIP: f32 = 8.0;

#[derive(Resource)]
struct Milky(Handle<Image>);
/// The height of the jug's upper edge in the picture.
#[derive(Component)]
struct Jug(f32);
#[derive(Component)]
struct Needle;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, |mut commands: Commands, mut images: ResMut<Assets<Image>>| commands.insert_resource(Milky(canvas(&mut images, INNER.2, INNER.3))))
        .add_systems(OnEnter(Mode::Steam), enter)
        .add_systems(Update, (steam, show).chain().run_if(in_state(Mode::Steam)));
}

fn enter(mut commands: Commands, ui: Ui, milky: Res<Milky>, camera: Single<Entity, With<Eye>>) {
    open_overlay(&mut commands, *camera, Mode::Steam).with_children(|scene| {
        scene.spawn((ui.sheets.still("steam_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        scene.spawn((Jug(100.0), ui.sheets.still("milk_big", 0), Anchor::TOP_LEFT, at(LEFT, 100.0, 1.0))).with_child((
            Sprite::from_image(milky.0.clone()),
            Anchor::TOP_LEFT,
            Transform::from_xyz(INNER.0, -INNER.1, 0.1),
        ));
        scene.spawn((ui.sheets.still("steam_wand", 0), Anchor::TOP_LEFT, at(226.0, 42.0, 2.0)));
        scene.spawn((Needle, Sprite::from_color(Color::srgb_u8(0xc2, 0x44, 0x3f), Vec2::new(2.0, 26.0)), Anchor::BOTTOM_CENTER, at(382.5, 92.5, 2.0)));
    });
    stage(&mut commands, Mode::Steam).with_children(|stage| footer(stage, &ui, "Mouse or W/S: raise and lower the jug    Hold Space or mouse: steam    E: take the jug    Esc: back"));
}

/// How far the surface is above the inner floor.
fn level(foam: f32) -> f32 {
    MILK + 36.0 * foam
}

fn steam(
    time: Res<Time>,
    hands: Hands,
    mut bench: ResMut<Bench>,
    mut next: ResMut<NextState<Mode>>,
    mut jug: Single<(&mut Jug, &mut Transform)>,
    mut loops: ResMut<Loops>,
    mut remarks: Remarks,
    #[cfg(feature = "dev")] eyes: Option<ResMut<crate::demo::Eyes>>,
    mut fx: Fx,
) {
    let dt = time.delta_secs();
    let Some(milk) = &mut bench.milk else {
        next.set(Mode::Bench);
        return;
    };
    if hands.keys.any_just_pressed([Control::Use, Control::Enter]) {
        // Cold milk stays in the jug.
        if milk.heat > 30.0 {
            bench.held = Held::Milk(*milk);
            bench.milk = None;
            bench.on = super::Tool::Cup;
            fx.sounds.play("lift");
        }
        next.set(Mode::Bench);
        return;
    }
    let top = &mut jug.0.0;
    *top += hands.arrows().y * 34.0 * dt;
    if hands.moved()
        && let Some(p) = hands.pointer()
    {
        *top += (p.y - 46.0 - *top) * (dt * 12.0).min(1.0);
    }
    // The wand touches neither the floor nor slips out of the jug.
    let floor = INNER.1 + INNER.3 as f32;
    *top = top.clamp(TIP.y + 5.0 - floor, TIP.y - 6.0);
    let depth = TIP.y - (*top + floor - level(milk.foam));
    jug.1.translation = at(LEFT, jug.0.0.round(), 1.0).translation;
    #[cfg(feature = "dev")]
    if let Some(mut eyes) = eyes {
        eyes.0 = depth;
    }
    if !hands.held() {
        return;
    }
    if depth < -1.0 {
        loops.want("steam_wand", 1.0);
        if fx.dice.0.unit() < 0.5 {
            fx.puff(Puff::Steam, hands.over(TIP.x, TIP.y), 0.0, 2);
        }
        return;
    }
    let before = milk.heat;
    let sipping = depth < SIP;
    milk.steam(dt, sipping);
    loops.want("steam_wand", if sipping { 0.9 } else { 0.45 });
    if sipping && fx.dice.0.unit() < 0.25 {
        let aside = fx.dice.0.range(-20.0, 20.0);
        fx.puff(Puff::Steam, hands.over(TIP.x + aside, TIP.y - 4.0), 0.0, 1);
    }
    if before < 78.0 && milk.heat >= 78.0 {
        remarks.say("It smells scalded.");
        fx.sounds.play("dull");
    }
}

fn show(time: Res<Time>, bench: Res<Bench>, milky: Res<Milky>, hands: Hands, mut images: ResMut<Assets<Image>>, mut needle: Single<&mut Transform, With<Needle>>) {
    let Some(milk) = &bench.milk else { return };
    needle.rotation = turned(-135.0 + 2.7 * milk.heat);
    let level = level(milk.foam);
    // Foam floats on top and is as thick as there is air in it.
    let foam = 60.0 * milk.foam;
    let coarse = 1 + ((1.0 - milk.silk) * 4.0) as usize;
    let tick = if hands.held() { (time.elapsed_secs() * 10.0) as usize } else { 0 };
    paint(&mut images, &milky.0, |x, y| {
        let up = (INNER.3 - y) as f32;
        let wave = if hands.held() { ((x as f32 * 0.35 + tick as f32).sin() * 1.2).round() } else { 0.0 };
        if up > level + wave {
            return [0; 4];
        }
        if up > level - foam {
            let hole = grain(x / coarse, (y + tick) / coarse) < 0.32 * (1.0 - milk.silk);
            return if hole { [0xd9, 0xcb, 0xb4, 0xff] } else { [0xff, 0xfb, 0xf0, 0xff] };
        }
        let swirl = ((x as f32 * 0.2 + y as f32 * 0.5 + tick as f32 * 1.3).sin() > 0.75) && hands.held();
        if swirl { [0xff, 0xfa, 0xec, 0xff] } else { mix([0xf4, 0xe8, 0xd2], [0xe0, 0xcf, 0xb6], (level - up) / level) }
    });
}
