use bevy::{prelude::*, window::PrimaryWindow};
use coffee_sim::pick::{Branch, CHERRIES, Grade, SECONDS};

use super::{Job, open_overlay, outcome};
use crate::{
    Mode, Play,
    controls::{Control, Controls},
    fx::{Dice, Fx, Puff},
    ui::{CREAM, GOLD, GaugeFill, LiveStars, Ui, gauge, live_stars, lower_panel},
};

#[derive(Resource)]
struct Picking {
    branch: Branch,
    cursor: usize,
    done: bool,
}

#[derive(Component)]
struct Fruit(usize);
#[derive(Component)]
struct Ring;
/// A picked cherry on its way to the basket.
#[derive(Component)]
struct Falling(Vec2);

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Pick), enter).add_systems(Update, (pick, ripen, fall).chain().run_if(in_state(Mode::Pick)));
}

/// Where a cherry hangs, from the middle of the screen.
fn hang(i: usize) -> Vec2 {
    let x = 42.0 + 43.5 * i as f32;
    let branch = 118.0 + 22.0 * (x * 0.011).sin() - x * 0.02;
    Vec2::new(x - 240.0, 135.0 - branch - 24.0 - if i % 2 == 0 { 0.0 } else { 20.0 })
}

fn enter(mut commands: Commands, ui: Ui, mut dice: ResMut<Dice>, camera: Single<Entity, With<Camera2d>>) {
    commands.insert_resource(Picking { branch: Branch::new(&mut dice.0), cursor: 0, done: false });
    open_overlay(&mut commands, *camera, Mode::Pick).with_children(|scene| {
        scene.spawn((ui.sheets.still("branch", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        for i in 0..CHERRIES {
            scene.spawn((Fruit(i), ui.sheets.still("big_cherry", 0), Transform::from_translation(hang(i).extend(1.0 + i as f32 * 0.01))));
        }
        scene.spawn((Ring, ui.sheets.looping("marker", "bob"), Transform::from_xyz(0.0, 0.0, 5.0)));
    });
    commands.spawn((DespawnOnExit(Mode::Pick), lower_panel(&ui))).with_children(|panel| {
        panel.spawn(ui.text("Pick the cherries", 32.0, CREAM));
        live_stars(panel, &ui);
        gauge(panel, &ui, 0, "Click them, or A/D and Space. For washing you want them red.", &[]);
    });
}

fn pick(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mouse: Res<ButtonInput<MouseButton>>,
    controls: Res<Controls>,
    mut stars: LiveStars,
    mut game: ResMut<Picking>,
    fruit: Query<(Entity, &Fruit)>,
    mut fx: Fx,
) {
    if game.done {
        return;
    }
    let step = controls.just_pressed(Control::Right) as usize + (CHERRIES - 1) * controls.just_pressed(Control::Left) as usize;
    if step > 0 {
        let from = game.cursor;
        game.cursor = (1..=CHERRIES).map(|k| (from + k * step) % CHERRIES).find(|&i| game.branch.cherries[i].picked.is_none()).unwrap_or(from);
    }
    let (camera, view) = *camera;
    let eye = view.translation().truncate();
    let pointed = window.cursor_position().and_then(|c| camera.viewport_to_world_2d(view, c).ok()).map(|world| world - eye);
    let under = pointed.and_then(|p| (0..CHERRIES).filter(|&i| game.branch.cherries[i].picked.is_none()).find(|&i| hang(i).distance(p) < 19.0));
    if let Some(i) = under.filter(|_| window.cursor_position().is_some() && step == 0 && !controls.pressed(Control::Space)) {
        game.cursor = i;
    }
    let chosen = if mouse.just_pressed(MouseButton::Left) { under } else { controls.just_pressed(Control::Space).then_some(game.cursor) };
    let Some(i) = chosen else { return };
    let Some(grade) = game.branch.pick(i) else { return };
    stars.show(game.branch.harvest().0.1);
    fx.sounds.play(if grade == Grade::Ripe { "pop" } else { "pick_bad" });
    let spot = eye + hang(i);
    let at = Vec2::new(spot.x, -spot.y);
    let (word, color, puff, count) = match grade {
        Grade::Ripe => ("Perfect!", GOLD, Puff::Cherry, 16),
        Grade::Green => ("Green", Color::srgb_u8(0xdb, 0xe3, 0x8a), Puff::Leaf, 6),
        Grade::Overripe => ("Overripe", Color::srgb_u8(0xf7, 0xa9, 0x8a), Puff::Soil, 6),
    };
    fx.puff(puff, at, 0.0, count);
    fx.text(at, word, color);
    if grade == Grade::Ripe {
        fx.puff(Puff::Spark, at, 0.0, 8);
        fx.shake.0 = 0.35;
    }
    if let Some((entity, _)) = fruit.iter().find(|(_, f)| f.0 == i) {
        fx.commands.entity(entity).remove::<Fruit>().insert(Falling(Vec2::new(-hang(i).x * 0.9, 150.0)));
    }
    let from = game.cursor;
    if from == i {
        game.cursor = (1..CHERRIES).map(|k| (from + k) % CHERRIES).find(|&i| game.branch.cherries[i].picked.is_none()).unwrap_or(from);
    }
}

fn ripen(
    mut commands: Commands,
    time: Res<Time>,
    ui: Ui,
    job: Res<Job>,
    mut game: ResMut<Picking>,
    mut play: ResMut<Play>,
    mut fruit: Query<(&Fruit, &mut Sprite, &mut Transform)>,
    mut ring: Single<&mut Transform, (With<Ring>, Without<Fruit>)>,
    mut fill: Single<&mut Node, With<GaugeFill>>,
) {
    if game.done {
        return;
    }
    game.branch.step(time.delta_secs());
    fill.width = percent(100.0 - (game.branch.time / SECONDS * 100.0).min(100.0));
    ring.translation = (hang(game.cursor) + Vec2::Y * 16.0).extend(5.0);
    for (fruit, mut sprite, mut transform) in &mut fruit {
        let ripeness = game.branch.cherries[fruit.0].ripeness;
        let stage = [0.35, 0.55, 0.7, 1.0, 1.25].iter().filter(|&&limit| ripeness >= limit).count();
        if let Some(atlas) = &mut sprite.texture_atlas
            && atlas.index != stage
        {
            atlas.index = stage;
        }
        let sway = (time.elapsed_secs() * 1.7 + fruit.0 as f32).sin();
        let aim = if fruit.0 == game.cursor { 1.14 } else { 1.0 };
        transform.scale = transform.scale.lerp(Vec3::new(aim, aim, 1.0), 0.25);
        transform.translation.x = (hang(fruit.0).x + sway * 1.5).round();
    }
    if !game.branch.is_done() {
        return;
    }
    game.done = true;
    let ((amount, quality), unripe) = game.branch.harvest();
    if amount + unripe > 0 {
        match *job {
            Job::Field(plot) => play.harvest(plot, (amount, quality), unripe),
            Job::Wild(bush) => play.harvest_wild(bush, (amount, quality), unripe),
        }
    }
    let title = if quality > 0.95 { "A perfect basket" } else if amount == 0 && unripe > 0 { "A basket full of green" } else if amount == 0 { "The basket is empty" } else { "Into the basket" };
    let count = |grade| game.branch.cherries.iter().filter(|c| c.picked == Some(grade)).count();
    let left = game.branch.cherries.iter().filter(|c| c.picked.is_none()).count();
    let mut notes = vec![format!("{amount} red cherries in the basket.")];
    let overripe = count(Grade::Overripe);
    if unripe > 0 {
        notes.push(format!("{unripe} green ones in a bag of their own."));
    }
    if overripe > 0 {
        notes.push(format!("{overripe} overripe."));
    }
    if left > 0 {
        notes.push(format!("{left} left on the branch."));
    }
    outcome(&mut commands, &ui, Mode::Pick, None, title, quality, &notes.join(" "));
}

fn fall(mut commands: Commands, time: Res<Time>, mut falling: Query<(Entity, &mut Falling, &mut Transform)>) {
    for (entity, mut falling, mut transform) in &mut falling {
        falling.0.y -= 620.0 * time.delta_secs();
        transform.translation += (falling.0 * time.delta_secs()).extend(0.0);
        transform.rotate_z(5.0 * time.delta_secs());
        if transform.translation.y < -170.0 {
            commands.entity(entity).despawn();
        }
    }
}
