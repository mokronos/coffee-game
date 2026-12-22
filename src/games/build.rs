//! The carpenter's bench: choose a piece of furniture, then hammer it together.

use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::{
    craft::{Hammering, NAILS},
    decor::{COLORS, Kind, Piece},
};

use super::{Button, open_overlay, outcome};
use crate::{
    Mode, Play,
    controls::{Control, Controls},
    fx::{Fx, Puff},
    list::List,
    menu::quality_words,
    sound::Sounds,
    ui::{CREAM, Caption, GOLD, LiveStars, SOFT, Ui, live_stars, lower_panel, set_text, spacer},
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

fn enter(mut commands: Commands, ui: Ui, work: Res<Work>, camera: Single<Entity, With<Camera2d>>) {
    open_overlay(&mut commands, *camera, Mode::Hammer).with_children(|scene| {
        scene.spawn((ui.sheets.still("bench_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        for i in 0..NAILS {
            scene.spawn((Nail(i), ui.sheets.still("nail", 0), Anchor::BOTTOM_CENTER, Transform::from_translation(nail_at(i).extend(1.0))));
        }
        scene.spawn((Hammer, ui.sheets.still("hammer", 0), Anchor::BOTTOM_CENTER, Transform::from_xyz(0.0, 0.0, 3.0)));
    });
    commands.spawn((DespawnOnExit(Mode::Hammer), lower_panel(&ui))).with_children(|panel| {
        panel.spawn((Caption, ui.text(format!("Building: {}", work.kind.name().to_lowercase()), 30.0, CREAM)));
        live_stars(panel, &ui);
        panel.spawn(ui.text("Strike with Space or the mouse when the hammer is straight above the nail.", 23.0, SOFT));
    });
}

fn hammer(
    time: Res<Time>,
    button: Button,
    ui: Ui,
    view: Single<&GlobalTransform, With<Camera2d>>,
    mut work: ResMut<Work>,
    mut play: ResMut<Play>,
    mut caption: Single<&mut Text, With<Caption>>,
    mut stars: LiveStars,
    mut nails: Query<(&Nail, &mut Sprite), Without<Hammer>>,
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
        let nail = nail_at(work.hammering.hits.len());
        let aim = work.hammering.aim();
        #[cfg(feature = "dev")]
        if let Some(mut eyes) = eyes {
            (eyes.1, eyes.2) = (aim.abs() < 0.12, work.hammering.hits.len());
        }
        transform.translation = Vec3::new(nail.x + aim * SWAY, nail.y + 52.0 + 10.0 * aim.abs(), 3.0);
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = 0;
        }
        if button.pressed() {
            let i = work.hammering.hits.len();
            let score = work.hammering.hit();
            work.struck = 0.0;
            let depth = if score > 0.72 { 2 } else if score > 0.4 { 1 } else { 3 };
            for (_, mut sprite) in nails.iter_mut().filter(|(n, _)| n.0 == i) {
                if let Some(atlas) = &mut sprite.texture_atlas {
                    atlas.index = depth;
                }
            }
            transform.translation = Vec3::new(nail.x + aim * SWAY * 0.4, nail.y + if depth == 2 { 5.0 } else { 16.0 }, 3.0);
            if let Some(atlas) = &mut sprite.texture_atlas {
                atlas.index = 1;
            }
            let eye = view.translation();
            let at = Vec2::new(eye.x + nail.x, -(eye.y + nail.y));
            let (word, color) = match depth {
                2 => (if score > 0.93 { "Perfect!" } else { "Good" }, GOLD),
                1 => ("Halfway", SOFT),
                _ => ("Bent", SOFT),
            };
            fx.sounds.play(if depth == 2 { "hammer_good" } else { "hammer_bad" });
            fx.text(at, word, color);
            fx.puff(Puff::Dust, at, 4.0, 8);
            if depth == 2 {
                fx.puff(Puff::Spark, at, 4.0, 10);
            }
            fx.shake.0 = 0.3 + 0.2 * score;
            stars.show(work.hammering.score());
            set_text(&mut caption, format!("{} of {NAILS} nails", i + 1));
        }
    }
}

fn finish(work: &mut Work, play: &mut Play, ui: &Ui, fx: &mut Fx) {
    work.done = true;
    let quality = work.hammering.score();
    let color = fx.dice.0.index(COLORS) as u8;
    play.storage.push(Piece { kind: work.kind, color, quality, x: 0, y: 0 });
    play.learn("furniture");
    let bent = work.hammering.hits.iter().filter(|h| **h <= 0.4).count();
    let why = match bent {
        0 => "",
        1 => "One nail is bent. ",
        _ => "Some nails are bent. ",
    };
    outcome(&mut fx.commands, ui, Mode::Hammer, None, work.kind.name(), quality, &format!("{} {why}Put it up at your cafe with B, in any colour you like.", quality_words(quality)));
}
