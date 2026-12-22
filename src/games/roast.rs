use bevy::prelude::*;
use coffee_sim::{
    beans::{Form, RoastLevel, Variety},
    game::BATCH,
    roast::{Roast, SCORCH_TEMP, target},
};

use super::{Button, outcome};
use crate::{
    Mode, Play,
    anim::Animation,
    fx::{Fx, Puff},
    controls::{Control, Controls},
    player::Focus,
    sound::Loops,
    ui::{CREAM, Caption, GOLD, GaugeFill, GaugeMarker, LiveStars, Ui, Zone, gauge, live_stars, lower_panel, set_text},
    world::{Map, SpotKind, Station},
};

const FULL: f32 = 1.05;
const HEAT: (f32, f32) = (90.0, 260.0);

#[derive(Resource)]
struct Roasting {
    roast: Roast,
    variety: Variety,
    spark: f32,
    pop: f32,
    done: bool,
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Roast), enter)
        .add_systems(Update, roast.run_if(in_state(Mode::Roast)))
        .add_systems(OnExit(Mode::Roast), |mut stations: Query<(&Station, &mut Animation)>| set_speed(&mut stations, 1.0));
}

fn set_speed(stations: &mut Query<(&Station, &mut Animation)>, speed: f32) {
    stations.iter_mut().filter(|(s, _)| **s == Station::Roaster).for_each(|(_, mut a)| a.speed = speed);
}

fn enter(mut commands: Commands, ui: Ui, play: Res<Play>, map: Res<Map>, mut focus: ResMut<Focus>, mut next: ResMut<NextState<Mode>>) {
    let Some(stack) = play.pantry.stacks(|f| f == Form::Green).first().copied() else {
        next.set(Mode::World);
        return;
    };
    focus.close_up(map.spot(SpotKind::Roast, 0).at() + Vec2::new(4.0, -18.0));
    commands.insert_resource(Roasting { roast: Roast::default(), variety: stack.variety, spark: 0.0, pop: 0.0, done: false });
    let zone = |level: RoastLevel, color, label| Zone { from: (target(level) - 0.055) / FULL, to: (target(level) + 0.055) / FULL, color, label };
    commands.spawn((DespawnOnExit(Mode::Roast), lower_panel(&ui))).with_children(|panel| {
        panel.spawn((Caption, ui.text("", 32.0, CREAM)));
        live_stars(panel, &ui);
        gauge(
            panel,
            &ui,
            0,
            &format!("{}. Best as a {} roast.", stack.name(), stack.variety.best_roast().name()),
            &[
                zone(RoastLevel::Light, Color::srgb_u8(0xdc, 0xa0, 0x66), "light"),
                zone(RoastLevel::Medium, Color::srgb_u8(0xb9, 0x76, 0x3d), "medium"),
                zone(RoastLevel::Dark, Color::srgb_u8(0x8a, 0x52, 0x28), "dark"),
            ],
        );
        let scorch = (SCORCH_TEMP - HEAT.0) / (HEAT.1 - HEAT.0);
        gauge(panel, &ui, 1, "Heat. Hold the mouse or Space for more flame. E: stop. The stars show what you would get now.", &[Zone { from: scorch, to: 1.0, color: Color::srgb_u8(0xd9, 0x43, 0x1f), label: "scorching" }]);
    });
}

fn roast(
    time: Res<Time>,
    button: Button,
    controls: Res<Controls>,
    ui: Ui,
    map: Res<Map>,
    mut game: ResMut<Roasting>,
    mut play: ResMut<Play>,
    mut stations: Query<(&Station, &mut Animation)>,
    mut caption: Single<&mut Text, With<Caption>>,
    mut parts: Query<(&mut Node, Option<&GaugeMarker>, Option<&GaugeFill>)>,
    mut stars: LiveStars,
    mut loops: ResMut<Loops>,
    mut fx: Fx,
) {
    if game.done {
        return;
    }
    let dt = time.delta_secs();
    game.roast.step(dt, button.held());
    let (temp, development, flame, cracking) = (game.roast.temp, game.roast.development, game.roast.flame, game.roast.is_cracking());
    let done = (development / FULL).min(1.0) * 100.0;
    let heat = ((temp - HEAT.0) / (HEAT.1 - HEAT.0)).clamp(0.0, 1.0) * 100.0;
    for (mut node, marker, fill) in &mut parts {
        match (marker, fill) {
            (Some(GaugeMarker(0)), _) => node.left = percent(done - 0.6),
            (Some(GaugeMarker(_)), _) => node.left = percent(heat - 0.6),
            (_, Some(GaugeFill(0))) => node.width = percent(done),
            (_, Some(GaugeFill(_))) => node.width = percent(heat),
            _ => {}
        }
    }
    let scorching = temp > SCORCH_TEMP;
    stars.show(game.roast.score());
    loops.want("roast_fire", 0.3 + 0.7 * flame);
    set_text(
        &mut caption,
        match development {
            _ if scorching => "Too hot! Let the flame drop",
            d if d < 0.05 => "Warm up the drum",
            d if d < 0.34 => "The beans turn yellow. It smells like toast",
            d if d < 0.46 => "First crack! Pop, pop",
            d if d < 0.8 => "Getting darker. Stop whenever you like",
            d if d < 1.0 => "Second crack! Smoky and dark",
            _ => "That's charcoal. Quick, get them out!",
        },
    );
    set_speed(&mut stations, 0.6 + flame * 1.4);

    let drum = map.spot(SpotKind::Roast, 0).at() + Vec2::Y;
    game.spark += dt * (2.0 + 22.0 * flame);
    while game.spark > 1.0 {
        game.spark -= 1.0;
        let side = fx.dice.0.range(-12.0, 12.0);
        fx.puff(Puff::Ember, drum + Vec2::X * side, 5.0, 1);
        if fx.dice.0.unit() < if scorching { 0.8 } else { 0.12 } {
            fx.puff(Puff::Smoke, drum + Vec2::X * 20.0, 66.0, 1);
        }
    }
    game.pop -= dt;
    if cracking && game.pop <= 0.0 {
        game.pop = fx.dice.0.range(0.1, 0.4);
        fx.puff(Puff::Bean, drum, 34.0, 3);
        fx.sounds.play("crack");
        fx.shake.0 = fx.shake.0.max(0.28);
        if fx.dice.0.unit() < 0.4 {
            let side = fx.dice.0.range(-14.0, 14.0);
            fx.text(drum + Vec2::X * side, "pop", GOLD);
        }
    }
    if game.roast.can_stop() && controls.any_just_pressed([Control::Use, Control::Enter]) || game.roast.development >= 1.25 {
        game.done = true;
        let (level, score) = (game.roast.level(), game.roast.score());
        play.roast(game.variety, BATCH, level, score);
        fx.puff(Puff::Bean, drum, 30.0, 30);
        fx.puff(Puff::Smoke, drum, 30.0, 8);
        let title = format!("{} {} roast", game.variety.name(), level.name());
        let off = game.roast.development - target(level);
        let why = match () {
            _ if game.roast.scorch > 0.05 => "Some beans scorched, the drum was too hot.",
            _ if game.roast.development > 1.1 => "Rather black. A moment earlier next time.",
            _ if off.abs() < 0.055 => "Stopped at just the right moment.",
            _ if off < 0.0 => "A little early, the marker had not reached the coloured zone.",
            _ => "A little late, the marker had left the coloured zone.",
        };
        let fits = if level == game.variety.best_roast() { "" } else { " This coffee would like another roast better, but some guests ask for it." };
        outcome(&mut fx.commands, &ui, Mode::Roast, &title, score, &format!("{why}{fits} Ready for the grinder at the cafe."));
    }
}
