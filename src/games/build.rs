//! The carpenter's bench: choose a piece of furniture, then hammer it together.

use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::{
    craft::{Blow, Hammering, NAILS},
    decor::{COLORS, Kind},
};

use super::{
    Button, open_overlay, outcome,
    scene::{Remarks, footer, stage, turned},
};
use crate::{
    Mode, Play,
    controls::{Control, Controls},
    fx::{Fx, Puff},
    list::List,
    menu::quality_words,
    sound::Sounds,
    ui::{CREAM, GOLD, SOFT, Ui, spacer},
};

const VISIBLE: usize = 7;
/// The nails stand in a row on the board, seen from the middle of the scene.
const NAIL_LINE: f32 = 135.0 - 150.0;
const NAIL_GAP: f32 = 62.0;
const SWAY: f32 = 46.0;
const STRIKE_SECONDS: f32 = 0.2;

#[derive(Resource)]
struct Work {
    kind: Kind,
    hammering: Hammering,
    /// Seconds since the last strike.
    struck: f32,
    done: bool,
}

#[derive(Component)]
struct Plans;
#[derive(Component)]
struct Nail(usize);
#[derive(Component)]
struct Hammer;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Carpenter), open)
        .add_systems(Update, (choose, show).chain().run_if(in_state(Mode::Carpenter)))
        .add_systems(OnEnter(Mode::Hammer), enter)
        .add_systems(Update, hammer.run_if(in_state(Mode::Hammer)));
}

fn open(mut commands: Commands, ui: Ui, mut list: ResMut<List>) {
    *list = List::new(Kind::ALL.len());
    commands.spawn((DespawnOnExit(Mode::Carpenter), Plans, ui.window(900.0, 700.0)));
}

fn choose(mut commands: Commands, controls: Res<Controls>, list: Res<List>, mut play: ResMut<Play>, mut next: ResMut<NextState<Mode>>, mut sounds: Sounds) {
    if controls.just_pressed(Control::Back) {
        sounds.play("ui_no");
        next.set(Mode::World);
    } else if let Some(row) = list.chosen() {
        let kind = Kind::ALL[row];
        if play.take_wood(kind) {
            sounds.play("saw");
            commands.insert_resource(Work { kind, hammering: Hammering::default(), struck: 1.0, done: false });
            next.set(Mode::Hammer);
        } else {
            sounds.play("ui_no");
        }
    }
}

/// A piece as it is drawn in menus: its first colour, scaled to fit.
pub fn portrait(ui: &Ui, kind: Kind, color: usize, room: f32) -> (ImageNode, Node) {
    let sheet = kind.sheet();
    let size = ui.sheets.size(sheet);
    let scale = (room / size.x.max(size.y)).min(2.0);
    let tag = ["red", "teal", "blue", "gold"][color % COLORS];
    if ui.sheets.has(sheet, tag) { ui.tagged(sheet, tag, scale) } else { ui.picture(sheet, if kind == Kind::BirdBath { 0 } else { color }, scale) }
}

fn show(mut commands: Commands, ui: Ui, list: Res<List>, play: Res<Play>, panel: Single<(Entity, Ref<Plans>)>) {
    if !list.is_changed() && !panel.1.is_added() {
        return;
    }
    commands.entity(panel.0).despawn_children().with_children(|panel| {
        panel.spawn(ui.text("At the carpenter's bench", 38.0, CREAM));
        panel.spawn((ui.text("What you build goes to your store room. Put it up at the cafe with B.", 24.0, SOFT), Node { margin: px(8).bottom(), ..default() }));
        for i in list.window(VISIBLE) {
            let kind = Kind::ALL[i];
            let possible = play.can_build(kind);
            let owned = play.decor.iter().chain(&play.storage).filter(|p| p.kind == kind).count();
            ui.row(panel, i).with_children(|row| {
                row.spawn(Node { width: px(76), height: px(62), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }).with_child(portrait(&ui, kind, 1, 62.0));
                row.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), ..default() }).with_children(|column| {
                    column.spawn(ui.text(kind.name(), 28.0, if possible { CREAM } else { SOFT }));
                    column.spawn(ui.text(format!("{} You have {owned}.", kind.about()), 21.0, SOFT));
                });
                for &(material, amount) in kind.cost() {
                    let have = play.materials(material);
                    row.spawn(ui.icon(material.id(), 2.0));
                    row.spawn(ui.text(format!("{}/{amount}", have.min(99)), 25.0, if have >= amount { GOLD } else { SOFT }));
                }
            });
        }
        panel.spawn(spacer());
        panel.spawn(ui.text("W/S: choose    E: build    Esc: leave", 22.0, SOFT));
    });
}

fn nail_at(i: usize) -> Vec2 {
    Vec2::new((i as f32 - (NAILS - 1) as f32 / 2.0) * NAIL_GAP, NAIL_LINE)
}

fn enter(mut commands: Commands, ui: Ui, camera: Single<Entity, With<Camera2d>>) {
    open_overlay(&mut commands, *camera, Mode::Hammer).with_children(|scene| {
        scene.spawn((ui.sheets.still("bench_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        for i in 0..NAILS {
            scene.spawn((Nail(i), ui.sheets.still("nail", 0), Anchor::BOTTOM_CENTER, Transform::from_translation(nail_at(i).extend(1.0))));
        }
        scene.spawn((Hammer, ui.sheets.still("hammer", 0), Anchor::BOTTOM_CENTER, Transform::from_xyz(0.0, 0.0, 3.0)));
    });
    stage(&mut commands, Mode::Hammer).with_children(|stage| footer(stage, &ui, "Space or mouse: strike when the hammer is straight above the nail"));
}

fn hammer(
    time: Res<Time>,
    button: Button,
    ui: Ui,
    view: Single<&GlobalTransform, With<Camera2d>>,
    mut work: ResMut<Work>,
    mut play: ResMut<Play>,
    mut remarks: Remarks,
    mut nails: Query<(&Nail, &mut Sprite, &mut Transform), Without<Hammer>>,
    tool: Single<(&mut Transform, &mut Sprite), With<Hammer>>,
    #[cfg(feature = "dev")] eyes: Option<ResMut<crate::demo::Eyes>>,
    mut fx: Fx,
) {
    if work.done {
        return;
    }
    let dt = time.delta_secs();
    work.struck += dt;
    let (mut transform, mut sprite) = tool.into_inner();
    let resting = work.struck < STRIKE_SECONDS;
    if !resting {
        if work.hammering.is_done() {
            finish(&mut work, &mut play, &ui, &mut fx);
            return;
        }
        work.hammering.step(dt);
        let i = work.hammering.at;
        let nail = nail_at(i);
        let aim = work.hammering.aim();
        #[cfg(feature = "dev")]
        if let Some(mut eyes) = eyes {
            (eyes.1, eyes.2) = ((aim - work.hammering.best_aim()).abs() < 0.12, i);
        }
        transform.translation = Vec3::new(nail.x + aim * SWAY, nail.y + 52.0 + 10.0 * aim.abs(), 3.0);
        transform.rotation = turned(aim * 9.0);
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = 0;
        }
        if button.pressed() {
            let blow = work.hammering.hit();
            work.struck = 0.0;
            let hit = work.hammering.nails[i];
            for (_, mut sprite, mut place) in nails.iter_mut().filter(|(n, ..)| n.0 == i) {
                if let Some(atlas) = &mut sprite.texture_atlas {
                    atlas.index = match () {
                        _ if hit.is_folded() => 3,
                        _ if hit.depth >= 1.0 => 2,
                        _ if hit.depth > 0.3 => 1,
                        _ => 0,
                    };
                }
                sprite.flip_x = hit.tilt < 0.0;
                place.rotation = if hit.is_done() { Quat::IDENTITY } else { turned(hit.tilt * 32.0) };
            }
            let rest = [22.0, 12.0, 5.0][(hit.depth * 2.0) as usize];
            transform.translation = Vec3::new(nail.x + aim * SWAY * 0.45, nail.y + if hit.is_folded() { 9.0 } else { rest }, 3.0);
            if let Some(atlas) = &mut sprite.texture_atlas {
                atlas.index = 1;
            }
            let eye = view.translation();
            let at = Vec2::new(eye.x + nail.x, -(eye.y + nail.y));
            let left = hit.tilt < 0.0;
            let straight = matches!(blow, Blow::Home | Blow::Deeper | Blow::Straightened);
            match blow {
                Blow::Home => {
                    fx.text(at, if hit.blows == 2 { "Perfect!" } else { "Home" }, GOLD);
                    fx.puff(Puff::Spark, at, 4.0, 10);
                }
                Blow::Deeper => {}
                Blow::Straightened => remarks.say("Straight again."),
                Blow::Bent => remarks.say(if left { "It bends to the left. Hit it from the left to set it straight." } else { "It bends to the right. Hit it from the right to set it straight." }),
                Blow::Folded => remarks.say("Folded flat. That one stays as it is."),
            }
            fx.sounds.play_at(if straight { "hammer_good" } else { "hammer_bad" }, 1.0, if blow == Blow::Home { 1.0 } else { 1.15 });
            fx.puff(Puff::Dust, at, 4.0, 8);
            fx.shake.0 = if blow == Blow::Home { 0.45 } else { 0.25 };
        }
    }
}

fn finish(work: &mut Work, play: &mut Play, ui: &Ui, fx: &mut Fx) {
    work.done = true;
    let color = fx.dice.0.index(COLORS) as u8;
    let quality = play.build(work.kind, color, work.hammering.score());
    play.learn("furniture");
    let bent = work.hammering.nails.iter().filter(|n| n.is_folded()).count();
    let why = match bent {
        0 if work.hammering.nails.iter().all(|n| n.blows == 2) => "Every nail went in with two blows. ",
        0 => "",
        1 => "One nail is folded flat. ",
        _ => "Some nails are folded flat. ",
    };
    outcome(&mut fx.commands, ui, Mode::Hammer, None, work.kind.name(), quality, &format!("{} {why}Put it up at your cafe with B, in any colour you like.", quality_words(quality)));
}
