use bevy::prelude::*;
use coffee_sim::{
    beans::{Form, Variety},
    game::BATCH,
    wash::{BAND, Mill},
};

use super::{Button, outcome};
use crate::{
    Mode, Play,
    anim::Animation,
    fx::{Fx, Puff},
    player::Focus,
    ui::{CREAM, Caption, GaugeFill, GaugeMarker, GaugeZone, Ui, Zone, gauge, lower_panel, set_text},
    world::{Map, SpotKind, Station},
};

const TOP_SPEED: f32 = 1.1;

#[derive(Resource)]
struct Washing {
    mill: Mill,
    variety: Variety,
    splash: f32,
    done: bool,
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Wash), enter)
        .add_systems(Update, wash.run_if(in_state(Mode::Wash)))
        .add_systems(OnExit(Mode::Wash), |mut stations: Query<(&Station, &mut Animation)>| set_speed(&mut stations, 1.0));
}

fn set_speed(stations: &mut Query<(&Station, &mut Animation)>, speed: f32) {
    stations.iter_mut().filter(|(s, _)| **s == Station::Mill).for_each(|(_, mut a)| a.speed = speed);
}

fn enter(mut commands: Commands, ui: Ui, play: Res<Play>, map: Res<Map>, mut focus: ResMut<Focus>, mut next: ResMut<NextState<Mode>>) {
    let Some(stack) = play.pantry.stacks(|f| f == Form::Cherry).first().copied() else {
        next.set(Mode::World);
        return;
    };
    focus.closeup = Some(map.spot(SpotKind::Wash, 0).at() + Vec2::new(26.0, -26.0));
    commands.insert_resource(Washing { mill: Mill::default(), variety: stack.variety, splash: 0.0, done: false });
    commands.spawn((DespawnOnExit(Mode::Wash), lower_panel(&ui))).with_children(|panel| {
        panel.spawn((Caption, ui.text("", 32.0, CREAM)));
        let good = Zone { from: 0.4, to: 0.6, color: Color::srgb_u8(0x9c, 0xc5, 0x52), label: "just right" };
        gauge(panel, &ui, 0, "Wheel speed. Hold the mouse or Space to let the river in.", &[good]);
        gauge(panel, &ui, 1, "Washed", &[]);
    });
}

fn wash(
    time: Res<Time>,
    button: Button,
    ui: Ui,
    map: Res<Map>,
    mut game: ResMut<Washing>,
    mut play: ResMut<Play>,
    mut stations: Query<(&Station, &mut Animation)>,
    mut caption: Single<&mut Text, With<Caption>>,
    mut parts: Query<(&mut Node, Option<&GaugeMarker>, Option<&GaugeZone>, Option<&GaugeFill>)>,
    mut fx: Fx,
) {
    if game.done {
        return;
    }
    let dt = time.delta_secs();
    game.mill.step(dt, button.held());
    let mill = &game.mill;
    let (speed, target) = (mill.speed / TOP_SPEED, mill.target() / TOP_SPEED);
    for (mut node, marker, zone, fill) in &mut parts {
        match (marker, zone, fill) {
            (Some(GaugeMarker(0)), ..) => node.left = percent(speed * 100.0 - 0.6),
            (Some(GaugeMarker(_)), ..) => node.left = percent(mill.progress * 100.0 - 0.6),
            (_, Some(_), _) => (node.left, node.width) = (percent((target - BAND / TOP_SPEED) * 100.0), percent(2.0 * BAND / TOP_SPEED * 100.0)),
            (.., Some(GaugeFill(1))) => node.width = percent(mill.progress * 100.0),
            _ => {}
        }
    }
    let happy = mill.is_happy();
    let fast = !happy && mill.speed > mill.target();
    set_text(&mut caption, if happy { "Lovely, keep it there" } else if fast { "Too fast, beans are breaking!" } else { "Let more water in" });
    set_speed(&mut stations, 0.1 + mill.speed * 2.6);

    let wheel = map.spot(SpotKind::Wash, 0).at() + Vec2::new(54.0, -6.0);
    let speed = mill.speed;
    game.splash += speed * dt * 26.0;
    while game.splash > 1.0 {
        game.splash -= 1.0;
        let side = fx.dice.0.range(-22.0, 22.0);
        fx.puff(Puff::Water, wheel + Vec2::X * side, 4.0, 1);
        if happy && fx.dice.0.unit() < 0.35 {
            fx.puff(Puff::Cherry, wheel - Vec2::new(53.0, 0.0), 58.0, 1);
        }
        if fast {
            fx.shake.0 = fx.shake.0.max(0.3);
        }
    }
    if game.mill.is_done() {
        game.done = true;
        let care = game.mill.care();
        play.wash(game.variety, BATCH, care);
        fx.puff(Puff::Spark, wheel - Vec2::X * 40.0, 40.0, 24);
        outcome(&mut fx.commands, &ui, Mode::Wash, "Clean beans", care, "Spread them on a drying bed at the patio.");
    }
}
