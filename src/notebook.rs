//! Alma's notebook: the way from cherry to cup, her list, the neighbours, and what all the finds are for.

use bevy::prelude::*;
use coffee_sim::{
    beans::{Form, RoastLevel, Variety},
    decor::Kind,
    gear::{Part, effect},
    guests::VILLAGERS,
    material::Material,
    recipes::{RECIPES, Recipe},
    skills::{Skill, Which},
    story::Wish,
};

use crate::{
    Mode, Play,
    controls::{Control, Controls},
    guests::face_of,
    list::List,
    paper::card,
    sound::Sounds,
    ui::{INK, RUST, Ui, roast_icon, spacer, stars, variety_tag},
};

const PAGES: [&str; 8] = ["Recipes", "From cherry to cup", "Alma's list", "Neighbours", "Finds", "Forge and pack", "The cafe", "Trees and belts"];
const HAVE: Color = Color::srgb(0.24, 0.42, 0.22);

#[derive(Resource, Default)]
struct Open(usize);
#[derive(Component)]
struct Paper;

pub fn plugin(app: &mut App) {
    app.init_resource::<Open>().add_systems(OnEnter(Mode::Notebook), open).add_systems(Update, (leaf, write).chain().run_if(in_state(Mode::Notebook)));
}

fn open(mut commands: Commands, ui: Ui, play: Res<Play>, mut list: ResMut<List>, mut sounds: Sounds) {
    *list = List::new(pages(&play).len());
    sounds.play("page");
    let (_, node) = ui.window(1200.0, 770.0);
    commands.spawn((DespawnOnExit(Mode::Notebook), Paper, ui.frame(true), node));
}

fn leaf(controls: Res<Controls>, mut open: ResMut<Open>, mut next: ResMut<NextState<Mode>>, mut sounds: Sounds) {
    if controls.any_just_pressed([Control::Journal, Control::Back, Control::Use, Control::Enter]) {
        sounds.play("page");
        next.set(Mode::World);
        return;
    }
    let step = controls.just_pressed(Control::Right) as usize + (PAGES.len() - 1) * controls.just_pressed(Control::Left) as usize;
    if step > 0 {
        sounds.play("page");
        open.0 = (open.0 + step) % PAGES.len();
    }
}

fn write(mut commands: Commands, ui: Ui, open: Res<Open>, list: Res<List>, play: Res<Play>, paper: Single<(Entity, Ref<Paper>)>) {
    if !open.is_changed() && !list.is_changed() && !paper.1.is_added() {
        return;
    }
    commands.entity(paper.0).despawn_children().with_children(|paper| {
        paper.spawn(Node { column_gap: px(26), align_items: AlignItems::End, margin: px(12).bottom(), ..default() }).with_children(|tabs| {
            for (i, page) in PAGES.into_iter().enumerate() {
                tabs.spawn(ui.text(page, if i == open.0 { 40.0 } else { 23.0 }, if i == open.0 { INK } else { RUST }));
            }
        });
        match open.0 {
            0 => recipes(paper, &ui, &play, list.row),
            1 => chain(paper, &ui, &play),
            2 => wishes(paper, &ui, &play),
            3 => neighbours(paper, &ui, &play),
            4 => finds(paper, &ui, &play),
            5 => smithy(paper, &ui, &play),
            6 => comfort(paper, &ui, &play),
            _ => growing(paper, &ui, &play),
        }
        paper.spawn(spacer());
        paper.spawn(ui.text(if open.0 == 0 { "A/D: turn the page    W/S: other recipe    J or Esc: close" } else { "A/D: turn the page    J or Esc: close" }, 22.0, RUST));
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
                    line.spawn(ui.text(recipe.name, 24.0, if play.made.contains_key(&recipe.drink) { INK } else { RUST }));
                });
            }
        });
        spread.spawn(Node { width: px(440), ..default() }).with_children(|middle| match play.pieces(recipe.drink) {
            0 => _ = middle.spawn((ui.text("You made this without any page. It must have been in your hands already.", 27.0, RUST), Node { max_width: px(420), ..default() })),
            pieces => card(middle, ui, recipe, pieces, 4.4),
        });
        spread.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), row_gap: px(8), ..default() }).with_children(|side| {
            side.spawn(ui.icon(recipe.icon, 5.0));
            side.spawn(ui.text(recipe.origin, 25.0, RUST));
            let Some(best) = play.made.get(&recipe.drink) else {
                side.spawn(ui.text("Not made yet.", 26.0, INK));
                return;
            };
            side.spawn(ui.text("Your best one:", 26.0, INK));
            stars(side, ui, best.score, 2.0);
            side.spawn(ui.text(best.cup.taste(recipe.drink).join(" "), 24.0, RUST));
        });
    });
}

fn chain(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    let have = |form: fn(Form) -> bool| match play.pantry.count(form) {
        0 => String::new(),
        n => format!("you have {n}"),
    };
    let ripe = play.plots.iter().filter(|p| p.is_ripe()).count();
    let drying = play.beds.iter().filter(|b| b.beans.is_some()).count();
    let steps: [(&str, &str, &str, String); 7] = [
        ("seed_valley", "1. Grow", "Plant seeds in the coffee fields and water them daily. Four good days make a bush, and it bears again and again.", if ripe > 0 { format!("{ripe} ripe") } else { String::new() }),
        ("cherry_valley", "2. Pick", "The red ones are for coffee. Dark ones taste of vinegar. Cloud coffee grows wild in the forest.", have(|f| f == Form::Cherry)),
        ("washed_valley", "3. Wash", "The river mill rubs the fruit off the beans. Too slow leaves them sticky, too fast breaks them.", have(|f| f == Form::Washed)),
        ("green_valley", "4. Dry", "Spread them on a bed at the sun patio. Turn them every two hours or so, or they spoil on one side.", if drying > 0 { format!("{drying} on the beds") } else { have(|f| f == Form::Green) }),
        ("medium_valley", "5. Roast", "At the brick yard. Valley is best medium, Cloud light, Ember dark. Stop at the crack you want.", have(|f| matches!(f, Form::Roasted(_)))),
        ("espresso", "6. Brew", "At the bench in your cafe. Nobody can tell you what will come out, but some have written down what worked for them.", String::new()),
        ("coin", "7. Serve", "Turn the sign to open. The ticket shows the drink and the roast they like. The closer, the better the tip.", String::new()),
    ];
    for (icon, title, text, right) in steps {
        entry(paper, ui, ui.icon(icon, 3.0), title, text, &right);
    }
    paper.spawn((ui.text("Every step keeps or loses some quality. The stars tell you how much.", 24.0, INK), Node { margin: px(8).top(), ..default() }));
}

fn wishes(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    paper.spawn((ui.text("\"Six things this valley needs before the lanterns will fly again.\"", 27.0, INK), Node { margin: px(10).bottom(), ..default() }));
    for wish in Wish::ALL {
        let done = play.granted.contains(&wish);
        let right = if done { "done".into() } else { format!("{} of {}", play.progress(wish), wish.goal()) };
        entry(paper, ui, ui.icon(if done { "check" } else { "wish" }, 3.0), wish.name(), wish.about(), &right);
    }
    let last = if play.festival_seen {
        "\"7. Keep it open.\""
    } else if play.can_light_lanterns() {
        "It is time. Go to the stone circle in the cloud forest when it gets dark."
    } else {
        "Every fulfilled wish lights a stone in the circle up in the cloud forest."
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
                column.spawn(ui.text(villager.name, 30.0, INK));
                column.spawn(ui.text(villager.role, 22.0, RUST));
            });
            row.spawn(Node { width: px(150), ..default() }).with_children(|line| {
                for i in 0..5 {
                    line.spawn(ui.icon(if i < hearts { "heart" } else { "heart_empty" }, 1.7));
                }
            });
            if !play.friendship.contains_key(villager.id) {
                row.spawn(ui.text("You haven't served them yet.", 23.0, RUST));
                return;
            }
            row.spawn(ui.icon(taste.drink.icon(), 2.5));
            row.spawn(ui.icon(&roast_icon(taste.roast), 2.5));
            let mut words = format!("{}, {} roast", taste.drink.name(), taste.roast.name());
            if let Some(variety) = taste.favourite.filter(|_| hearts >= 1) {
                words += &format!(", loves {}", variety.name());
            }
            if let Some(glaze) = taste.glaze.filter(|_| hearts >= 2) {
                words += &format!(", from a cup in {}", glaze.name());
            }
            words += &format!(". Comes around {}.", villager.hour as u32);
            row.spawn((ui.text(words, 23.0, RUST), Node { flex_grow: 1.0, flex_basis: px(0), ..default() }));
        });
    }
    paper.spawn((ui.text("Friends tell you more about their taste, and at two hearts they bring you something.", 24.0, INK), Node { margin: px(8).top(), ..default() }));
}

fn finds(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    let page = |material| {
        let place = match material {
            Material::Wood => "Whispering Timber, birch walk, orchard",
            Material::Stone => "old ruins, duck pond, river mill",
            Material::Flower => "flower meadow, orchard, quiet clearing",
            Material::Berry => "quiet clearing, birch walk, duck pond",
            Material::Glowcap => "cloud forest",
            Material::Clay => "potter's bank, down by the water",
            Material::Kaolin => "cloud forest, at its east end by the river",
            Material::Copper => "Copper Hollow",
            Material::Crystal => "inside rocks",
            Material::Ironbark => "dark trees of the Whispering Timber",
            Material::Moonwood => "pale trees of the cloud forest",
            Material::Iron => "grey rocks in Copper Hollow",
            Material::Skystone => "Heather Moor",
            Material::Charcoal => "kiln, cold fires, burnt beans",
            Material::Ash => "wherever something burned",
            Material::Compost => "mill, roaster and coffee bench",
            Material::Brick => "clay beside a campfire",
        };
        let (stored, carried) = (play.stored(material), play.carried(material));
        let known = play.knows(material.id()) || stored + carried > 0;
        (material, place, known.then(|| if carried > 0 { format!("{stored} + {carried} with you") } else { stored.to_string() }))
    };
    let grid = Node { display: Display::Grid, grid_template_columns: RepeatedGridTrack::flex(3, 1.0), column_gap: px(24), row_gap: px(2), ..default() };
    paper.spawn(grid).with_children(|grid| {
        for (material, place, amount) in Material::ALL.map(page) {
            grid.spawn(Node { align_items: AlignItems::Center, column_gap: px(14), ..default() }).with_children(|row| {
                let (picture, node) = ui.icon(material.id(), 2.5);
                row.spawn((picture.with_color(if amount.is_some() { Color::WHITE } else { INK }), node));
                row.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), ..default() }).with_children(|column| {
                    let Some(amount) = &amount else {
                        column.spawn(ui.text("Something you have not held yet", 24.0, RUST));
                        return;
                    };
                    column.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|line| {
                        line.spawn(ui.text(material.name(), 27.0, INK));
                        line.spawn(ui.text(amount, 25.0, HAVE));
                    });
                    column.spawn(ui.text(format!("{} Found: {place}.", material.about()), 19.0, RUST));
                });
            });
        }
    });
    paper.spawn((ui.text("New things lie around every morning. The numbers count what is in your chests.", 24.0, INK), Node { margin: px(8).top(), ..default() }));
}

fn smithy(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    for part in Part::ALL {
        let gear = play.gear(part);
        let (icon, title) = match gear {
            Some(g) => (g.metal.name().to_lowercase(), format!("{} {}", g.metal.name(), part.name())),
            None => ("copper".into(), format!("No {} from the forge yet", part.name())),
        };
        let (picture, node) = ui.tagged("gear_icons", &format!("{}_{icon}", part.id()), 2.0);
        let picture = picture.with_color(if gear.is_some() { Color::WHITE } else { INK });
        entry(paper, ui, (picture, node), &title, part.about(), &effect(part, gear));
    }
    entry(paper, ui, ui.icon("pack", 3.0), "The backpack", "Hold E and walk along to gather things. X throws out what is on top, into a fire if you look at one. I shows what is inside, and the mouse can pull things out. What sticks out over the rim falls down again. The chests at the cafe and near the forge empty it.", &format!("{} things in it", play.pack.len()));
    paper.spawn((ui.text("\"Metal only listens while it glows. Every metal has its own fire, and every fire its own wood. Watch the colour, not the clock.\"", 24.0, INK), Node { margin: px(8).top(), max_width: px(1080), ..default() }));
}

fn comfort(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    let shelf = format!("{} on the shelf", play.cupboard.len());
    let store = format!("{} in the store room", play.storage.len());
    let charm = format!("{:.0} charm", play.charm());
    let light = roast_icon(RoastLevel::Light).replace(variety_tag(Variety::Valley), variety_tag(Variety::Cloud));
    entry(paper, ui, ui.icon("charm", 3.0), "Charm", "How lovely the cafe is. More guests come, sooner, and they tip better. Different things count more than many of the same. A table with chairs in its own colour counts extra.", &charm);
    entry(paper, ui, ui.icon("hammer", 3.0), "Furniture", "Build it at the bench in the carpenter's clearing. Then press B at the cafe to put it up, move it or change its colour. A chair needs a table within reach.", &store);
    entry(paper, ui, ui.icon("vase", 3.0), "Cups", "Shape clay on the potter's wheel, then light the kiln with two pieces of wood. After four hours the cups are done.", &shelf);
    entry(paper, ui, ui.picture("wares", 0, 3.0), "Tulip cup", "For small strong coffee. A bowl is for anything milky, a mug for tall and iced ones.", "");
    entry(paper, ui, ui.picture("wares", 5, 3.0), "Glaze", "Berries make rose, glowcaps make sky, flowers make sun. White clay turns into porcelain.", "");
    entry(paper, ui, ui.icon(&light, 3.0), "Notice board", "By the terrace. Small favours for the neighbours. They pay well and make friends.", &format!("{} notes", play.board.len()));
    let pieces = Kind::ALL.into_iter().filter(|k| play.decor.iter().any(|p| p.kind == *k)).count();
    paper.spawn((ui.text(format!("You have put up {pieces} of {} kinds of furniture.", Kind::ALL.len()), 24.0, INK), Node { margin: px(8).top(), ..default() }));
}

fn growing(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    let spend = |points: u32| format!("{points} to spend");
    let small = Skill::ALL.into_iter().map(|s| play.skills.points(Which::Of(s))).sum();
    entry(paper, ui, ui.icon("hammer", 3.0), "Twelve small trees", "One for every craft. Good work makes it grow faster. Press K anywhere and let a bud grow.", &spend(small));
    entry(paper, ui, ui.tagged("emblem", "tree", 3.0), "The great tree", "It grows from everything: work, new places, new drinks, found pages, a good night's sleep. You can look at it anywhere, but its buds open only at the six stones in the cloud forest.", &spend(play.skills.points(Which::Great)));
    entry(paper, ui, ui.tagged("growth", "lantern_full", 2.0), "Lanterns", "They change how you do things. On the great tree they often ask for something in return.", "");
    entry(paper, ui, ui.icon("crystal", 3.0), "Changing your mind", "At the stones, press X on a bud that has grown. They keep one crystal, and you can spend the point again.", &format!("you have {}", play.materials(Material::Crystal)));
    entry(paper, ui, ui.icon("drop", 3.0), "The hot spring", "Everything teaches you a quarter more until night after a bath.", if play.bathed { "still warm" } else { "" });
    entry(paper, ui, ui.tagged("belt_crate", "cherry", 3.0), "Belts", "With wood and copper at hand, press R at the mill or the patio and walk to the next machine. The belt lies where you walked. Walk back over it to roll it up, press E at the machine to connect it.", &format!("{} laid", play.belts.len()));
    entry(paper, ui, ui.tagged("belt_end", "on", 2.0), "The lever", "It stands at the start of a belt. R stops and starts it, X rolls the belt up and gives everything back. The field gets a belt once the mill can wash alone.", "");
}
