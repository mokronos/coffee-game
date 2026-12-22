//! The market, the notice board and the night.

use bevy::prelude::*;
use coffee_sim::{
    beans::{Beans, Form},
    errands::{BOARD, ERRANDS, Want},
    game::{Upgrade, Ware},
    guests::VILLAGERS,
    pottery::{Body, Shape, Vessel},
};

use crate::{
    Mode, Play,
    controls::{Control, Controls, YES},
    guests::face_of,
    list::List,
    save,
    sound::Sounds,
    ui::{CREAM, GOLD, INK, SOFT, Ui, bean_icon, seed_icon, spacer},
};

const VISIBLE_WARES: usize = 9;

/// What Basil says.
#[derive(Resource)]
struct Remark(&'static str);

/// The panel that is filled again whenever something changes.
#[derive(Component)]
struct Panel;
#[derive(Component)]
struct Curtain(f32);

pub fn plugin(app: &mut App) {
    app.insert_resource(Remark(""))
        .add_systems(OnEnter(Mode::Market), open_market)
        .add_systems(Update, (trade, show_wares).chain().run_if(in_state(Mode::Market)))
        .add_systems(OnEnter(Mode::Board), open_board)
        .add_systems(Update, (help, show_notes).chain().run_if(in_state(Mode::Board)))
        .add_systems(OnEnter(Mode::Night), fall_asleep)
        .add_systems(Update, dream.run_if(in_state(Mode::Night)));
}

fn open_market(mut commands: Commands, ui: Ui, play: Res<Play>, mut remark: ResMut<Remark>, mut list: ResMut<List>) {
    remark.0 = "Fresh seeds, cold milk, bad puns! What will it be?";
    *list = List::new(play.wares().len());
    commands.spawn((DespawnOnExit(Mode::Market), Panel, ui.window(860.0, 740.0)));
}

fn trade(controls: Res<Controls>, mut list: ResMut<List>, mut remark: ResMut<Remark>, mut play: ResMut<Play>, mut next: ResMut<NextState<Mode>>, mut sounds: Sounds) {
    if controls.just_pressed(Control::Back) {
        sounds.play("ui_no");
        next.set(Mode::World);
        return;
    }
    let Some(row) = list.chosen() else { return };
    let ware = play.wares()[row];
    let done = play.trade(ware);
    sounds.play(if done { "coin" } else { "ui_no" });
    remark.0 = match (done, ware) {
        (false, _) => "Not quite enough coins, friend. I'll keep it warm for you.",
        (_, Ware::Milk) => "Straight from the cow. Say thanks to the cow.",
        (_, Ware::Seed(_)) => "Water it every day and it'll be ripe in four.",
        (_, Ware::Material(_)) => "You know there's plenty of that lying around? Pleasure doing business.",
        (_, Ware::Upgrade(_)) => "Ooh, the good stuff! It'll be there before you are.",
        (_, Ware::Page(_)) => "No idea what it says, I sell carrots. It hangs at your bench now.",
        (_, Ware::Sell(_)) => "Handmade! I know somebody who knows somebody who collects these.",
    };
    let count = play.wares().len();
    list.resize(count);
}

fn show_wares(mut commands: Commands, ui: Ui, list: Res<List>, remark: Res<Remark>, play: Res<Play>, panel: Single<(Entity, Ref<Panel>)>) {
    if !(list.is_changed() || play.is_changed() || panel.1.is_added()) {
        return;
    }
    let wares = play.wares();
    commands.entity(panel.0).despawn_children().with_children(|panel| {
        panel.spawn(Node { align_items: AlignItems::Center, column_gap: px(18), margin: px(10).bottom(), ..default() }).with_children(|head| {
            head.spawn(ui.face(6, 3.0));
            head.spawn(Node { flex_direction: FlexDirection::Column, width: px(560), ..default() }).with_children(|column| {
                column.spawn(ui.text("Basil's market stall", 34.0, CREAM));
                column.spawn(ui.text(remark.0, 24.0, SOFT));
            });
            head.spawn(ui.icon("coin", 2.0));
            head.spawn(ui.text(play.coins.to_string(), 34.0, GOLD));
        });
        for i in list.window(VISIBLE_WARES) {
            let ware = wares[i];
            let selling = matches!(ware, Ware::Sell(_));
            let price = play.price(ware);
            let (name, about) = describe(ware, &play);
            let color = if !selling && play.coins < price { SOFT } else { CREAM };
            ui.row(panel, i).with_children(|row| {
                row.spawn(Node { width: px(56), height: px(48), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }).with_children(|cell| {
                    match ware {
                        Ware::Milk => cell.spawn(ui.icon("milk", 2.0)),
                        Ware::Seed(v) => cell.spawn(ui.icon(&seed_icon(v), 2.0)),
                        Ware::Material(m) => cell.spawn(ui.icon(m.id(), 2.0)),
                        Ware::Upgrade(u) => cell.spawn(ui.tagged("gadget_icons", gadget(u), 1.5)),
                        Ware::Page(_) => cell.spawn(ui.tagged("gadget_icons", "page", 1.5)),
                        Ware::Sell(c) => cell.spawn(ui.picture("wares", play.cupboard[c].frame(), 2.0)),
                    };
                });
                row.spawn((Node { width: px(230), ..default() }, children![ui.text(name, 27.0, color)]));
                row.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..default() }, children![ui.text(about, 21.0, SOFT)]));
                row.spawn(ui.text(if selling { format!("+{price}") } else { price.to_string() }, 28.0, if selling { GOLD } else { color }));
            });
        }
        panel.spawn(spacer());
        panel.spawn(ui.text("W/S: choose    E: buy or sell    Esc: leave", 22.0, SOFT));
    });
}

fn gadget(upgrade: Upgrade) -> &'static str {
    match upgrade {
        Upgrade::WideCan => "wide_can",
        Upgrade::PreciseGrinder => "precise_grinder",
        Upgrade::SecondBed | Upgrade::ThirdBed => "second_bed",
        Upgrade::SecondRow | Upgrade::ThirdRow => "field_row",
        Upgrade::Sprinkler => "sprinkler",
        Upgrade::AutoRake => "auto_rake",
        Upgrade::AutoMill => "auto_mill",
        Upgrade::AutoRoaster => "auto_roaster",
        Upgrade::Pot => "pot",
        Upgrade::Filter => "filter",
        Upgrade::Jugs => "jugs",
    }
}

fn describe(ware: Ware, play: &Play) -> (String, String) {
    match ware {
        Ware::Milk => ("Milk".into(), format!("One cup's worth. You have {}.", play.milk)),
        Ware::Seed(v) => (format!("{} seed", v.name()), v.notes().into()),
        Ware::Material(m) => (m.name().into(), format!("{} You have {}.", m.about(), play.materials(m))),
        Ware::Upgrade(u) => (u.name().into(), u.about().into()),
        Ware::Page(d) => ("A recipe page".into(), format!("Somebody's way of making coffee. {}.", d.recipe().map_or("", |r| r.origin))),
        Ware::Sell(i) => {
            let cup = &play.cupboard[i];
            (format!("Sell: {}", cup.name()), format!("{} From your shelf.", quality_words(cup.quality)))
        }
    }
}

pub fn quality_words(quality: f32) -> &'static str {
    match quality {
        q if q > 0.9 => "A masterpiece.",
        q if q > 0.7 => "Lovely work.",
        q if q > 0.45 => "A little wonky, with charm.",
        _ => "It does hold liquid.",
    }
}

fn open_board(mut commands: Commands, ui: Ui, play: Res<Play>, mut list: ResMut<List>, mut sounds: Sounds) {
    sounds.play("page");
    *list = List::new(play.board.len());
    commands.spawn((DespawnOnExit(Mode::Board), Panel, ui.window(880.0, 600.0)));
}

fn help(controls: Res<Controls>, mut list: ResMut<List>, mut play: ResMut<Play>, mut next: ResMut<NextState<Mode>>, mut sounds: Sounds) {
    if controls.just_pressed(Control::Back) || play.board.is_empty() && controls.any_just_pressed(YES) {
        sounds.play("ui_no");
        next.set(Mode::World);
        return;
    }
    let Some(note) = list.chosen() else { return };
    if play.fulfil(note) {
        sounds.play("quest");
        sounds.play("coin");
        list.resize(play.board.len());
    } else {
        sounds.play("ui_no");
    }
}

fn show_notes(mut commands: Commands, ui: Ui, list: Res<List>, play: Res<Play>, panel: Single<(Entity, Ref<Panel>)>) {
    if !(list.is_changed() || play.is_changed() || panel.1.is_added()) {
        return;
    }
    commands.entity(panel.0).despawn_children().with_children(|panel| {
        panel.spawn(ui.text("Notice board", 38.0, CREAM));
        let news = if play.board.len() < BOARD { "Every morning a new note goes up." } else { "Help out, and the next note finds its way here." };
        panel.spawn((ui.text(news, 24.0, SOFT), Node { margin: px(12).bottom(), ..default() }));
        for (i, &errand) in play.board.iter().enumerate() {
            let errand = &ERRANDS[errand];
            let ready = play.can_fulfil(i);
            let who = VILLAGERS.iter().find(|v| v.id == errand.who).map_or("Somebody", |v| v.name);
            ui.row(panel, i).with_children(|row| {
                row.spawn(ui.face(face_of(errand.who), 3.0));
                row.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), row_gap: px(2), ..default() }).with_children(|column| {
                    column.spawn(ui.text(who, 28.0, GOLD));
                    column.spawn(ui.text(errand.text, 25.0, CREAM));
                    column.spawn(Node { align_items: AlignItems::Center, column_gap: px(8), ..default() }).with_children(|line| {
                        match errand.want {
                            Want::Material(m, n) => {
                                line.spawn(ui.icon(m.id(), 2.0));
                                line.spawn(ui.text(format!("{} of {n} {}", play.materials(m).min(n), m.name().to_lowercase()), 23.0, SOFT));
                            }
                            Want::Roasted(variety, level, n) => {
                                let beans = Beans { variety, form: Form::Roasted(level), quality: 1.0, amount: n };
                                let have = play.pantry.stacks(|f| f == beans.form).iter().filter(|b| b.variety == variety).map(|b| b.amount).sum::<u32>();
                                line.spawn(ui.icon(&bean_icon(&beans), 2.0));
                                line.spawn(ui.text(format!("{} of {n} {}", have.min(n), beans.name()), 23.0, SOFT));
                            }
                            Want::Vessel(glaze) => {
                                let example = Vessel { shape: Shape::Mug, body: Body::Earthenware, glaze, quality: 1.0 };
                                line.spawn(ui.picture("wares", example.frame(), 2.0));
                                line.spawn(ui.text(format!("A handmade cup, {} glaze, three stars or better", glaze.name()), 23.0, SOFT));
                            }
                        }
                    });
                });
                row.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(4), ..default() }).with_children(|pay| {
                    pay.spawn(Node { align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|line| {
                        line.spawn(ui.icon("coin", 1.5));
                        line.spawn(ui.text(errand.coins.to_string(), 28.0, GOLD));
                    });
                    if ready {
                        pay.spawn(ui.text("Hand over", 23.0, GOLD));
                    }
                });
            });
        }
        if play.board.is_empty() {
            panel.spawn(ui.text("No notes today. You have helped everybody.", 28.0, CREAM));
        }
        panel.spawn(spacer());
        panel.spawn(ui.text("W/S: choose    E: hand over    Esc: leave", 22.0, SOFT));
    });
}

fn fall_asleep(mut commands: Commands, ui: Ui, play: Res<Play>, mut sounds: Sounds) {
    sounds.play("sleep");
    let today = play.today;
    let words = match today.cups {
        0 => "A quiet day. Those count too.",
        1..=3 => "A few cups, a few smiles.",
        4..=8 => "The terrace was full of voices today.",
        _ => "The whole valley smelled of coffee.",
    };
    let cover = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(12),
        ..default()
    };
    commands.spawn((DespawnOnExit(Mode::Night), Curtain(0.0), cover, BackgroundColor(INK.with_alpha(0.0)), GlobalZIndex(10))).with_children(|night| {
        night.spawn(ui.icon("moon", 4.0));
        night.spawn(ui.text(format!("End of day {}", play.day), 52.0, CREAM));
        night.spawn(ui.text(words, 30.0, SOFT));
        night.spawn(ui.text(format!("{} {} served     {} coins earned     {} in tips", today.cups, if today.cups == 1 { "cup" } else { "cups" }, today.earned, today.tips), 32.0, GOLD));
        night.spawn(ui.text("E: wake up", 24.0, SOFT));
    });
}

fn dream(
    time: Res<Time>,
    controls: Res<Controls>,
    curtain: Single<(&mut Curtain, &mut BackgroundColor)>,
    mut play: ResMut<Play>,
    mut next: ResMut<NextState<Mode>>,
    mut sounds: Sounds,
) {
    let (mut curtain, mut color) = curtain.into_inner();
    curtain.0 += time.delta_secs();
    color.0.set_alpha((curtain.0 * 1.6).min(0.96));
    if curtain.0 > 0.9 && controls.any_just_pressed(YES) {
        play.sleep();
        save::store(&play);
        sounds.play("wake");
        next.set(Mode::World);
    }
}
