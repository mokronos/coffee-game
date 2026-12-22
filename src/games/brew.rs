use bevy::prelude::*;
use coffee_sim::{
    beans::{Beans, Form},
    brew::{DOSE, MAX_DOSE, SHOT_IDEAL, SHOT_MAX, Shot, Step},
    game::Upgrade,
    guests::Drink,
    latte::Star,
};

use super::{Button, Making, outcome};
use crate::{
    Mode, Play,
    anim::Animation,
    controls::{Control, Controls},
    fx::{Fx, Puff},
    guests::Guest,
    list::List,
    player::Focus,
    sound::{Loops, Sounds},
    ui::{CREAM, Caption, GOLD, GaugeFill, GaugeMarker, SOFT, Ui, Zone, bean_icon, gauge, lower_panel, set_text},
    world::{Map, SpotKind, Station},
};

#[derive(Clone)]
struct Recipe {
    beans: Beans,
    drink: Drink,
    /// Who is waiting for exactly this.
    wanted: Option<&'static str>,
}

#[derive(Resource)]
struct Brewing {
    recipes: Vec<Recipe>,
    shot: Option<Shot>,
    drawn: Option<Step>,
    puff: f32,
    done: bool,
}

#[derive(Component)]
struct Bench;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Brew), enter)
        .add_systems(Update, (choose, draw, brew).chain().run_if(in_state(Mode::Brew)))
        .add_systems(OnExit(Mode::Brew), |mut stations: Query<(&Station, &mut Animation)>| animate(&mut stations, false, 1.0));
}

fn animate(stations: &mut Query<(&Station, &mut Animation)>, grinding: bool, machine: f32) {
    for (station, mut animation) in stations {
        match station {
            Station::Grinder => animation.play(if grinding { "grind" } else { "idle" }),
            Station::Espresso => animation.speed = machine,
            _ => {}
        }
    }
}

fn enter(mut commands: Commands, play: Res<Play>, map: Res<Map>, guests: Query<&Guest>, mut focus: ResMut<Focus>, mut list: ResMut<List>, ui: Ui) {
    focus.close_up(map.spot(SpotKind::Brew, 0).at() + Vec2::new(-6.0, -32.0));
    let mut recipes = Vec::new();
    for beans in play.pantry.stacks(|f| matches!(f, Form::Roasted(_))) {
        let Form::Roasted(level) = beans.form else { continue };
        for drink in [Drink::Espresso, Drink::Latte] {
            let fits = |g: &&Guest| g.has_ordered() && g.taste().drink == drink && g.taste().roast == level;
            recipes.push(Recipe { beans, drink, wanted: guests.iter().find(fits).map(Guest::name) });
        }
    }
    recipes.sort_by_key(|r| r.wanted.is_none());
    *list = List::new(recipes.len());
    commands.insert_resource(Brewing { recipes, shot: None, drawn: None, puff: 0.0, done: false });
    commands.spawn((DespawnOnExit(Mode::Brew), Bench, lower_panel(&ui)));
}

fn choose(
    controls: Res<Controls>,
    list: Res<List>,
    mut game: ResMut<Brewing>,
    mut play: ResMut<Play>,
    mut commands: Commands,
    mut next: ResMut<NextState<Mode>>,
    mut sounds: Sounds,
) {
    if game.shot.is_some() {
        return;
    }
    if controls.just_pressed(Control::Back) || game.recipes.is_empty() {
        next.set(Mode::World);
        return;
    }
    if list.is_changed() {
        game.drawn = None;
    }
    let Some(row) = list.chosen() else { return };
    let Recipe { beans, drink, .. } = game.recipes[row].clone();
    let Form::Roasted(roast) = beans.form else { return };
    let quality = play.use_ingredients(beans.variety, roast, drink);
    sounds.play(if quality.is_some() { "ui_yes" } else { "ui_no" });
    if let Some(quality) = quality {
        commands.insert_resource(Making { drink, variety: beans.variety, roast, beans: quality, shot: 0.0 });
        game.shot = Some(Shot::new(play.has(Upgrade::PreciseGrinder)));
        game.drawn = None;
    }
}

/// Rebuilds the panel whenever the next step begins.
fn draw(mut commands: Commands, ui: Ui, play: Res<Play>, list: Res<List>, mut game: ResMut<Brewing>, bench: Single<Entity, With<Bench>>) {
    // `Done` stands for the recipe list here, because the shot has no step of its own for it.
    let step = game.shot.as_ref().map_or(Step::Done, |s| s.step);
    if game.drawn == Some(step) || game.done {
        return;
    }
    game.drawn = Some(step);
    commands.entity(*bench).despawn_children().with_children(|panel| {
        let green = Color::srgb_u8(0x9c, 0xc5, 0x52);
        match step {
            Step::Grind => {
                panel.spawn((Caption, ui.text("Grind the beans", 32.0, CREAM)));
                let zone = Zone { from: (DOSE - 0.9) / MAX_DOSE, to: (DOSE + 0.9) / MAX_DOSE, color: green, label: "18 g" };
                gauge(panel, &ui, 0, "Hold the mouse or Space, let go at 18 grams.", &[zone]);
            }
            Step::Tamp => {
                panel.spawn((Caption, ui.text("Tamp it level", 32.0, CREAM)));
                gauge(panel, &ui, 0, "Press when the tamper is straight.", &[Zone { from: 0.42, to: 0.58, color: green, label: "level" }]);
            }
            Step::Pull => {
                panel.spawn((Caption, ui.text("Pull the shot", 32.0, CREAM)));
                let zone = |from: f32, to: f32, color, label| Zone { from: from / SHOT_MAX, to: to / SHOT_MAX, color, label };
                let dark = Color::srgb_u8(0x74, 0x39, 0x1d);
                gauge(
                    panel,
                    &ui,
                    0,
                    "Press to stop while the stream is golden.",
                    &[zone(1.2, SHOT_IDEAL - 0.5, dark, "dark"), zone(SHOT_IDEAL - 0.5, SHOT_IDEAL + 0.5, GOLD, "golden"), zone(SHOT_IDEAL + 0.5, SHOT_MAX, SOFT, "pale")],
                );
            }
            Step::Done => {
                panel.spawn(ui.text("What are you making?", 32.0, CREAM));
                for i in list.window(5) {
                    let recipe = &game.recipes[i];
                    let possible = play.can_brew(recipe.drink);
                    ui.row(panel, i).insert(Node { width: px(610), align_items: AlignItems::Center, column_gap: px(12), padding: UiRect::axes(px(10), px(3)), ..default() }).with_children(|row| {
                        row.spawn(ui.icon(if recipe.drink == Drink::Latte { "latte" } else { "espresso" }, 2.0));
                        row.spawn(ui.icon(&bean_icon(&recipe.beans), 2.0));
                        let title = match recipe.drink {
                            Drink::Latte => format!("Latte, {}", recipe.beans.name()),
                            Drink::Espresso => format!("Espresso, {}", recipe.beans.name()),
                        };
                        row.spawn(ui.text(title, 26.0, if possible { CREAM } else { SOFT }));
                        row.spawn(Node { flex_grow: 1.0, ..default() });
                        let note = if possible { recipe.wanted.map(|name| format!("for {name}")) } else { Some("no milk left".into()) };
                        row.spawn(ui.text(note.unwrap_or_default(), 24.0, GOLD));
                    });
                }
                panel.spawn(ui.text("W/S: choose    E: start    Esc: back", 22.0, SOFT));
            }
        }
    });
}

fn brew(
    time: Res<Time>,
    button: Button,
    ui: Ui,
    map: Res<Map>,
    mut game: ResMut<Brewing>,
    mut making: Option<ResMut<Making>>,
    mut play: ResMut<Play>,
    mut next: ResMut<NextState<Mode>>,
    mut stations: Query<(&Station, &mut Animation)>,
    mut caption: Query<&mut Text, With<Caption>>,
    mut parts: Query<(&mut Node, Option<&GaugeMarker>, Option<&GaugeFill>)>,
    mut loops: ResMut<Loops>,
    mut fx: Fx,
) {
    let game = &mut *game;
    let (Some(shot), Some(making)) = (&mut game.shot, &mut making) else { return };
    if game.done {
        return;
    }
    let dt = time.delta_secs();
    let before = shot.step;
    shot.advance(dt, button.held(), button.pressed(), button.released());
    let brew = map.spot(SpotKind::Brew, 0).at();
    let (grinder, machine) = (brew + Vec2::new(-34.0, 2.0), brew + Vec2::new(18.0, 2.0));
    let grinding = shot.step == Step::Grind && button.held() && shot.dose < MAX_DOSE;
    if grinding {
        loops.want("grind", 0.9);
    }
    if shot.step == Step::Pull {
        loops.want("brew", 0.9);
    }
    animate(&mut stations, grinding, if shot.step == Step::Pull { 1.8 } else { 0.5 });

    let value = match shot.step {
        Step::Grind => shot.dose / MAX_DOSE,
        Step::Tamp => (shot.tilt + 1.0) / 2.0,
        Step::Pull | Step::Done => shot.pulled / SHOT_MAX,
    };
    for (mut node, marker, fill) in &mut parts {
        if marker.is_some() {
            node.left = percent(value * 100.0 - 0.6);
        } else if fill.is_some() && shot.step != Step::Tamp {
            node.width = percent(value * 100.0);
        }
    }
    game.puff += dt * 14.0;
    while game.puff > 1.0 {
        game.puff -= 1.0;
        if grinding {
            fx.puff(Puff::Bean, grinder, 30.0, 1);
            fx.shake.0 = fx.shake.0.max(0.18);
        } else if shot.step == Step::Pull && fx.dice.0.unit() < 0.5 {
            fx.puff(Puff::Steam, machine, 36.0, 1);
        }
    }
    if shot.step == Step::Pull
        && let Ok(mut caption) = caption.single_mut()
    {
        set_text(
            &mut caption,
            match shot.pulled {
                p if p < 1.2 => "Pressure is building",
                p if p < SHOT_IDEAL - 0.5 => "Dark and thick",
                p if p < SHOT_IDEAL + 0.5 => "Golden! Now!",
                _ => "It runs pale and thin",
            },
        );
    }
    if before == shot.step {
        return;
    }
    let (score, at) = match before {
        Step::Grind => (shot.dose_score(), grinder),
        Step::Tamp => (shot.tamp_score(), machine),
        _ => (shot.pull_score(), machine),
    };
    let word = match score {
        s if s > 0.9 => "Perfect!",
        s if s > 0.6 => "Good",
        s if s > 0.3 => "Okay",
        _ => "Hm...",
    };
    fx.text(at, word, if score > 0.6 { GOLD } else { SOFT });
    if score > 0.9 {
        fx.puff(Puff::Spark, at, 34.0, 18);
    }
    fx.sounds.play(if score > 0.6 { "success" } else { "dull" });
    if before == Step::Tamp {
        fx.sounds.play("tamp");
        fx.sounds.play("machine");
        fx.shake.0 = 0.45;
    }
    if shot.step != Step::Done {
        return;
    }
    making.shot = shot.score();
    game.done = true;
    if making.drink == Drink::Latte {
        next.set(Mode::Pour);
    } else {
        play.cup = Some(making.coffee(Star::None));
        outcome(&mut fx.commands, &ui, Mode::Brew, &making.coffee(Star::None).name(), making.quality(Star::None), &report(shot, making.beans));
    }
}

/// How each part of an espresso went.
fn report(shot: &Shot, beans: f32) -> String {
    let word = |score: f32| match score {
        s if s > 0.9 => "perfect",
        s if s > 0.6 => "good",
        s if s > 0.3 => "okay",
        _ => "off",
    };
    format!("Beans {}, grind {}, tamping {}, shot {}. Careful, it's hot. Bring it to your guest.", word(beans), word(shot.dose_score()), word(shot.tamp_score()), word(shot.pull_score()))
}
