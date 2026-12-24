//! Picking from a branch in close-up, with a basket below.

use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::{
    pick::{BASKET_Y, Branch, Event, Grade, Mood, PICTURE, State},
    skills::Perk,
};

use super::{
    Job, open_overlay, outcome,
    scene::{Hands, Remarks, at, canvas, draw, footer, stage, turned},
};
use crate::{
    Eye, Mode, Play,
    anim::Animation,
    controls::Control,
    fx::{Dice, Fx, Puff},
    ui::{GOLD, Ui},
};

const REACH: f32 = 24.0;
/// Where the first cherries lie in the basket, from the middle of its opening. Later rows lie higher.
const ROWS: [(f32, f32, usize); 3] = [(-25.0, 9.0, 5), (-18.0, 3.0, 4), (-11.0, -4.0, 3)];

#[derive(Resource)]
pub struct Picking {
    pub branch: Branch,
    pub cursor: usize,
    pointer: Vec2,
    done: bool,
}

#[derive(Resource)]
struct Wood(Handle<Image>);
#[derive(Component)]
struct Fruit(usize);
#[derive(Component)]
struct Leaf(f32, f32);
#[derive(Component)]
struct Basket;
#[derive(Component)]
struct Ring;
#[derive(Component)]
struct Bird;
#[derive(Component)]
struct Sun;
#[derive(Component)]
struct Dusk;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, |mut commands: Commands, mut images: ResMut<Assets<Image>>| commands.insert_resource(Wood(canvas(&mut images, PICTURE.0, PICTURE.1))))
        .add_systems(OnEnter(Mode::Pick), enter)
        .add_systems(Update, (pick, show).chain().run_if(in_state(Mode::Pick)));
}

fn enter(mut commands: Commands, ui: Ui, play: Res<Play>, mut dice: ResMut<Dice>, wood: Res<Wood>, camera: Single<Entity, With<Eye>>) {
    let branch = Branch::new(&mut dice.0, play.knows_how(Perk::LongBranch), play.knows_how(Perk::NoBirds));
    open_overlay(&mut commands, *camera, Mode::Pick).with_children(|scene| {
        scene.spawn((ui.sheets.still("pick_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        for i in 0..22 {
            let x = 12.0 + 21.8 * i as f32;
            let up = i % 3 != 1;
            let leaf = ui.sheets.still("pick_leaves", if up { i % 6 } else { 6 + i % 6 });
            scene.spawn((Leaf(x, i as f32), leaf, at(x, 0.0, if up { 1.2 } else { 1.0 } + i as f32 * 0.005)));
        }
        scene.spawn((Sprite::from_image(wood.0.clone()), Anchor::TOP_LEFT, at(0.0, 0.0, 1.5)));
        scene.spawn((Basket, ui.sheets.still("pick_basket", 0), at(0.0, 0.0, 3.0)));
        scene.spawn((Basket, ui.sheets.still("pick_basket", 1), at(0.0, 0.0, 5.0)));
        for i in 0..branch.cherries.len() {
            scene.spawn((Fruit(i), ui.sheets.still("big_cherry", 0), at(0.0, 0.0, 2.0 + i as f32 * 0.01)));
        }
        scene.spawn((Bird, ui.sheets.looping("pick_bird", "fly"), at(-60.0, -60.0, 1.8)));
        scene.spawn((Ring, ui.sheets.looping("marker", "bob"), at(0.0, 0.0, 6.0)));
        scene.spawn((Sun, ui.sheets.still("pick_sun", 0), Transform::from_xyz(0.0, 0.0, 0.7)));
        scene.spawn((Dusk, Sprite::from_color(Color::NONE, Vec2::new(480.0, 270.0)), Transform::from_xyz(0.0, 0.0, 7.5)));
    });
    let cursor = branch.nearest(240.0, 100.0).map_or(0, |n| n.0);
    commands.insert_resource(Picking { branch, cursor, pointer: Vec2::ZERO, done: false });
    stage(&mut commands, Mode::Pick).with_children(|stage| footer(stage, &ui, "Hold the mouse on a cherry, or A/D and hold Space: pull    Click the bird: shoo    E: enough"));
}

fn beside(branch: &Branch, from: usize, step: i32) -> usize {
    let x = branch.place(from).0;
    let ahead = |i: &usize| (branch.place(*i).0 - x) * step as f32;
    (0..branch.cherries.len()).filter(|&i| branch.cherries[i].hangs()).filter(|i| ahead(i) > 0.5).min_by(|a, b| ahead(a).total_cmp(&ahead(b))).unwrap_or(from)
}

fn pick(time: Res<Time>, hands: Hands, ui: Ui, job: Res<Job>, mut game: ResMut<Picking>, mut play: ResMut<Play>, mut remarks: Remarks, mut fx: Fx) {
    if game.done {
        return;
    }
    let Picking { branch, cursor, pointer, .. } = &mut *game;
    let mouse = hands.pointer();
    let drag = mouse.map_or(0.0, |now| now.y - pointer.y);
    *pointer = mouse.unwrap_or(*pointer);
    if branch.held.is_none() {
        if !branch.cherries[*cursor].hangs() {
            let (x, y) = branch.place(*cursor);
            *cursor = branch.nearest(x, y.min(140.0)).map_or(*cursor, |n| n.0);
        }
        let step = hands.sideways();
        if step != 0 {
            *cursor = beside(branch, *cursor, step);
            fx.sounds.play_at("rustle", 0.35, 1.3);
        }
        let near = mouse.and_then(|p| branch.nearest(p.x, p.y)).filter(|n| n.1 < REACH).map(|n| n.0);
        if hands.moved() || hands.clicked() {
            *cursor = near.unwrap_or(*cursor);
        }
        let on_bird = mouse.is_some_and(|p| p.distance(Vec2::new(branch.bird.x, branch.bird.y)) < 26.0);
        if hands.clicked() && on_bird && branch.shoo() {
            fx.sounds.play("bird_flap");
            fx.puff(Puff::Leaf, hands.over(branch.bird.x, branch.bird.y), 0.0, 6);
            remarks.say("Shoo! These are for coffee.");
        } else if hands.keys.just_pressed(Control::Space) || hands.clicked() && near.is_some() {
            let scared = matches!(branch.bird.mood, Mood::Coming(at) | Mood::Pecking(at, _) if at == *cursor);
            if branch.grab(*cursor) {
                fx.sounds.play_at("rustle", 0.5, 1.6);
                if scared {
                    fx.sounds.play("bird_flap");
                    remarks.say("You were quicker than the bird.");
                }
            }
        }
    }
    if !hands.held() {
        branch.let_go();
    }
    if hands.keys.any_just_pressed([Control::Use, Control::Enter]) && branch.time > 0.5 {
        branch.finish();
    }
    let pulled = if hands.mouse.pressed(MouseButton::Left) { drag } else { 0.0 };
    let before = branch.held;
    for event in branch.step(time.delta_secs(), pulled) {
        let spot = |i: usize| branch.place(i);
        match event {
            Event::Picked(i) => {
                let (x, y) = spot(i);
                let here = hands.over(x, y);
                match branch.cherries[i].grade() {
                    Grade::Ripe => {
                        fx.sounds.play("pop");
                        fx.puff(Puff::Spark, here, 0.0, 8);
                        fx.text(here, "Ripe", GOLD);
                    }
                    Grade::Green => {
                        fx.sounds.play("pick_bad");
                        fx.puff(Puff::Leaf, here, 0.0, 14);
                        fx.shake.0 = 0.3;
                        fx.text(here, "Green", Color::srgb_u8(0xdb, 0xe3, 0x8a));
                    }
                    Grade::Overripe => {
                        fx.sounds.play_at("pop", 0.8, 0.7);
                        fx.puff(Puff::Cherry, here, 0.0, 8);
                        fx.text(here, "Overripe", Color::srgb_u8(0xf7, 0xa9, 0x8a));
                    }
                }
            }
            Event::ShakenOff(i) => {
                let (x, y) = spot(i);
                fx.sounds.play_at("rustle", 0.8, 0.9);
                fx.puff(Puff::Leaf, hands.over(x, y), 0.0, 5);
                remarks.say("The shaking brings down an overripe one.");
            }
            Event::InBasket(_) => {
                fx.sounds.play_at("place", 0.4, 1.7);
                fx.puff(Puff::Leaf, hands.over(branch.basket, BASKET_Y), 0.0, 2);
            }
            Event::InGrass => fx.sounds.play_at("rustle", 0.6, 0.7),
            Event::BirdCame => {
                fx.sounds.play_at("bird_flap", 0.7, 1.1);
                remarks.say(if play.knows_how(Perk::NoBirds) { "A friend comes to watch." } else { "A bird has its eye on the ripest one." });
            }
            Event::BirdAte(i) => {
                let (x, y) = spot(i);
                fx.sounds.play("bird_flap");
                fx.puff(Puff::Cherry, hands.over(x, y), 0.0, 10);
                remarks.say("Gone. The bird had that one.");
            }
            Event::BirdLeft => {}
        }
    }
    if let (Some((i, before)), Some((_, now))) = (before, branch.held)
        && before < 0.45
        && now >= 0.45
        && branch.cherries[i].grade() == Grade::Green
    {
        fx.sounds.play_at("rustle", 0.9, 0.8);
        remarks.say("Still green, it holds on tight. Let go, or keep pulling?");
    }
    if branch.is_done() {
        game.done = true;
        finish(&game.branch, *job, &mut play, &ui, &mut fx);
    }
}

fn finish(branch: &Branch, job: Job, play: &mut Play, ui: &Ui, fx: &mut Fx) {
    let ((red, quality), green) = branch.harvest();
    if red + green > 0 {
        match job {
            Job::Field(plot) => play.harvest(plot, (red, quality), green),
            Job::Wild(bush) => play.harvest_wild(bush, (red, quality), green),
        }
    }
    let title = match (red, green) {
        (0, 0) => "The basket is empty",
        (0, _) => "A basket full of green",
        _ if quality > 0.95 => "A perfect basket",
        _ => "Into the basket",
    };
    let some = |n: u32, one: &str, more: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {more}") };
    let mut notes = vec![format!("{} in the basket.", some(red, "red cherry", "red cherries"))];
    let overripe = branch.basket_holds(Grade::Overripe);
    if overripe > 0 {
        notes.push(format!("{overripe} overripe."));
    }
    if green > 0 {
        notes.push(format!("{green} green in a bag of their own."));
    }
    let lost = branch.cherries.iter().filter(|c| c.state == State::Lost).count() as u32;
    if lost > 0 {
        notes.push(format!("{lost} lost to the bird and the grass."));
    }
    let left = branch.cherries.iter().filter(|c| c.hangs()).count();
    if left > 0 {
        notes.push(format!("{left} left on the branch."));
    }
    outcome(&mut fx.commands, ui, Mode::Pick, None, title, quality, &notes.join(" "));
}

fn show(
    game: Res<Picking>,
    wood: Res<Wood>,
    mut images: ResMut<Assets<Image>>,
    mut fruit: Query<(&Fruit, &mut Sprite, &mut Transform)>,
    mut leaves: Query<(&Leaf, &mut Transform), Without<Fruit>>,
    mut baskets: Query<&mut Transform, (With<Basket>, Without<Fruit>, Without<Leaf>)>,
    ring: Single<(&mut Transform, &mut Visibility), (With<Ring>, Without<Fruit>, Without<Leaf>, Without<Basket>)>,
    bird: Single<(&mut Transform, &mut Sprite, &mut Animation), (With<Bird>, Without<Fruit>, Without<Leaf>, Without<Basket>, Without<Ring>)>,
    mut sun: Single<(&mut Sprite, &mut Transform), (With<Sun>, Without<Fruit>, Without<Leaf>, Without<Basket>, Without<Ring>, Without<Bird>)>,
    mut dusk: Single<&mut Sprite, (With<Dusk>, Without<Sun>, Without<Fruit>, Without<Bird>)>,
) {
    let branch = &game.branch;
    draw(&mut images, &wood.0, |data| branch.paint(data));
    let basket = branch.basket.round();
    for mut transform in &mut baskets {
        transform.translation = at(basket, BASKET_Y + 6.0, transform.translation.z).translation;
    }
    for (&Fruit(i), mut sprite, mut transform) in &mut fruit {
        let cherry = &branch.cherries[i];
        let stage = [0.35, 0.55, 0.7, 1.0, 1.25].iter().filter(|&&limit| cherry.ripeness >= limit).count();
        if let Some(atlas) = &mut sprite.texture_atlas
            && atlas.index != stage
        {
            atlas.index = stage;
        }
        let (x, y) = branch.place(i);
        match cherry.state {
            State::Hanging => transform.translation = at(x.round(), y.round(), 2.0 + i as f32 * 0.01).translation,
            State::Falling { .. } => {
                transform.translation = at(x.round(), y.round(), 4.5).translation;
                transform.rotation = turned(y * 2.2);
            }
            State::Basket(order) => {
                let mut place = order;
                let (left, down, _) = ROWS[ROWS.iter().position(|row| place < row.2 || { place -= row.2; false }).unwrap_or(2)];
                transform.translation = at(basket + left + 14.0 * place as f32, BASKET_Y + down + 2.0, 4.0 + order as f32 * 0.01).translation;
                transform.rotation = turned((order * 67 % 90) as f32 - 45.0);
            }
            State::Lost => sprite.color = Color::NONE,
        }
    }
    for (leaf, mut transform) in &mut leaves {
        let &Leaf(x, i) = leaf;
        transform.translation = at(x, branch.height(x).round(), transform.translation.z).translation;
        let quiver = 2.0 * (branch.time * 1.5 + i).sin();
        transform.rotation = turned(((branch.slope(x).atan().to_degrees() * 1.6 + quiver) / 2.0).round() * 2.0);
    }
    let (mut place, mut visible) = ring.into_inner();
    let (x, y) = branch.place(game.cursor);
    place.translation = at(x.round(), (y - 14.0).round(), 6.0).translation;
    let wanted = if branch.over || !branch.cherries[game.cursor].hangs() { Visibility::Hidden } else { Visibility::Inherited };
    visible.set_if_neq(wanted);
    let (mut place, mut sprite, mut animation) = bird.into_inner();
    let (tag, back) = pose(branch);
    animation.play(tag);
    sprite.flip_x = back;
    place.translation = at(branch.bird.x.round(), (branch.bird.y + 28.0).round(), 1.8).translation;
    let light = branch.light();
    sun.0.color = Color::WHITE.with_alpha((light * 1.6).min(1.0));
    sun.1.translation.x = (60.0 - 120.0 * light).round();
    let evening = (1.0 - light).powi(2);
    dusk.color = Color::srgb(0.16 - 0.1 * evening, 0.08, 0.22).with_alpha(0.5 * evening);
}

/// Which animation the bird shows, and whether it looks to the left.
fn pose(branch: &Branch) -> (&'static str, bool) {
    match branch.bird.mood {
        Mood::Pecking(_, time) if time > 0.7 => ("peck", false),
        Mood::Pecking(..) => ("sit", false),
        Mood::Watching => ("sit", true),
        Mood::Coming(_) => ("fly", true),
        Mood::Leaving | Mood::Away(_) => ("fly", false),
    }
}
