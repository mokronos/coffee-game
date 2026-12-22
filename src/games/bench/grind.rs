//! The mill: which beans, how fine, how much.

use bevy::{prelude::*, sprite::Anchor, ui::UiGlobalTransform};
use coffee_sim::{
    beans::{Beans, Form},
    brew::{Charge, JAR_SPOONS, NOTCHES},
    game::Upgrade,
};

use super::{Bench, Held, ground_color};
use crate::{
    Mode, Play,
    controls::Control,
    fx::{Fx, Puff},
    games::{
        open_overlay,
        scene::{Hands, Remarks, at, canvas, footer, grain, mix, node, paint, stage, turned},
    },
    list::is_under,
    sound::Loops,
    ui::{CREAM, GOLD, INK, PICKED, SOFT, Ui, bean_icon, set_text},
};

const JAR: (f32, f32, usize, usize) = (262.0, 172.0, 76, 70);
/// Height of five spoons in the glass.
const FULL: f32 = 60.0;
const CRANK_FRAMES: f32 = 12.0;

/// The bags you can grind from, and which of them is open.
#[derive(Resource, Default)]
struct Sack {
    bags: Vec<Beans>,
    row: usize,
}

#[derive(Resource)]
struct Glass(Handle<Image>);
#[derive(Component)]
struct Crank(f32);
#[derive(Component)]
struct Pointer;
#[derive(Component)]
struct Bag(usize);
#[derive(Component)]
struct Scale;

pub fn plugin(app: &mut App) {
    app.init_resource::<Sack>()
        .add_systems(Startup, |mut commands: Commands, mut images: ResMut<Assets<Image>>| commands.insert_resource(Glass(canvas(&mut images, JAR.2, JAR.3))))
        .add_systems(OnEnter(Mode::Grind), enter)
        .add_systems(Update, (grind, show).chain().run_if(in_state(Mode::Grind)));
}

fn bags(play: &Play) -> Vec<Beans> {
    play.pantry.stacks(|f| matches!(f, Form::Roasted(_) | Form::Cherry | Form::Unripe))
}

fn enter(mut commands: Commands, ui: Ui, play: Res<Play>, glass: Res<Glass>, camera: Single<Entity, With<Camera2d>>, mut sack: ResMut<Sack>) {
    sack.bags = bags(&play);
    sack.row = sack.row.min(sack.bags.len().saturating_sub(1));
    open_overlay(&mut commands, *camera, Mode::Grind).with_children(|scene| {
        scene.spawn((ui.sheets.still("grind_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        scene.spawn((Sprite::from_image(glass.0.clone()), Anchor::TOP_LEFT, at(JAR.0, JAR.1, 1.0)));
        scene.spawn((Crank(0.0), ui.sheets.still("grind_crank", 0), Anchor::TOP_LEFT, at(225.0, -10.0, 2.0)));
        scene.spawn((Pointer, ui.sheets.still("grind_pointer", 0), at(300.5, 112.5, 2.0)));
    });
    stage(&mut commands, Mode::Grind).with_children(|stage| {
        let shelf = Node { flex_direction: FlexDirection::Column, padding: px(24).all(), row_gap: px(4), ..node(14.0, 40.0, 186.0, 184.0) };
        stage.spawn((ui.frame(false), Node { height: auto(), ..shelf })).with_children(|shelf| {
            shelf.spawn(ui.text(if sack.bags.is_empty() { "Your bags are empty" } else { "Your bags" }, 30.0, CREAM));
            for (i, beans) in sack.bags.iter().enumerate().take(9) {
                let row = Node { align_items: AlignItems::Center, column_gap: px(12), padding: UiRect::axes(px(10), px(2)), ..default() };
                shelf.spawn((Bag(i), row, BackgroundColor(Color::NONE))).with_children(|row| {
                    row.spawn(ui.icon(&bean_icon(beans), 2.0));
                    row.spawn((ui.text(beans.name(), 25.0, CREAM), Node { flex_grow: 1.0, flex_basis: px(0), ..default() }));
                    row.spawn(ui.text(beans.amount.to_string(), 25.0, SOFT));
                });
            }
        });
        if play.has(Upgrade::PreciseGrinder) {
            stage.spawn((Node { width: auto(), padding: px(10).horizontal(), ..node(344.0, 208.0, 0.0, 13.0) }, BackgroundColor(INK), children![(Scale, ui.text("", 30.0, GOLD))]));
        }
        footer(stage, &ui, "W/S: bag    A/D: finer, coarser    Hold Space or mouse: grind    X: empty the glass    E: take    Esc: back");
    });
}

fn grind(
    time: Res<Time>,
    hands: Hands,
    window: Single<&Window>,
    rows: Query<(&Bag, &ComputedNode, &UiGlobalTransform)>,
    mut bench: ResMut<Bench>,
    mut sack: ResMut<Sack>,
    mut play: ResMut<Play>,
    mut next: ResMut<NextState<Mode>>,
    mut crank: Single<(&mut Crank, &mut Sprite)>,
    mut loops: ResMut<Loops>,
    mut remarks: Remarks,
    mut jammed: Local<f32>,
    mut fx: Fx,
) {
    let count = sack.bags.len().max(1);
    let step = hands.keys.just_pressed(Control::Down) as usize + (count - 1) * hands.keys.just_pressed(Control::Up) as usize;
    let clicked = rows.iter().find(|(_, node, transform)| hands.clicked() && is_under(&window, node, transform)).map(|(bag, ..)| bag.0);
    if step > 0 || clicked.is_some() {
        sack.row = clicked.unwrap_or((sack.row + step) % count);
        fx.sounds.play("ui_move");
    }
    let notch = bench.notch.unwrap_or(NOTCHES / 2);
    let turned = notch.saturating_add_signed(hands.sideways() as i8).min(NOTCHES - 1);
    bench.notch = Some(turned);
    if turned != notch {
        fx.sounds.play("dial");
    }
    if hands.keys.just_pressed(Control::Remove) && bench.jar.take().is_some() {
        fx.sounds.play("sink");
    }
    let bag = sack.bags.get(sack.row).copied();
    let fruit = bag.is_some_and(|b| matches!(b.form, Form::Cherry | Form::Unripe));
    if hands.keys.any_just_pressed([Control::Use, Control::Enter]) {
        let ready = match bag {
            Some(bag) if fruit && bench.jar.is_none() => play.take_charge(bag.variety, bag.form),
            _ => bench.jar.take(),
        };
        if let Some(charge) = ready {
            bench.held = Held::Grounds(charge);
            fx.sounds.play("lift");
        }
        next.set(Mode::Bench);
        return;
    }
    *jammed -= time.delta_secs();
    let on_list = rows.iter().any(|(_, node, transform)| is_under(&window, node, transform)) && !hands.keys.pressed(Control::Space);
    if !hands.held() || on_list {
        return;
    }
    let Some(bag) = bag else {
        if hands.pressed() {
            remarks.say("Nothing to grind. The mill looks a little disappointed.");
        }
        return;
    };
    let other = bench.jar.is_some_and(|jar| jar.variety != bag.variety || jar.form != bag.form);
    if fruit || other {
        if hands.pressed() {
            fx.sounds.play("ui_no");
            remarks.say(if fruit { "Far too soft for the mill. A handful just as it is, maybe?" } else { "There is still other coffee in the glass." });
        }
        return;
    }
    if bench.jar.is_none() {
        bench.jar = play.take_charge(bag.variety, bag.form);
        sack.bags = bags(&play);
        let same = |b: &Beans| b.variety == bag.variety && b.form == bag.form;
        // The last beans of a bag stay on the shelf until they are ground.
        if let Some(row) = sack.bags.iter().position(same) {
            sack.row = row;
        } else {
            let row = sack.row.min(sack.bags.len());
            sack.bags.insert(row, Beans { amount: 0, ..bag });
        }
    }
    let Some(jar) = &mut bench.jar else { return };
    if jar.spoons >= JAR_SPOONS {
        if *jammed < 0.0 {
            *jammed = 1.0;
            remarks.say("The glass is full.");
        }
        return;
    }
    jar.grind(time.delta_secs(), turned);
    loops.want("grind", 0.9);
    crank.0.0 += time.delta_secs() * CRANK_FRAMES;
    let frame = crank.0.0 as usize % 8;
    if let Some(atlas) = &mut crank.1.texture_atlas {
        atlas.index = frame;
    }
    if fx.dice.0.unit() < 0.5 {
        fx.puff(Puff::Bean, hands.over(300.0, 172.0), 0.0, 1);
    }
}

fn show(
    bench: Res<Bench>,
    sack: Res<Sack>,
    glass: Res<Glass>,
    mut images: ResMut<Assets<Image>>,
    mut pointer: Single<&mut Transform, With<Pointer>>,
    mut rows: Query<(&Bag, &mut BackgroundColor)>,
    mut scale: Query<&mut Text, With<Scale>>,
    mut painted: Local<Option<Charge>>,
    fresh: Query<(), Added<Pointer>>,
) {
    let angle = -120.0 + 30.0 * bench.notch.unwrap_or(NOTCHES / 2) as f32;
    pointer.rotation = pointer.rotation.slerp(turned(angle), 0.35);
    for (bag, mut color) in &mut rows {
        color.set_if_neq(BackgroundColor(if bag.0 == sack.row { PICKED } else { Color::NONE }));
    }
    for mut text in &mut scale {
        set_text(&mut text, format!("{:.1} spoons", bench.jar.map_or(0.0, |j| j.spoons)));
    }
    if *painted == bench.jar && fresh.is_empty() {
        return;
    }
    *painted = bench.jar;
    let (width, height) = (JAR.2, JAR.3);
    let Some(jar) = bench.jar else { return paint(&mut images, &glass.0, |_, _| [0; 4]) };
    let level = jar.spoons / JAR_SPOONS * FULL;
    let chunk = 1 + (jar.size * 4.0) as usize;
    let base = ground_color(&jar);
    paint(&mut images, &glass.0, |x, y| {
        let heap = 5.0 * (1.0 - ((x as f32 / width as f32 - 0.5) * 2.0).powi(2)) * (level / 12.0).min(1.0);
        let lump = grain(x / chunk, y / chunk);
        let up = (height - y) as f32 - (lump - 0.5) * jar.size * 5.0;
        if up > level + heap - 3.0 {
            return [0; 4];
        }
        let shade = (lump - 0.5) * (0.25 + 0.75 * jar.size) + 0.5;
        mix(base.map(|c| (c as f32 * 0.62) as u8), base.map(|c| (c as f32 * 1.35).min(255.0) as u8), shade)
    });
}
