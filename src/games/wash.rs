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
    sound::Loops,
    ui::{CREAM, Caption, GaugeFill, GaugeMarker, GaugeZone, LiveStars, Ui, Zone, gauge, live_stars, lower_panel, set_text},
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
    focus.close_up(map.spot(SpotKind::Wash, 0).at() + Vec2::new(26.0, -26.0));
    commands.insert_resource(Washing { mill: Mill::default(), variety: stack.variety, splash: 0.0, done: false });
    commands.spawn((DespawnOnExit(Mode::Wash), lower_panel(&ui))).with_children(|panel| {
        panel.spawn((Caption, ui.text("", 32.0, CREAM)));
        live_stars(panel, &ui);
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
    mut stars: LiveStars,
    mut loops: ResMut<Loops>,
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
            (Some(GaugeMarker(_)), ..) => node.left = percent(mill.washed * 100.0 - 0.6),
            (_, Some(_), _) => (node.left, node.width) = (percent((target - BAND / TOP_SPEED) * 100.0), percent(2.0 * BAND / TOP_SPEED * 100.0)),
            (.., Some(GaugeFill(1))) => node.width = percent(mill.washed * 100.0),
            _ => {}
        }
    }
    let happy = mill.is_happy();
    let fast = !happy && mill.speed > mill.target();
    stars.show(mill.care());
    let words = match () {
        _ if !mill.is_running() => "The wheel gets going",
        _ if happy => "Just right, keep it there",
        _ if fast => "Too fast, beans are breaking!",
        _ => "Too slow, the fruit sticks to the beans",
    };
    set_text(&mut caption, words);
    loops.want("mill_wheel", (0.35 + mill.speed * 0.6).min(1.0));
    set_speed(&mut stations, 0.1 + mill.speed * 2.6);

    let wheel = map.spot(SpotKind::Wash, 0).at() + Vec2::new(54.0, -6.0);
    let speed = mill.speed;
    game.splash += speed * dt * 26.0;
    while game.splash > 1.0 {
        game.splash -= 1.0;
        let side = fx.dice.0.range(-22.0, 22.0);
        fx.puff(Puff::Water, wheel + Vec2::X * side, 4.0, 1);
        if game.mill.is_running() && fx.dice.0.unit() < 0.25 {
            fx.sounds.play("wash_bean");
        }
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
        let share = |v: f32| (v * 100.0).round() as u32;
        let lost = match (share(game.mill.sticky), share(game.mill.broken)) {
            (0..=1, 0..=1) => "Not a bean lost.".to_string(),
            (sticky, 0..=1) => format!("{sticky}% stayed sticky, the wheel was too slow."),
            (0..=1, broken) => format!("{broken}% broke, the wheel was too fast."),
            (sticky, broken) => format!("{sticky}% stayed sticky (too slow), {broken}% broke (too fast)."),
        };
        let title = if care > 0.9 { "Clean beans" } else if care > 0.5 { "Mostly clean beans" } else { "Well, they are wet" };
        outcome(&mut fx.commands, &ui, Mode::Wash, None, title, care, &format!("{lost} Now spread them on a drying bed at the sun patio."));
    }
}
