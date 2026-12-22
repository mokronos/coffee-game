//! The cloth filter from above: water every part of the coffee.

use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::brew::{BED, SERVER};

use super::{Bench, Held, ground_color};
use crate::{
    Mode,
    controls::Control,
    fx::{Fx, Puff},
    games::{
        open_overlay,
        scene::{Hands, Remarks, at, canvas, fit, footer, grain, mix, paint, rect, stage},
    },
    sound::Loops,
    ui::{INK, Ui},
};

const SIZE: usize = 128;
const REACH: f32 = 64.0;
const MIDDLE: Vec2 = Vec2::new(240.0, 135.0);
/// The glass below the filter, seen from the side.
const GLASS: (f32, f32, f32, f32) = (36.0, 40.0, 48.0, 92.0);

#[derive(Resource)]
struct Bed(Handle<Image>);
/// Where the kettle points, in bed coordinates.
#[derive(Component)]
struct Kettle(Vec2);
#[derive(Component)]
struct Splash;
#[derive(Component)]
struct Served;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, |mut commands: Commands, mut images: ResMut<Assets<Image>>| commands.insert_resource(Bed(canvas(&mut images, SIZE, SIZE))))
        .add_systems(OnEnter(Mode::Drip), enter)
        .add_systems(Update, (water, show).chain().run_if(in_state(Mode::Drip)));
}

fn enter(mut commands: Commands, ui: Ui, bed: Res<Bed>, camera: Single<Entity, With<Camera2d>>) {
    open_overlay(&mut commands, *camera, Mode::Drip).with_children(|scene| {
        scene.spawn((ui.sheets.still("filter_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        scene.spawn((Sprite::from_image(bed.0.clone()), Transform::from_xyz(0.0, 0.0, 1.0)));
        scene.spawn((Splash, Sprite::from_color(Color::srgb_u8(0xdf, 0xf4, 0xf4), Vec2::splat(5.0)), at(0.0, 0.0, 1.5), Visibility::Hidden));
        scene.spawn((Kettle(Vec2::new(0.0, -0.4)), ui.sheets.still("kettle_top", 0), Anchor::TOP_LEFT, at(0.0, 0.0, 3.0)));
        let (x, y, w, h) = GLASS;
        let glass = Color::srgb_u8(0xa9, 0xdc, 0xd8);
        for (color, x, y, w, h, z) in [(INK, x - 3.0, y - 3.0, w + 6.0, h + 6.0, 1.0), (glass, x - 2.0, y - 3.0, w + 4.0, h + 5.0, 1.1), (Color::srgb_u8(0x3a, 0x5a, 0x5c), x, y - 3.0, w, h + 3.0, 1.2)] {
            scene.spawn(rect(color, x, y, w, h, z));
        }
        scene.spawn((Served, rect(Color::srgb_u8(0x5a, 0x2a, 0x17), x, y + h, w, 0.0, 1.3)));
        for i in 1..5 {
            scene.spawn(rect(glass, x + w - 10.0, y + h - h / 5.0 * i as f32, 10.0, 1.0, 1.4));
        }
    });
    stage(&mut commands, Mode::Drip).with_children(|stage| footer(stage, &ui, "Mouse or A/D/W/S: move the kettle    Hold Space or mouse: pour    E: take the glass    Esc: back"));
}

fn water(
    time: Res<Time>,
    hands: Hands,
    #[cfg(feature = "dev")] pilot: Option<Res<super::Autopilot>>,
    mut bench: ResMut<Bench>,
    mut next: ResMut<NextState<Mode>>,
    mut kettle: Single<(&mut Kettle, &mut Transform)>,
    mut splash: Single<(&mut Transform, &mut Visibility), (With<Splash>, Without<Kettle>)>,
    mut loops: ResMut<Loops>,
    mut remarks: Remarks,
    mut fx: Fx,
) {
    let dt = time.delta_secs();
    let Some(filter) = &mut bench.filter else {
        next.set(Mode::Bench);
        return;
    };
    if hands.keys.any_just_pressed([Control::Use, Control::Enter]) {
        if let Some(coffee) = filter.finish() {
            bench.held = Held::Coffee(coffee);
            bench.filter = None;
            bench.on = super::Tool::Cup;
            fx.sounds.play("cup_down");
        }
        next.set(Mode::Bench);
        return;
    }
    let spot = &mut kettle.0.0;
    *spot += hands.arrows() * 1.7 * dt;
    if hands.moved()
        && let Some(p) = hands.pointer()
    {
        *spot = (p - MIDDLE) / REACH;
    }
    #[cfg(feature = "dev")]
    if pilot.is_some() {
        let t = time.elapsed_secs();
        *spot = Vec2::from_angle(t * 5.0) * (0.42 + 0.38 * (t * 0.9).sin());
    }
    *spot = spot.clamp_length_max(1.5);
    let spot = *spot;
    let tip = MIDDLE + spot * REACH;
    kettle.1.translation = at((tip.x - 32.0).round(), (tip.y - 129.0).round(), 3.0).translation;
    let pouring = hands.held() && filter.poured < SERVER;
    let inside = spot.length() < 1.0;
    let before = filter.ml;
    filter.advance(dt, (pouring && inside).then_some((spot.x, spot.y)));
    splash.1.set_if_neq(if pouring { Visibility::Inherited } else { Visibility::Hidden });
    let wobble = 1.0 + 0.3 * (time.elapsed_secs() * 21.0).sin();
    *splash.0 = at(tip.x, tip.y + 3.0, 1.5).with_scale(Vec3::splat(wobble));
    if pouring {
        loops.want("kettle_pour", 0.7);
        if !inside && fx.dice.0.unit() < 0.2 {
            fx.puff(Puff::Water, hands.over(tip.x, tip.y), 0.0, 1);
        }
    }
    if hands.pressed() && filter.poured >= SERVER {
        remarks.say("The kettle is empty.");
    }
    // One drop for every few millilitres.
    if (filter.ml / 3.0) as i32 > (before / 3.0) as i32 {
        let pitch = fx.dice.0.range(0.9, 1.1);
        fx.sounds.play_at("drip", 0.5, pitch);
    }
    if filter.pool() > 0.3 && fx.dice.0.unit() < 0.04 {
        let aside = fx.dice.0.range(-40.0, 40.0);
        fx.puff(Puff::Steam, hands.over(MIDDLE.x + aside, MIDDLE.y), 0.0, 1);
    }
}

fn show(time: Res<Time>, bench: Res<Bench>, bed: Res<Bed>, mut images: ResMut<Assets<Image>>, served: Single<(&mut Transform, &mut Sprite), With<Served>>) {
    let (mut place, mut drink) = served.into_inner();
    let Some(filter) = &bench.filter else { return };
    let (x, y, w, h) = GLASS;
    fit(&mut place, &mut drink, x, y + h - (filter.ml / SERVER).min(1.0) * h, w, y + h);
    let dry = ground_color(&filter.charge);
    let chunk = 1 + (filter.charge.size * 3.0) as usize;
    let shimmer = (time.elapsed_secs() * 5.0) as usize;
    let smooth = |field: &[f32], x: usize, y: usize| {
        let place = |i: usize| (i as f32 / SIZE as f32 * BED as f32 - 0.5).clamp(0.0, BED as f32 - 1.01);
        let (fx, fy) = (place(x), place(y));
        let (i, j) = (fx as usize, fy as usize);
        let at = |i: usize, j: usize| field[j * BED + i];
        let (tx, ty) = (fx.fract(), fy.fract());
        (at(i, j) * (1.0 - tx) + at(i + 1, j) * tx) * (1.0 - ty) + (at(i, j + 1) * (1.0 - tx) + at(i + 1, j + 1) * tx) * ty
    };
    paint(&mut images, &bed.0, |x, y| {
        let to_bed = |i: usize| (i as f32 + 0.5) / REACH - 1.0;
        let radius = to_bed(x).hypot(to_bed(y));
        // More coffee fills more of the cloth.
        let edge = 0.8 + 0.2 * (filter.charge.spoons / 3.0).min(1.0);
        if radius > edge {
            return [0; 4];
        }
        let (wet, spent) = (smooth(&filter.wet, x, y), smooth(&filter.spent, x, y));
        let lump = grain(x / chunk, y / chunk) - 0.5;
        let bright = 1.12 + lump * 0.4 - 0.62 * (wet * 3.0).min(1.0);
        let base = dry.map(|c| (c as f32 * bright).clamp(0.0, 255.0) as u8);
        // What has given its best looks paler.
        let [r, g, b, _] = mix(base, [0xb8, 0x90, 0x62], spent * 0.75);
        let pool = ((wet - 0.75) * 0.8).clamp(0.0, 0.75);
        let glint = grain(x / 4, y / 3 + shimmer) > 0.93;
        if pool > 0.05 && glint { mix([r, g, b], [0xff, 0xf0, 0xd8], 0.6) } else { mix([r, g, b], [0x3a, 0x1c, 0x12], pool) }
    });
}

