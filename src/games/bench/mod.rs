//! The coffee bench. Nothing here says what to make: things are taken, used and put into other things,
//! and what is in the cup at the end decides what it is called.

mod grind;
mod lever;
mod pour;
mod sand;
mod drip;
mod steam;
mod toss;

#[cfg(feature = "dev")]
pub use pour::{Autopilot, Hand as PouringHand};

use bevy::{prelude::*, sprite::Anchor};
use coffee_text::{self as text, tr};
use coffee_sim::{
    beans::Form,
    gear,
    beans::RoastLevel,
    brew::{Brewed, Charge, Cup, Extra, Extras, Filter, Lever, Milk, Pot, Pull},
    game::Upgrade,
    recipes::{Drink, RECIPES},
};

use super::{
    open_overlay, outcome,
    scene::{Hands, Remarks, at, footer, forget, node, stage},
};
use crate::{
    Eye, Mode, Play,
    anim::{Animation, Sheets},
    controls::Control,
    fx::{Fx, Puff},
    paper::card,
    save::Opened,
    ui::{CREAM, INK, SOFT, Ui, set_text, variety_tag},
};

/// What is being carried from one tool to another.
#[derive(Clone, Copy, Default)]
pub enum Held {
    #[default]
    Nothing,
    Grounds(Charge),
    Extra(Extra),
    Coffee(Brewed),
    Milk(Milk),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tool {
    Board,
    #[default]
    Grinder,
    Machine,
    Jug,
    Pot,
    Filter,
    Tins,
    Cup,
    Sink,
    Jar(Extra),
}

/// Everything on the bench. It stays there while you walk away.
#[derive(Resource, Default)]
pub struct Bench {
    pub held: Held,
    pub jar: Option<Charge>,
    pub lever: Option<Lever>,
    pub pot: Pot,
    pub filter: Option<Filter>,
    pub milk: Option<Milk>,
    pub cup: Cup,
    pub pull: Option<Pull>,
    pub on: Tool,
    /// Where the last ingredient went.
    vessel: Option<Tool>,
    pinned: usize,
    notch: Option<u8>,
}

#[derive(Component)]
struct Shown(Tool);
/// The thing in your hand.
#[derive(Component)]
struct Carried;
#[derive(Component)]
struct Label;
#[derive(Component)]
struct Contents;
/// The pinned recipe, small on the board or large in front of it.
#[derive(Component)]
struct Pinned;

const ROW: [(Tool, &str, f32); 8] = [
    (Tool::Grinder, "tool_grinder", 36.0),
    (Tool::Machine, "tool_machine", 114.0),
    (Tool::Jug, "tool_milk", 178.0),
    (Tool::Pot, "tool_pot", 230.0),
    (Tool::Filter, "tool_filter", 296.0),
    (Tool::Tins, "tool_jugs", 352.0),
    (Tool::Cup, "tool_cup", 402.0),
    (Tool::Sink, "tool_sink", 445.0),
];
const FEET: f32 = 202.0;
const SHELF: f32 = 85.0;
/// Scenes of single tools.
pub const CLOSE: [Mode; 7] = [Mode::Grind, Mode::Lever, Mode::Sand, Mode::Drip, Mode::Steam, Mode::Toss, Mode::Pour];

fn jar_x(extra: Extra) -> f32 {
    151.0 + 40.0 * extra as usize as f32
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Bench>()
        .add_observer(|_: On<Opened>, mut bench: ResMut<Bench>| *bench = default())
        .add_plugins((grind::plugin, lever::plugin, sand::plugin, drip::plugin, steam::plugin, toss::plugin, pour::plugin))
        .add_systems(OnEnter(Mode::Bench), enter)
        .add_systems(Update, (choose, act).chain().run_if(in_state(Mode::Bench)).run_if(not(any_with_component::<super::Outcome>)))
        .add_systems(Update, (show, pin).chain().run_if(in_state(Mode::Bench)))
        .add_systems(Update, (step_back, forget));
}

/// Back from a close-up to the bench. What was begun stays as it is.
fn step_back(mode: Res<State<Mode>>, hands: Hands, mut next: ResMut<NextState<Mode>>) {
    if CLOSE.contains(&mode) && hands.keys.just_pressed(Control::Back) {
        next.set(Mode::Bench);
    }
}

fn owned(tool: Tool, play: &Play) -> bool {
    match tool {
        Tool::Pot => play.has(Upgrade::Pot),
        Tool::Filter => play.has(Upgrade::Filter),
        Tool::Tins => play.has(Upgrade::Jugs),
        _ => true,
    }
}

fn enter(mut commands: Commands, ui: Ui, play: Res<Play>, camera: Single<Entity, With<Eye>>, mut bench: ResMut<Bench>) {
    if !owned(bench.on, &play) {
        bench.on = Tool::Grinder;
    }
    open_overlay(&mut commands, *camera, Mode::Bench).with_children(|scene| {
        scene.spawn((ui.sheets.still("coffee_bench", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        for (tool, sheet, x) in ROW {
            if owned(tool, &play) {
                scene.spawn((Shown(tool), ui.sheets.looping(sheet, "idle"), at(x, FEET, 2.0)));
            }
        }
        for extra in Extra::ALL {
            let mut jar = ui.sheets.tagged("jars", extra.id());
            jar.color.set_alpha(if play.has_extra(extra) { 1.0 } else { 0.35 });
            scene.spawn((Shown(Tool::Jar(extra)), jar, Anchor::BOTTOM_CENTER, at(jar_x(extra), SHELF, 2.0)));
        }
        scene.spawn((Carried, ui.sheets.tagged("icons", "drop"), at(0.0, 0.0, 6.0), Visibility::Hidden));
    });
    stage(&mut commands, Mode::Bench).with_children(|stage| {
        stage.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..node(80.0, 205.0, 320.0, 36.0) }).with_children(|middle| {
            let plate = Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::axes(px(22), px(6)), ..default() };
            middle.spawn((plate, BackgroundColor(INK.with_alpha(0.8)))).with_children(|plate| {
                plate.spawn((Label, ui.text("", 32.0, CREAM)));
                plate.spawn((Contents, ui.text("", 23.0, SOFT), TextLayout::justify(Justify::Center)));
            });
        });
        stage.spawn((Pinned, node(0.0, 0.0, 480.0, 270.0)));
        footer(stage, &ui, tr!("bench-keys"));
    });
}

fn choose(hands: Hands, play: Res<Play>, sheets: Res<Sheets>, mut bench: ResMut<Bench>, mut next: ResMut<NextState<Mode>>, mut fx: Fx) {
    if hands.keys.just_pressed(Control::Back) {
        next.set(Mode::World);
        return;
    }
    let row: Vec<Tool> = [Tool::Board].into_iter().chain(ROW.map(|(tool, ..)| tool)).filter(|&t| owned(t, &play)).collect();
    let x_of = |tool: Tool| ROW.iter().find(|(t, ..)| *t == tool).map_or(0.0, |(.., x)| *x);
    let mut on = bench.on;
    let step = hands.sideways();
    let around = |i: usize, n: usize| (i as i32 + step).rem_euclid(n as i32) as usize;
    if let Tool::Jar(extra) = on {
        on = Tool::Jar(Extra::ALL[around(extra as usize, Extra::ALL.len())]);
        if hands.keys.just_pressed(Control::Down) {
            on = nearest(row.iter().copied().skip(1).map(|t| (t, x_of(t))), jar_x(extra));
        }
    } else {
        on = row[around(row.iter().position(|&t| t == on).unwrap_or(1), row.len())];
        if hands.keys.just_pressed(Control::Up) {
            on = nearest(Extra::ALL.into_iter().map(|e| (Tool::Jar(e), jar_x(e))), x_of(on));
        }
    }
    if (hands.moved() || hands.clicked())
        && let Some(p) = hands.pointer()
    {
        let tools = ROW.into_iter().filter(|(tool, ..)| owned(*tool, &play)).map(|(tool, sheet, x)| (tool, x, FEET, sheets.size(sheet)));
        let jars = Extra::ALL.into_iter().map(|e| (Tool::Jar(e), jar_x(e), SHELF, sheets.size("jars")));
        let mut under = tools.chain(jars).filter(|(_, x, feet, size)| (p.x - x).abs() < size.x / 2.0 && (feet - size.y..*feet).contains(&p.y));
        let board = Rect::new(10.0, 14.0, 112.0, 116.0).contains(p).then_some(Tool::Board);
        on = under.next().map(|(tool, ..)| tool).or(board).unwrap_or(on);
    }
    if on != bench.on {
        bench.on = on;
        fx.sounds.play("ui_move");
    }
}

fn nearest(all: impl Iterator<Item = (Tool, f32)>, x: f32) -> Tool {
    all.min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs())).map_or(Tool::Grinder, |(tool, _)| tool)
}

fn known(play: &Play) -> Vec<Drink> {
    RECIPES.iter().filter(|r| play.pieces(r.drink) > 0).map(|r| r.drink).collect()
}

fn act(
    mut commands: Commands,
    hands: Hands,
    ui: Ui,
    mut bench: ResMut<Bench>,
    mut play: ResMut<Play>,
    mut next: ResMut<NextState<Mode>>,
    mut remarks: Remarks,
    mut fx: Fx,
) {
    if hands.keys.just_pressed(Control::Swap) {
        bench.pinned += 1;
        fx.sounds.play("page");
    }
    if !(hands.keys.any_just_pressed(crate::controls::YES) || hands.clicked()) {
        return;
    }
    let bench = &mut *bench;
    let mut deny = |fx: &mut Fx, text: &str| {
        fx.sounds.play("ui_no");
        remarks.say(text);
    };
    match (bench.on, bench.held) {
        (Tool::Board, _) => {
            bench.pinned += 1;
            fx.sounds.play("page");
        }
        (Tool::Jar(extra), held) => {
            if let Held::Extra(old) = held {
                play.return_extra(old);
                bench.held = Held::Nothing;
            } else if !matches!(held, Held::Nothing) {
                return deny(&mut fx, tr!("bench-hands-full"));
            }
            if matches!(held, Held::Extra(old) if old == extra) {
                fx.sounds.play("place");
                return;
            }
            if !play.take_extra(extra) {
                return deny(&mut fx, tr!("bench-jar-empty"));
            }
            bench.held = Held::Extra(extra);
            fx.sounds.play(sound_of(extra));
            bench.on = bench.vessel.unwrap_or(Tool::Cup);
        }
        (Tool::Grinder, Held::Nothing) => next.set(Mode::Grind),
        (Tool::Grinder, Held::Grounds(charge)) => {
            bench.held = Held::Nothing;
            if !charge.is_fruit() {
                bench.jar = Some(charge);
            }
            next.set(Mode::Grind);
        }
        (Tool::Machine, Held::Grounds(charge)) if charge.is_fruit() => deny(&mut fx, tr!("bench-machine-fruit")),
        (Tool::Machine, Held::Grounds(charge)) => {
            if bench.lever.is_some() {
                return deny(&mut fx, tr!("bench-basket-full"));
            }
            bench.lever = Some(Lever::new(charge, gear::steam(play.gear(gear::Part::Boiler)), &mut fx.dice.0));
            bench.held = Held::Nothing;
            next.set(Mode::Lever);
        }
        (Tool::Machine, Held::Nothing) if bench.lever.is_some() => next.set(Mode::Lever),
        (Tool::Machine, Held::Nothing) => deny(&mut fx, tr!("bench-basket-empty")),
        (Tool::Jug, held @ (Held::Nothing | Held::Milk(_))) => {
            if let Held::Milk(milk) = held {
                bench.milk = Some(milk);
                bench.held = Held::Nothing;
            } else if bench.milk.is_none() {
                if !play.take_milk() {
                    return deny(&mut fx, tr!("bench-no-milk"));
                }
                bench.milk = Some(Milk::default());
            }
            next.set(Mode::Steam);
        }
        (Tool::Pot, Held::Nothing) => next.set(Mode::Sand),
        (Tool::Pot, Held::Grounds(charge)) => {
            if bench.pot.charge.is_some() {
                return deny(&mut fx, tr!("bench-pot-full"));
            }
            bench.pot.charge = Some(charge);
            bench.held = Held::Nothing;
            fx.sounds.play(if charge.is_fruit() { "wash_bean" } else { "spice" });
            next.set(Mode::Sand);
        }
        (Tool::Filter, Held::Nothing) if bench.filter.is_some() => next.set(Mode::Drip),
        (Tool::Filter, Held::Nothing) => deny(&mut fx, tr!("bench-cloth-empty")),
        (Tool::Filter, Held::Grounds(charge)) if charge.is_fruit() => deny(&mut fx, tr!("bench-filter-fruit")),
        (Tool::Filter, Held::Grounds(charge)) => {
            if bench.filter.is_some() {
                return deny(&mut fx, tr!("bench-cloth-full"));
            }
            bench.filter = Some(Filter::new(charge));
            bench.held = Held::Nothing;
            next.set(Mode::Drip);
        }
        (tool @ (Tool::Pot | Tool::Cup), Held::Extra(extra)) => {
            if tool == Tool::Cup && !bench.cup.has_room(extra) {
                return deny(&mut fx, tr!("bench-cup-full"));
            }
            let fits = if tool == Tool::Pot { bench.pot.add(extra) } else { bench.cup.add(extra) };
            if !fits {
                return deny(&mut fx, tr!("bench-enough"));
            }
            fx.sounds.play(sound_of(extra));
            bench.held = Held::Nothing;
            bench.vessel = Some(tool);
            bench.on = Tool::Jar(extra);
            let x = ROW.iter().find(|(t, ..)| *t == tool).map_or(0.0, |(.., x)| *x);
            fx.puff(Puff::Spark, hands.over(x, FEET - 24.0), 0.0, 5);
        }
        (Tool::Tins, Held::Nothing) if bench.cup.coffee.is_some() => {
            bench.pull = Some(Pull::new(bench.cup.froth, &mut fx.dice.0));
            next.set(Mode::Toss);
        }
        (Tool::Tins, _) => deny(&mut fx, tr!("bench-nothing-to-throw")),
        (Tool::Cup, Held::Coffee(coffee)) => {
            if bench.cup.coffee.is_some() {
                return deny(&mut fx, tr!("bench-cup-has-coffee"));
            }
            bench.cup.pour_in(coffee);
            bench.held = Held::Nothing;
            fx.sounds.play("pour_out");
        }
        (Tool::Cup, Held::Milk(milk)) => {
            if bench.cup.coffee.is_none() {
                return deny(&mut fx, tr!("bench-milk-alone"));
            }
            if bench.cup.milk > 0.0 {
                return deny(&mut fx, tr!("bench-cup-has-milk"));
            }
            bench.milk = Some(milk);
            next.set(Mode::Pour);
        }
        (Tool::Cup, Held::Nothing) => {
            let cup = bench.cup;
            let Some((coffee, new)) = play.finish(cup) else { return deny(&mut fx, tr!("bench-no-coffee")) };
            bench.cup = Cup::default();
            let notes = cup.taste(coffee.drink).join(" ");
            let title = if new { tr!("bench-new", drink = coffee.drink.name()) } else { coffee.name() };
            fx.sounds.play(if new { "discover" } else { "cup_down" });
            if new {
                (0..5).for_each(|i| fx.puff(Puff::Spark, hands.over(140.0 + 50.0 * i as f32, 90.0), 0.0, 14));
            }
            let more = match (new, coffee.drink) {
                (true, _) => tr!("bench-news-spread"),
                (_, Drink::House) => tr!("bench-nameless"),
                _ => "",
            };
            outcome(&mut commands, &ui, Mode::Bench, Some(coffee.drink.icon()), &title, coffee.quality(), &format!("{notes}\n{more}"));
        }
        (Tool::Sink, held) => {
            let gone = match held {
                Held::Nothing if !bench.cup.is_empty() => {
                    bench.cup = Cup::default();
                    tr!("bench-cup-emptied")
                }
                Held::Nothing if !bench.pot.is_empty() => {
                    bench.pot = Pot::default();
                    tr!("bench-pot-emptied")
                }
                Held::Nothing => return deny(&mut fx, tr!("bench-nothing-to-pour")),
                Held::Extra(extra) => {
                    play.return_extra(extra);
                    tr!("bench-returned")
                }
                _ => tr!("bench-gone"),
            };
            bench.held = Held::Nothing;
            fx.sounds.play("sink");
            remarks.say(gone);
        }
        _ => deny(&mut fx, tr!("bench-misfit")),
    }
}

fn sound_of(extra: Extra) -> &'static str {
    match extra {
        Extra::Sugar => "sugar",
        Extra::Ice => "ice",
        Extra::SweetMilk => "squirt",
        Extra::Water => "pour_out",
        Extra::Berry => "pop",
        _ => "spice",
    }
}

/// Words for what lies in a cup or pot.
fn extras_words(extras: Extras) -> Vec<String> {
    let some = Extra::ALL.into_iter().filter(|&e| extras[e as usize] > 0);
    some.map(|e| if extras[e as usize] > 1 { format!("{} x{}", text::inside(e.name()), extras[e as usize]) } else { text::inside(e.name()) }).collect()
}

fn grounds_words(charge: &Charge) -> String {
    let variety = charge.variety.name();
    if charge.is_fruit() {
        return if charge.form == Form::Unripe { tr!("handful-green", variety = variety) } else { tr!("handful-red", variety = variety) };
    }
    let roast = charge.roast().name();
    match charge.size {
        s if s < 0.25 => tr!("grounds-dust", variety = variety, roast = roast),
        s if s < 0.5 => tr!("grounds-fine", variety = variety, roast = roast),
        s if s < 0.75 => tr!("grounds-medium", variety = variety, roast = roast),
        _ => tr!("grounds-coarse", variety = variety, roast = roast),
    }
}

fn contents(bench: &Bench, tool: Tool, play: &Play) -> String {
    let mut parts = Vec::new();
    match tool {
        Tool::Grinder => parts.extend(bench.jar.map(|c| grounds_words(&c))),
        Tool::Machine => parts.extend(bench.lever.as_ref().map(|l| grounds_words(&l.charge))),
        Tool::Filter => parts.extend(bench.filter.as_ref().map(|f| grounds_words(&f.charge))),
        Tool::Jug => parts.push(if bench.milk.is_some() { tr!("jug-with-milk").into() } else { tr!("jug-portions", count = play.milk) }),
        Tool::Pot => {
            parts.extend(bench.pot.charge.map(|c| grounds_words(&c)));
            parts.extend(extras_words(bench.pot.extras));
            if bench.pot.water > 0.0 {
                parts.push(if bench.pot.heat > 60.0 { tr!("hot-water") } else { tr!("water") }.into());
            }
        }
        Tool::Cup => {
            parts.extend(extras_words(bench.cup.first));
            parts.extend(bench.cup.coffee.map(|_| tr!("coffee").into()));
            if bench.cup.milk > 0.0 {
                parts.push(tr!("milk").into());
            }
            parts.extend(extras_words(bench.cup.extras));
            if bench.cup.froth > 0.3 {
                parts.push(tr!("froth").into());
            }
        }
        Tool::Board => return tr!("board-pages", count = known(play).len()),
        Tool::Jar(extra) if !play.has_extra(extra) => return tr!("none-left").into(),
        Tool::Tins | Tool::Sink | Tool::Jar(_) => return String::new(),
    }
    if parts.is_empty() { tr!("empty").into() } else { parts.join(", ") }
}

fn name(tool: Tool) -> &'static str {
    match tool {
        Tool::Board => tr!("tool-board"),
        Tool::Grinder => tr!("tool-grinder"),
        Tool::Machine => tr!("tool-machine"),
        Tool::Jug => tr!("tool-jug"),
        Tool::Pot => tr!("tool-pot"),
        Tool::Filter => tr!("tool-filter"),
        Tool::Tins => tr!("tool-tins"),
        Tool::Cup => tr!("tool-cup"),
        Tool::Sink => tr!("tool-sink"),
        Tool::Jar(extra) => extra.name(),
    }
}

fn held_words(held: &Held) -> Option<String> {
    Some(match held {
        Held::Nothing => return None,
        Held::Grounds(charge) => grounds_words(charge),
        Held::Extra(extra) => text::inside(extra.name()),
        Held::Coffee(_) => tr!("hot-coffee").into(),
        Held::Milk(_) => tr!("warm-milk").into(),
    })
}

fn show(
    time: Res<Time>,
    bench: Res<Bench>,
    play: Res<Play>,
    sheets: Res<Sheets>,
    hands: Hands,
    mut tools: Query<(&Shown, &mut Sprite, Option<&mut Animation>), Without<Carried>>,
    mut carried: Single<(&mut Transform, &mut Sprite, &mut Visibility), With<Carried>>,
    mut label: Single<&mut Text, (With<Label>, Without<Contents>)>,
    mut inside: Single<&mut Text, (With<Contents>, Without<Label>)>,
    mut steam: Local<f32>,
    mut fx: Fx,
) {
    for (Shown(tool), mut sprite, animation) in &mut tools {
        let lit = *tool == bench.on;
        if let Some(mut animation) = animation {
            animation.play(if lit { "lit" } else { "idle" });
        } else if let Tool::Jar(extra) = tool {
            let frame = 2 * *extra as usize + lit as usize;
            if let Some(atlas) = &mut sprite.texture_atlas {
                atlas.index = frame;
            }
        }
    }
    let (x, top) = match bench.on {
        Tool::Jar(extra) => (jar_x(extra), SHELF - 32.0),
        Tool::Board => (62.0, 126.0),
        tool => ROW.iter().find(|(t, ..)| *t == tool).map_or((0.0, 0.0), |(_, sheet, x)| (*x, FEET - sheets.size(sheet).y + if tool == Tool::Machine { 26.0 } else { 0.0 })),
    };
    let picture = match bench.held {
        Held::Nothing => None,
        Held::Extra(extra) => Some(("jars", extra.id().to_string())),
        Held::Coffee(_) => Some(("icons", "espresso".into())),
        Held::Milk(_) => Some(("icons", "do_milk".into())),
        Held::Grounds(c) if c.is_fruit() => Some(("icons", format!("{}_{}", if c.form == Form::Unripe { "unripe" } else { "cherry" }, variety_tag(c.variety)))),
        Held::Grounds(c) => Some(("icons", ["do_grind_powder", "do_grind_fine", "do_grind_medium", "do_grind_coarse"][((c.size * 4.0) as usize).min(3)].into())),
    };
    carried.2.set_if_neq(if picture.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    if let Some((sheet, tag)) = picture {
        *carried.1 = sheets.tagged(sheet, &tag);
        let bob = (time.elapsed_secs() * 4.0).sin() * 1.5;
        let goal = at(x + 12.0, top - 6.0 + bob, 6.0).translation;
        carried.0.translation = carried.0.translation.lerp(goal, (time.delta_secs() * 14.0).min(1.0));
    }
    set_text(&mut label, match held_words(&bench.held) {
        Some(words) => tr!("in-your-hand", tool = name(bench.on), words = words),
        None => name(bench.on).into(),
    });
    set_text(&mut inside, contents(&bench, bench.on, &play));
    *steam += time.delta_secs() * 3.0;
    if *steam > 1.0 {
        *steam = 0.0;
        if bench.cup.coffee.is_some() {
            fx.puff(Puff::Steam, hands.over(402.0, FEET - 26.0), 0.0, 1);
        }
    }
}

/// Pins a page to the board. Looking at the board brings it close.
fn pin(mut commands: Commands, ui: Ui, play: Res<Play>, bench: Res<Bench>, pinned: Single<Entity, With<Pinned>>, mut last: Local<Option<(usize, bool)>>, fresh: Query<(), Added<Pinned>>) {
    let known = known(&play);
    let close = bench.on == Tool::Board;
    let wanted = (bench.pinned % known.len().max(1), close);
    if *last == Some(wanted) && fresh.is_empty() {
        return;
    }
    *last = Some(wanted);
    commands.entity(*pinned).despawn_children().with_children(|whole| {
        let Some(recipe) = known.get(wanted.0).and_then(|d| d.recipe()) else { return };
        let (x, y, scale) = if close { (150.0, 14.0, 4.6) } else { (22.0, 14.0, 2.4) };
        whole.spawn(node(x, y, 0.0, 0.0)).with_children(|spot| card(spot, &ui, recipe, play.pieces(recipe.drink), scale));
    });
}

fn ground_color(charge: &Charge) -> [u8; 3] {
    if charge.is_fruit() {
        return [0xb5, 0x4a, 0x3a];
    }
    match charge.roast() {
        RoastLevel::Light => [0x9a, 0x5f, 0x30],
        RoastLevel::Medium => [0x74, 0x40, 0x22],
        RoastLevel::Dark => [0x46, 0x24, 0x18],
    }
}

fn color(rgb: [u8; 3]) -> Color {
    Color::srgb_u8(rgb[0], rgb[1], rgb[2])
}
