//! The lever machine: press the coffee flat, then keep the pressure with your arm.

use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::brew::{GLASS, MOST_BAR};

use super::{Bench, Held, color, ground_color};
use crate::{
    Mode,
    controls::Control,
    fx::{Fx, Puff},
    games::{
        open_overlay,
        scene::{Hands, Remarks, at, fit, footer, rect, stage, turned},
    },
    sound::Loops,
    ui::{INK, Ui},
};

const POT_X: f32 = 72.0;
const COUNTER: f32 = 236.0;
const SPOUT: (f32, f32) = (226.0, 157.0);
const COFFEE: Color = Color::srgb(0.24, 0.12, 0.08);
const CREMA: Color = Color::srgb(0.78, 0.5, 0.24);

#[derive(Component)]
struct Tamper;
/// Everything that is put away once the coffee is pressed.
#[derive(Component)]
struct Loose;
#[derive(Component)]
struct Needle;
#[derive(Component)]
struct Handle;
#[derive(Component)]
enum Liquid {
    Coffee,
    Crema,
    Stream,
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Lever), enter).add_systems(Update, (work, show).chain().run_if(in_state(Mode::Lever)));
}

fn enter(mut commands: Commands, ui: Ui, bench: Res<Bench>, camera: Single<Entity, With<Camera2d>>) {
    let Some(lever) = &bench.lever else { return };
    let coffee = color(ground_color(&lever.charge));
    let loose = lever.tamped.is_none();
    open_overlay(&mut commands, *camera, Mode::Lever).with_children(|scene| {
        scene.spawn((ui.sheets.still("lever_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        scene.spawn((Handle, ui.sheets.still("lever_handle", 0), Anchor::TOP_LEFT, at(118.0, -8.0, 2.0)));
        scene.spawn((Needle, Sprite::from_color(Color::srgb_u8(0xc2, 0x44, 0x3f), Vec2::new(2.0, 22.0)), Anchor::BOTTOM_CENTER, at(374.5, 66.5, 2.0)));
        scene.spawn((Liquid::Coffee, rect(COFFEE, 209.0, 240.0, 34.0, 0.0, 1.0)));
        scene.spawn((Liquid::Crema, rect(CREMA, 209.0, 240.0, 34.0, 0.0, 1.1)));
        scene.spawn((Liquid::Stream, rect(COFFEE, SPOUT.0, SPOUT.1, 2.0, 0.0, 1.2)));
        if loose {
            let steel = Color::srgb_u8(0xa9, 0xb4, 0xc4);
            for (what, x, y, w, h, z) in [(INK, 32.0, 214.0, 80.0, 24.0, 1.0), (steel, 34.0, 216.0, 76.0, 20.0, 1.1), (Color::srgb_u8(0xdf, 0xe8, 0xee), 34.0, 216.0, 76.0, 3.0, 1.2), (coffee, 37.0, 208.0, 70.0, 9.0, 1.05)] {
                scene.spawn((Loose, rect(what, x, y, w, h, z)));
            }
            scene.spawn((Loose, Tamper, ui.sheets.still("tamper", 0), Anchor(Vec2::new(0.0, -0.45)), at(POT_X, 206.0, 3.0).with_scale(Vec3::splat(2.0))));
        }
    });
    stage(&mut commands, Mode::Lever).with_children(|stage| footer(stage, &ui, "Space or mouse: press the coffee flat, then hold to pull the lever    E: take the glass    Esc: back"));
}

fn work(
    mut commands: Commands,
    time: Res<Time>,
    hands: Hands,
    mut bench: ResMut<Bench>,
    mut next: ResMut<NextState<Mode>>,
    loose: Query<Entity, With<Loose>>,
    mut loops: ResMut<Loops>,
    mut remarks: Remarks,
    mut fx: Fx,
) {
    let Some(lever) = &mut bench.lever else {
        next.set(Mode::Bench);
        return;
    };
    if hands.keys.any_just_pressed([Control::Use, Control::Enter]) {
        if let Some(coffee) = lever.finish() {
            bench.held = Held::Coffee(coffee);
            bench.lever = None;
            bench.on = super::Tool::Cup;
            fx.sounds.play("cup_down");
        }
        next.set(Mode::Bench);
        return;
    }
    let was = (lever.tamped, lever.ml);
    lever.advance(time.delta_secs(), hands.held(), hands.pressed());
    if was.0.is_none() && lever.tamped.is_some() {
        loose.iter().for_each(|part| commands.entity(part).despawn());
        fx.sounds.play("tamp");
        fx.sounds.play("lever");
        fx.shake.0 = 0.4;
        fx.puff(Puff::Bean, hands.over(POT_X, COUNTER - 28.0), 0.0, 8);
        if lever.tilt.abs() > 0.5 {
            remarks.say("That went in crooked.");
        }
        return;
    }
    if lever.tamped.is_none() {
        return;
    }
    if lever.ml >= GLASS && was.1 < GLASS {
        remarks.say("The glass is full to the brim.");
    }
    if lever.ml > was.1 {
        loops.want("brew", (lever.bar / 9.0).clamp(0.15, 0.9));
        if fx.dice.0.unit() < 0.06 {
            fx.puff(Puff::Steam, hands.over(226.0, 172.0), 0.0, 1);
        }
    }
    if hands.pressed() && lever.is_choked() {
        remarks.say("Hardly anything comes through.");
    }
}

fn show(
    time: Res<Time>,
    bench: Res<Bench>,
    mut tamper: Query<&mut Transform, With<Tamper>>,
    mut needle: Single<&mut Transform, (With<Needle>, Without<Tamper>)>,
    mut handle: Single<&mut Sprite, With<Handle>>,
    mut liquids: Query<(&Liquid, &mut Transform, &mut Sprite), (Without<Tamper>, Without<Needle>, Without<Handle>)>,
) {
    let Some(lever) = &bench.lever else { return };
    for mut tamper in &mut tamper {
        tamper.rotation = turned(lever.tilt * 16.0);
    }
    let shiver = if lever.bar > 0.5 { (time.elapsed_secs() * 31.0).sin() * 0.8 } else { 0.0 };
    needle.rotation = turned(-135.0 + 270.0 * lever.bar / MOST_BAR + shiver);
    let frame = ((lever.bar / 9.5).min(1.0) * 5.0).round() as usize;
    if let Some(atlas) = &mut handle.texture_atlas {
        atlas.index = frame;
    }
    let top = 240.0 - lever.ml / GLASS * 60.0;
    let flowing = lever.tamped.is_some() && lever.bar > 0.4 && lever.ml < GLASS;
    // A choked basket only lets single drops through.
    let drops = lever.is_choked() || lever.bar < 1.5;
    for (liquid, mut transform, mut sprite) in &mut liquids {
        match liquid {
            Liquid::Coffee => fit(&mut transform, &mut sprite, 209.0, top, 34.0, 240.0),
            Liquid::Crema => fit(&mut transform, &mut sprite, 209.0, top, 34.0, (top + 1.0 + lever.ml * 0.07).min(240.0)),
            Liquid::Stream if !flowing => sprite.custom_size = Some(Vec2::ZERO),
            Liquid::Stream if drops => {
                let fall = (time.elapsed_secs() * 1.4).fract();
                let y = SPOUT.1 + fall * (top - SPOUT.1);
                fit(&mut transform, &mut sprite, SPOUT.0 - 1.0, y, 2.0, y + 4.0);
            }
            Liquid::Stream => {
                let pale = (lever.ml / 70.0).min(1.0);
                sprite.color = COFFEE.mix(&CREMA, 0.2 + 0.8 * pale);
                let width = (lever.bar / lever.resistance().max(0.3) * 0.33).clamp(1.0, 6.0).round();
                fit(&mut transform, &mut sprite, SPOUT.0 - (width / 2.0).floor(), SPOUT.1, width, top);
            }
        }
    }
}
