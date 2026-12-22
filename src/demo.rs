//! Scripted playthrough for checking the game without a player:
//! `COFFEE_DEMO=<folder> cargo dev` walks to the machine, pours a tulip, saves screenshots and quits.

use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};

use crate::latte::{Autopilot, Hand};

#[derive(Resource)]
struct Demo {
    folder: String,
    time: f32,
    shots: Vec<(f32, &'static str)>,
}

pub fn plugin(app: &mut App) {
    let Ok(folder) = std::env::var("COFFEE_DEMO") else { return };
    let mut shots = vec![(2.0, "shop"), (3.4, "walk"), (6.5, "mix"), (9.6, "layers"), (13.4, "pull"), (15.5, "result")];
    shots.reverse();
    app.insert_resource(Demo { folder, time: 0.0, shots })
        .insert_resource(Autopilot)
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_systems(PreUpdate, run.after(bevy::input::InputSystems));
}

fn run(
    mut commands: Commands,
    time: Res<Time>,
    diagnostics: Res<DiagnosticsStore>,
    mut demo: ResMut<Demo>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut hand: ResMut<Hand>,
    mut exit: MessageWriter<AppExit>,
) {
    demo.time += time.delta_secs();
    let t = demo.time;
    let mut hold = |key, on: bool| if on { keys.press(key) } else { keys.release(key) };
    hold(KeyCode::KeyA, (3.0..3.3).contains(&t));
    hold(KeyCode::KeyW, (3.3..3.8).contains(&t));
    hold(KeyCode::KeyE, (4.0..4.2).contains(&t) || (15.0..15.2).contains(&t));

    let p = t - 4.6;
    let (at, pouring, lifted) = match p {
        p if p < 0.4 => (Vec2::new(0.3, 0.0), false, true),
        p if p < 4.2 => (Vec2::from_angle(p * 3.0) * 0.3, true, true),
        p if p < 4.6 => (Vec2::new(0.0, 0.3), false, false),
        p if p < 5.7 => (Vec2::new(0.0, 0.3), true, false),
        p if p < 6.1 => (Vec2::new(0.0, -0.05), false, false),
        p if p < 7.2 => (Vec2::new(0.0, -0.05), true, false),
        p if p < 7.6 => (Vec2::new(0.0, -0.42), false, false),
        p if p < 8.7 => (Vec2::new(0.0, -0.42), true, false),
        p if p < 9.1 => (Vec2::new(0.0, -0.65), false, true),
        p if p < 10.0 => (Vec2::new(0.0, -0.65 + 1.45 * (p - 9.1) / 0.9), true, true),
        _ => (Vec2::new(0.0, 0.8), false, true),
    };
    (hand.at, hand.pouring, hand.lifted) = (at, pouring, lifted);

    if let Some((_, name)) = demo.shots.pop_if(|shot| t >= shot.0) {
        let fps = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS).and_then(|d| d.smoothed());
        info!("demo {name}: {fps:.0?} fps");
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}/{name}.png", demo.folder)));
    }
    if t > 17.0 {
        exit.write(AppExit::Success);
    }
}
