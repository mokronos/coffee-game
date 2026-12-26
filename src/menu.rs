//! The market, the notice board, and the chests.

use bevy::prelude::*;
use coffee_text::{self as text, tr};
use coffee_sim::{
    beans::{Beans, Form},
    errands::{BOARD, ERRANDS, Want},
    game::{Upgrade, Ware},
    guests::VILLAGERS,
    material::Material,
    pottery::{Body, Shape, Vessel},
};

use crate::{
    Mode, Play,
    bag::Backpack,
    controls::{Control, Controls, YES},
    guests::face_of,
    list::{List, fit},
    sound::Sounds,
    ui::{CREAM, GOLD, SOFT, Ui, bean_icon, seed_icon, spacer},
};

const VISIBLE_WARES: usize = 9;

/// What Basil says.
#[derive(Resource)]
struct Remark(&'static str);

/// The panel that is filled again whenever something changes.
#[derive(Component)]
struct Panel;

pub fn plugin(app: &mut App) {
    app.insert_resource(Remark(""))
        .add_systems(OnEnter(Mode::Market), open_market)
        .add_systems(Update, (trade, show_wares).chain().run_if(in_state(Mode::Market)))
        .add_systems(OnEnter(Mode::Board), open_board)
        .add_systems(Update, (help, show_notes).chain().run_if(in_state(Mode::Board)))
        .add_systems(OnEnter(Mode::Chest), open_chest)
        .add_systems(Update, (fetch, show_chest).chain().run_if(in_state(Mode::Chest)));
}

fn open_market(mut commands: Commands, ui: Ui, play: Res<Play>, mut remark: ResMut<Remark>, mut list: ResMut<List>) {
    remark.0 = tr!("basil-hello");
    *list = List::new(play.wares().len());
    commands.spawn((DespawnOnExit(Mode::Market), Panel, ui.window(1020.0, 740.0)));
}

fn trade(controls: Res<Controls>, list: Res<List>, mut remark: ResMut<Remark>, mut play: ResMut<Play>, mut next: ResMut<NextState<Mode>>, mut sounds: Sounds) {
    if controls.just_pressed(Control::Back) {
        sounds.play("ui_no");
        next.set(Mode::World);
        return;
    }
    let Some(row) = list.chosen() else { return };
    let Some(&ware) = play.wares().get(row) else { return };
    let done = play.trade(ware);
    sounds.play(if done { "coin" } else { "ui_no" });
    remark.0 = match (done, ware) {
        (false, _) => tr!("basil-poor"),
        (_, Ware::Milk) => tr!("basil-milk"),
        (_, Ware::Seed(_)) => tr!("basil-seed"),
        (_, Ware::Material(_)) => tr!("basil-material"),
        (_, Ware::Upgrade(_)) => tr!("basil-upgrade"),
        (_, Ware::Page(_)) => tr!("basil-page"),
        (_, Ware::Sell(_)) => tr!("basil-sell"),
    };
}

fn show_wares(mut commands: Commands, ui: Ui, mut list: ResMut<List>, remark: Res<Remark>, play: Res<Play>, panel: Single<(Entity, Ref<Panel>)>) {
    fit(&mut list, play.wares().len());
    if !(list.is_changed() || play.is_changed() || panel.1.is_added()) {
        return;
    }
    let wares = play.wares();
    commands.entity(panel.0).despawn_children().with_children(|panel| {
        panel.spawn(Node { align_items: AlignItems::Center, column_gap: px(18), margin: px(10).bottom(), ..default() }).with_children(|head| {
            head.spawn(ui.face(6, 3.0));
            head.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), ..default() }).with_children(|column| {
                column.spawn(ui.text(tr!("market"), 34.0, CREAM));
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
                row.spawn((Node { width: px(290), ..default() }, children![ui.text(name, 27.0, color)]));
                row.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..default() }, children![ui.text(about, 21.0, SOFT)]));
                row.spawn(ui.text(if selling { format!("+{price}") } else { price.to_string() }, 28.0, if selling { GOLD } else { color }));
            });
        }
        panel.spawn(spacer());
        panel.spawn(ui.text(tr!("keys-market"), 22.0, SOFT));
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
        Upgrade::Mirror => "mirror",
    }
}

fn describe(ware: Ware, play: &Play) -> (String, String) {
    match ware {
        Ware::Milk => (tr!("ware-milk").into(), tr!("ware-milk.about", count = play.milk)),
        Ware::Seed(v) => (tr!("ware-seed", variety = v.name()), v.notes().into()),
        Ware::Material(m) => (m.name().into(), tr!("ware-material", about = m.about(), count = play.materials(m))),
        Ware::Upgrade(u) => (u.name().into(), u.about().into()),
        Ware::Page(d) => (tr!("ware-page").into(), tr!("ware-page.about", origin = d.recipe().map_or("", |r| r.origin()))),
        Ware::Sell(i) => {
            let cup = &play.cupboard[i];
            (tr!("ware-sell", cup = cup.name()), tr!("ware-sell.about", words = quality_words(cup.quality)))
        }
    }
}

pub fn quality_words(quality: f32) -> &'static str {
    match quality {
        q if q > 0.9 => tr!("quality-best"),
        q if q > 0.7 => tr!("quality-good"),
        q if q > 0.45 => tr!("quality-fair"),
        _ => tr!("quality-poor"),
    }
}

fn open_board(mut commands: Commands, ui: Ui, play: Res<Play>, mut list: ResMut<List>, mut sounds: Sounds) {
    sounds.play("page");
    *list = List::new(play.board.len());
    commands.spawn((DespawnOnExit(Mode::Board), Panel, ui.window(880.0, 600.0)));
}

fn help(controls: Res<Controls>, list: Res<List>, mut play: ResMut<Play>, mut next: ResMut<NextState<Mode>>, mut sounds: Sounds) {
    if controls.just_pressed(Control::Back) || play.board.is_empty() && controls.any_just_pressed(YES) {
        sounds.play("ui_no");
        next.set(Mode::World);
        return;
    }
    let Some(note) = list.chosen() else { return };
    if play.fulfil(note) {
        sounds.play("quest");
        sounds.play("coin");
    } else {
        sounds.play("ui_no");
    }
}

fn show_notes(mut commands: Commands, ui: Ui, mut list: ResMut<List>, play: Res<Play>, panel: Single<(Entity, Ref<Panel>)>) {
    fit(&mut list, play.board.len());
    if !(list.is_changed() || play.is_changed() || panel.1.is_added()) {
        return;
    }
    commands.entity(panel.0).despawn_children().with_children(|panel| {
        panel.spawn(ui.text(tr!("board"), 38.0, CREAM));
        let news = if play.board.len() < BOARD { tr!("board-news") } else { tr!("board-full") };
        panel.spawn((ui.text(news, 24.0, SOFT), Node { margin: px(12).bottom(), ..default() }));
        for (i, &errand) in play.board.iter().enumerate() {
            let errand = &ERRANDS[errand];
            let ready = play.can_fulfil(i);
            let who = VILLAGERS.iter().find(|v| v.id == errand.who).map_or(tr!("somebody"), |v| v.name());
            ui.row(panel, i).with_children(|row| {
                row.spawn(ui.face(face_of(errand.who), 3.0));
                row.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), row_gap: px(2), ..default() }).with_children(|column| {
                    column.spawn(ui.text(who, 28.0, GOLD));
                    column.spawn(ui.text(errand.text(), 25.0, CREAM));
                    column.spawn(Node { align_items: AlignItems::Center, column_gap: px(8), ..default() }).with_children(|line| {
                        match errand.want {
                            Want::Material(m, n) => {
                                line.spawn(ui.icon(m.id(), 2.0));
                                line.spawn(ui.text(tr!("have-of", have = play.materials(m).min(n), goal = n, what = text::inside(m.name())), 23.0, SOFT));
                            }
                            Want::Roasted(variety, level, n) => {
                                let beans = Beans { variety, form: Form::Roasted(level), quality: 1.0, amount: n };
                                let have = play.pantry.stacks(|f| f == beans.form).iter().filter(|b| b.variety == variety).map(|b| b.amount).sum::<u32>();
                                line.spawn(ui.icon(&bean_icon(&beans), 2.0));
                                line.spawn(ui.text(tr!("have-of", have = have.min(n), goal = n, what = beans.name()), 23.0, SOFT));
                            }
                            Want::Vessel(glaze) => {
                                let example = Vessel { shape: Shape::Mug, body: Body::Earthenware, glaze, quality: 1.0 };
                                line.spawn(ui.picture("wares", example.frame(), 2.0));
                                line.spawn(ui.text(tr!("have-cup", glaze = glaze.name()), 23.0, SOFT));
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
                        pay.spawn(ui.text(tr!("hand-over"), 23.0, GOLD));
                    }
                });
            });
        }
        if play.board.is_empty() {
            panel.spawn(ui.text(tr!("board-empty"), 28.0, CREAM));
        }
        panel.spawn(spacer());
        panel.spawn(ui.text(tr!("keys-board"), 22.0, SOFT));
    });
}

fn stored(play: &Play) -> Vec<Material> {
    Material::ALL.into_iter().filter(|&m| play.stored(m) > 0).collect()
}

fn open_chest(mut commands: Commands, ui: Ui, play: Res<Play>, mut list: ResMut<List>, mut sounds: Sounds) {
    sounds.play("lift");
    *list = List::new(stored(&play).len());
    commands.spawn((DespawnOnExit(Mode::Chest), Panel, ui.window(760.0, 640.0)));
}

/// Takes one thing at a time along.
fn fetch(controls: Res<Controls>, list: Res<List>, mut play: ResMut<Play>, mut pack: ResMut<Backpack>, mut next: ResMut<NextState<Mode>>, mut sounds: Sounds) {
    let all = stored(&play);
    if controls.just_pressed(Control::Back) || all.is_empty() && controls.any_just_pressed(YES) {
        sounds.play("ui_no");
        next.set(Mode::World);
        return;
    }
    let Some(&what) = list.chosen().and_then(|row| all.get(row)) else { return };
    if !play.fetch(what) {
        sounds.play("ui_no");
        return;
    }
    sounds.play("pickup");
    if play.has_pocket(what) {
        play.pockets.push(what);
    } else {
        pack.stow(&mut play, what);
    }
}

fn show_chest(mut commands: Commands, ui: Ui, mut list: ResMut<List>, play: Res<Play>, panel: Single<(Entity, Ref<Panel>)>) {
    fit(&mut list, stored(&play).len());
    if !(list.is_changed() || play.is_changed() || panel.1.is_added()) {
        return;
    }
    let all = stored(&play);
    commands.entity(panel.0).despawn_children().with_children(|panel| {
        panel.spawn(ui.text(tr!("chest"), 38.0, CREAM));
        let words = if all.is_empty() { tr!("chest-empty") } else { tr!("chest-full") };
        panel.spawn((ui.text(words, 24.0, SOFT), Node { margin: px(12).bottom(), ..default() }));
        for i in list.window(VISIBLE_WARES) {
            let material = all[i];
            ui.row(panel, i).with_children(|row| {
                row.spawn(ui.icon(material.id(), 2.0));
                row.spawn((Node { flex_grow: 1.0, ..default() }, children![ui.text(material.name(), 28.0, CREAM)]));
                if play.carried(material) > 0 {
                    row.spawn(ui.text(tr!("with-you", count = play.carried(material)), 23.0, SOFT));
                }
                row.spawn((Node { width: px(70), justify_content: JustifyContent::End, ..default() }, children![ui.text(play.stored(material).to_string(), 28.0, GOLD)]));
            });
        }
        panel.spawn(spacer());
        panel.spawn(ui.text(tr!("keys-chest"), 22.0, SOFT));
    });
}
