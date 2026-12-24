//! Alma's notebook: what there is to discover, the way from cherry to cup, her list, the neighbours, and what all the finds are for.

use bevy::prelude::*;
use coffee_text::{self as text, tr};
use coffee_sim::{
    almanac::Chapter,
    beans::{Form, RoastLevel, Variety},
    decor::Kind,
    gear::{Part, effect},
    guests::VILLAGERS,
    material::Material,
    recipes::{RECIPES, Recipe},
    skills::Which,
    story::Wish,
};

use crate::{
    Mode, Play,
    controls::{Control, Controls},
    discoveries::{self, Guide},
    guests::face_of,
    list::List,
    paper::card,
    sound::Sounds,
    ui::{INK, RUST, Ui, roast_icon, spacer, stars, variety_tag},
};

const PAGES: [&str; 9] = ["discoveries", "recipes", "chain", "list", "neighbours", "finds", "forge", "cafe", "you"];
const HAVE: Color = Color::srgb(0.24, 0.42, 0.22);

#[derive(Resource, Default)]
struct Open(usize);
#[derive(Component)]
struct Paper;

pub fn plugin(app: &mut App) {
    app.init_resource::<Open>().add_systems(OnEnter(Mode::Notebook), open).add_systems(Update, (leaf, write).chain().run_if(in_state(Mode::Notebook)));
}

/// How many rows of the page can be chosen.
fn rows(page: usize, play: &Play) -> usize {
    match page {
        0 => Chapter::ALL.len(),
        1 => pages(play).len(),
        5 => Material::ALL.len(),
        _ => 0,
    }
}

fn open(mut commands: Commands, ui: Ui, play: Res<Play>, open: Res<Open>, mut list: ResMut<List>, mut sounds: Sounds) {
    *list = List::new(rows(open.0, &play));
    sounds.play("page");
    let (_, node) = ui.window(1200.0, 770.0);
    commands.spawn((DespawnOnExit(Mode::Notebook), Paper, ui.frame(true), node));
}

fn leaf(controls: Res<Controls>, play: Res<Play>, mut list: ResMut<List>, mut open: ResMut<Open>, mut next: ResMut<NextState<Mode>>, mut sounds: Sounds) {
    if controls.any_just_pressed([Control::Journal, Control::Back, Control::Use, Control::Enter]) {
        sounds.play("page");
        next.set(Mode::World);
        return;
    }
    let step = controls.just_pressed(Control::Right) as usize + (PAGES.len() - 1) * controls.just_pressed(Control::Left) as usize;
    if step > 0 {
        sounds.play("page");
        open.0 = (open.0 + step) % PAGES.len();
        *list = List::new(rows(open.0, &play));
    }
}

fn write(mut commands: Commands, ui: Ui, open: Res<Open>, list: Res<List>, play: Res<Play>, guide: Res<Guide>, paper: Single<(Entity, Ref<Paper>)>) {
    if !open.is_changed() && !list.is_changed() && !paper.1.is_added() {
        return;
    }
    commands.entity(paper.0).despawn_children().with_children(|paper| {
        paper.spawn(Node { column_gap: px(26), align_items: AlignItems::End, margin: px(12).bottom(), ..default() }).with_children(|tabs| {
            for (i, page) in PAGES.into_iter().enumerate() {
                tabs.spawn(ui.text(text::name("page", page), if i == open.0 { 40.0 } else { 23.0 }, if i == open.0 { INK } else { RUST }));
            }
        });
        match open.0 {
            0 => discoveries::page(paper, &ui, &play, &guide, list.row),
            1 => recipes(paper, &ui, &play, list.row),
            2 => chain(paper, &ui, &play),
            3 => wishes(paper, &ui, &play),
            4 => neighbours(paper, &ui, &play),
            5 => finds(paper, &ui, &play, list.row),
            6 => smithy(paper, &ui, &play),
            7 => comfort(paper, &ui, &play),
            _ => yourself(paper, &ui, &play),
        }
        paper.spawn(spacer());
        paper.spawn(ui.text(if rows(open.0, &play) > 0 { tr!("keys-notebook-list") } else { tr!("keys-notebook") }, 22.0, RUST));
    });
}

/// A picture, a title and a text next to each other, with something at the right end.
fn entry(paper: &mut ChildSpawnerCommands, ui: &Ui, icon: (ImageNode, Node), title: &str, text: &str, right: &str) {
    paper.spawn(Node { align_items: AlignItems::Center, column_gap: px(18), padding: px(1).vertical(), ..default() }).with_children(|row| {
        row.spawn(Node { width: px(76), justify_content: JustifyContent::Center, ..default() }).with_child(icon);
        row.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), ..default() }).with_children(|column| {
            column.spawn(ui.text(title, 29.0, INK));
            column.spawn(ui.text(text, 23.0, RUST));
        });
        row.spawn((ui.text(right, 26.0, HAVE), TextLayout::justify(Justify::Right), Node { max_width: px(230), ..default() }));
    });
}

fn pages(play: &Play) -> Vec<&'static Recipe> {
    RECIPES.iter().filter(|r| play.pieces(r.drink) > 0 || play.made.contains_key(&r.drink)).collect()
}

/// The pages that have turned up, the open one large, and what came of it so far.
fn recipes(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play, row: usize) {
    let pages = pages(play);
    let Some(recipe) = pages.get(row) else { return };
    paper.spawn(Node { column_gap: px(30), ..default() }).with_children(|spread| {
        spread.spawn(Node { width: px(300), flex_direction: FlexDirection::Column, ..default() }).with_children(|column| {
            for (i, recipe) in pages.iter().enumerate() {
                ui.row(column, i).insert(Node { align_items: AlignItems::Center, column_gap: px(10), padding: UiRect::axes(px(8), px(1)), ..default() }).with_children(|line| {
                    line.spawn(ui.icon(recipe.icon, 1.5));
                    line.spawn(ui.text(recipe.name(), 24.0, if play.made.contains_key(&recipe.drink) { INK } else { RUST }));
                });
            }
        });
        spread.spawn(Node { width: px(440), ..default() }).with_children(|middle| match play.pieces(recipe.drink) {
            0 => _ = middle.spawn((ui.text(tr!("recipe-no-page"), 27.0, RUST), Node { max_width: px(420), ..default() })),
            pieces => card(middle, ui, recipe, pieces, 4.4),
        });
        spread.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), row_gap: px(8), ..default() }).with_children(|side| {
            side.spawn(ui.icon(recipe.icon, 5.0));
            side.spawn(ui.text(recipe.origin(), 25.0, RUST));
            let Some(best) = play.made.get(&recipe.drink) else {
                side.spawn(ui.text(tr!("recipe-not-made"), 26.0, INK));
                return;
            };
            side.spawn(ui.text(tr!("recipe-best"), 26.0, INK));
            stars(side, ui, best.score, 2.0);
            side.spawn(ui.text(best.cup.taste(recipe.drink).join(" "), 24.0, RUST));
        });
    });
}

fn chain(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    let have = |form: fn(Form) -> bool| match play.pantry.count(form) {
        0 => String::new(),
        n => tr!("have", count = n),
    };
    let ripe = play.plots.iter().filter(|p| p.is_ripe()).count();
    let drying = play.beds.iter().filter(|b| b.beans.is_some()).count();
    let steps: [(&str, &str, &str, String); 7] = [
        ("seed_valley", tr!("chain-grow"), tr!("chain-grow.about"), if ripe > 0 { tr!("chain-ripe", count = ripe) } else { String::new() }),
        ("cherry_valley", tr!("chain-pick"), tr!("chain-pick.about"), have(|f| f == Form::Cherry)),
        ("washed_valley", tr!("chain-wash"), tr!("chain-wash.about"), have(|f| f == Form::Washed)),
        ("green_valley", tr!("chain-dry"), tr!("chain-dry.about"), if drying > 0 { tr!("chain-drying", count = drying) } else { have(|f| f == Form::Green) }),
        ("medium_valley", tr!("chain-roast"), tr!("chain-roast.about"), have(|f| matches!(f, Form::Roasted(_)))),
        ("espresso", tr!("chain-brew"), tr!("chain-brew.about"), String::new()),
        ("coin", tr!("chain-serve"), tr!("chain-serve.about"), String::new()),
    ];
    for (icon, title, text, right) in steps {
        entry(paper, ui, ui.icon(icon, 3.0), title, text, &right);
    }
    paper.spawn((ui.text(tr!("chain-stars"), 24.0, INK), Node { margin: px(8).top(), ..default() }));
}

fn wishes(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    paper.spawn((ui.text(tr!("list-heading"), 27.0, INK), Node { margin: px(10).bottom(), ..default() }));
    for wish in Wish::ALL {
        let done = play.granted.contains(&wish);
        let right = if done { tr!("list-done").into() } else { tr!("progress", done = play.progress(wish), goal = wish.goal()) };
        entry(paper, ui, ui.icon(if done { "check" } else { "wish" }, 3.0), wish.name(), wish.about(), &right);
    }
    let last = if play.festival_seen {
        tr!("list-last")
    } else if play.can_light_lanterns() {
        tr!("list-time")
    } else {
        tr!("list-stones")
    };
    paper.spawn((ui.text(last, 27.0, INK), Node { margin: px(12).top(), ..default() }));
}

fn neighbours(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    for villager in &VILLAGERS {
        let hearts = play.hearts(villager.id);
        let taste = &villager.taste;
        paper.spawn(Node { align_items: AlignItems::Center, column_gap: px(18), padding: px(4).vertical(), ..default() }).with_children(|row| {
            row.spawn(ui.face(face_of(villager.id), 3.0));
            row.spawn(Node { flex_direction: FlexDirection::Column, width: px(210), ..default() }).with_children(|column| {
                column.spawn(ui.text(villager.name(), 30.0, INK));
                column.spawn(ui.text(villager.role(), 22.0, RUST));
            });
            row.spawn(Node { width: px(150), ..default() }).with_children(|line| {
                for i in 0..5 {
                    line.spawn(ui.icon(if i < hearts { "heart" } else { "heart_empty" }, 1.7));
                }
            });
            if !play.friendship.contains_key(villager.id) {
                row.spawn(ui.text(tr!("neighbour-unknown"), 23.0, RUST));
                return;
            }
            row.spawn(ui.icon(taste.drink.icon(), 2.5));
            row.spawn(ui.icon(&roast_icon(taste.roast), 2.5));
            let mut words = tr!("order-roasted", drink = taste.drink.name(), roast = taste.roast.name());
            if let Some(variety) = taste.favourite.filter(|_| hearts >= 1) {
                words += &tr!("taste-variety", variety = variety.name());
            }
            if let Some(glaze) = taste.glaze.filter(|_| hearts >= 2) {
                words += &tr!("taste-glaze", glaze = glaze.name());
            }
            words += &tr!("taste-hour", hour = villager.hour as u32);
            row.spawn((ui.text(words, 23.0, RUST), Node { flex_grow: 1.0, flex_basis: px(0), ..default() }));
        });
    }
    paper.spawn((ui.text(tr!("neighbours-note"), 24.0, INK), Node { margin: px(8).top(), ..default() }));
}

fn finds(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play, row: usize) {
    let known = |material: Material| play.knows(material.id()) || play.stored(material) + play.carried(material) > 0;
    let picture = |material: Material, size: f32| {
        let (picture, node) = ui.icon(material.id(), size);
        (picture.with_color(if known(material) { Color::WHITE } else { INK }), node)
    };
    paper.spawn(Node { column_gap: px(44), ..default() }).with_children(|spread| {
        spread.spawn(Node { width: px(420), flex_direction: FlexDirection::Column, ..default() }).with_children(|column| {
            for (i, material) in Material::ALL.into_iter().enumerate() {
                ui.row(column, i).insert(Node { align_items: AlignItems::Center, column_gap: px(12), padding: UiRect::axes(px(8), px(1)), ..default() }).with_children(|line| {
                    line.spawn(picture(material, 1.5));
                    if !known(material) {
                        line.spawn(ui.text("?", 24.0, RUST));
                        return;
                    }
                    line.spawn((ui.text(material.name(), 24.0, INK), Node { flex_grow: 1.0, ..default() }));
                    line.spawn(ui.text(play.stored(material).to_string(), 24.0, HAVE));
                });
            }
        });
        let material = Material::ALL[row];
        spread.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), row_gap: px(12), ..default() }).with_children(|side| {
            side.spawn(picture(material, 6.0));
            if !known(material) {
                side.spawn(ui.text(tr!("finds-unknown"), 28.0, RUST));
                return;
            }
            side.spawn(ui.text(material.name(), 34.0, INK));
            side.spawn(ui.text(tr!("finds-about", about = material.about(), place = material.place()), 26.0, RUST));
            let carried = play.carried(material);
            if carried > 0 {
                side.spawn(ui.text(tr!("finds-with-you", stored = play.stored(material), carried = carried), 26.0, HAVE));
            }
        });
    });
    paper.spawn((ui.text(tr!("finds-note"), 24.0, INK), Node { margin: px(8).top(), ..default() }));
}

fn smithy(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    for part in Part::ALL {
        let gear = play.gear(part);
        let (icon, title) = match gear {
            Some(g) => (g.metal.id().to_string(), tr!("forged", metal = g.metal.name(), part = text::inside(part.name()))),
            None => ("copper".into(), tr!("forge-none", part = text::inside(part.name()))),
        };
        let (picture, node) = ui.tagged("gear_icons", &format!("{}_{icon}", part.id()), 2.0);
        let picture = picture.with_color(if gear.is_some() { Color::WHITE } else { INK });
        entry(paper, ui, (picture, node), &title, part.about(), &effect(part, gear));
    }
    entry(paper, ui, ui.icon("pack", 3.0), tr!("pack"), tr!("pack.about"), &tr!("pack-things", count = play.pack.len()));
    paper.spawn((ui.text(tr!("forge-note"), 24.0, INK), Node { margin: px(8).top(), max_width: px(1080), ..default() }));
}

fn comfort(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    let shelf = tr!("shelf-count", count = play.cupboard.len());
    let store = tr!("store-count", count = play.storage.len());
    let charm = tr!("charm-count", count = (play.charm()).round());
    let light = roast_icon(RoastLevel::Light).replace(variety_tag(Variety::Valley), variety_tag(Variety::Cloud));
    entry(paper, ui, ui.icon("charm", 3.0), tr!("cafe-charm"), tr!("cafe-charm.about"), &charm);
    entry(paper, ui, ui.icon("hammer", 3.0), tr!("cafe-furniture"), tr!("cafe-furniture.about"), &store);
    entry(paper, ui, ui.icon("vase", 3.0), tr!("cafe-cups"), tr!("cafe-cups.about"), &shelf);
    entry(paper, ui, ui.picture("wares", 0, 3.0), tr!("cafe-shapes"), tr!("cafe-shapes.about"), "");
    entry(paper, ui, ui.picture("wares", 5, 3.0), tr!("cafe-glaze"), tr!("cafe-glaze.about"), "");
    entry(paper, ui, ui.icon(&light, 3.0), tr!("cafe-board"), tr!("cafe-board.about"), &tr!("cafe-notes", count = play.board.len()));
    let pieces = Kind::ALL.into_iter().filter(|k| play.decor.iter().any(|p| p.kind == *k)).count();
    paper.spawn((ui.text(tr!("cafe-kinds", pieces = pieces, goal = Kind::ALL.len()), 24.0, INK), Node { margin: px(8).top(), ..default() }));
}

/// How good somebody has become at everything.
fn yourself(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    let grid = Node { display: Display::Grid, grid_template_columns: RepeatedGridTrack::flex(3, 1.0), column_gap: px(28), row_gap: px(10), margin: px(14).bottom(), ..default() };
    paper.spawn(grid).with_children(|grid| {
        for which in Which::all() {
            let (level, points) = (play.skills.level(which), play.skills.points(which));
            let mut cell = grid.spawn(Node { align_items: AlignItems::Center, column_gap: px(14), ..default() });
            if which == Which::Great {
                cell.insert(Node { align_items: AlignItems::Center, column_gap: px(14), grid_column: GridPlacement::span(3), ..default() });
            }
            cell.with_children(|cell| {
                if which == Which::Great {
                    cell.spawn(ui.tagged("player", "idle", 3.0));
                }
                cell.spawn(match which {
                    Which::Great => ui.tagged("emblem", "tree", 3.0),
                    Which::Of(skill) => ui.icon(skill.icon(), 2.0),
                });
                cell.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), row_gap: px(3), ..default() }).with_children(|column| {
                    column.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|line| {
                        line.spawn(ui.text(which.name(), 25.0, INK));
                        line.spawn(ui.text(if points > 0 { tr!("points", count = points) } else { String::new() }, 21.0, HAVE));
                        line.spawn(ui.text(tr!("level", level = level.level), 23.0, RUST));
                    });
                    discoveries::bar(column, None, level.done as f32 / level.step as f32);
                });
            });
        }
    });
    entry(paper, ui, ui.icon("crystal", 3.0), tr!("crystal-undo"), tr!("crystal-undo.about"), &tr!("have", count = play.materials(Material::Crystal)));
    entry(paper, ui, ui.icon("drop", 3.0), tr!("spring"), tr!("spring.about"), if play.bathed { tr!("spring-warm") } else { "" });
    entry(paper, ui, ui.tagged("belt_crate", "cherry", 3.0), tr!("belts"), tr!("belts.about"), &tr!("belts-count", count = play.belts.len()));
}
