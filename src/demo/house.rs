//! The house with its water bed, and what the player can look like.

use coffee_sim::{game::Upgrade, look::Part};

use super::*;

/// Through the door by walking alone, a bounce by day, a whole night, and out again.
pub fn house() -> Vec<Step> {
    use Control::*;
    let inside = |what, expected: bool| act(move |w| {
        let at = w.query::<&Player>().single(w).expect("there is a player").at;
        if w.resource::<Valley>().is_inside(at) == expected { info!("demo check passed: {what}") } else { error!("demo check FAILED: {what}, at {at}") }
    });
    after_start(vec![
        hour(10.0), jump(SpotKind::Home, 0), act(|w| {
            let at = w.query::<&Player>().single(w).expect("there is a player").at;
            put(w, at + Vec2::Y * 46.0);
        }),
        wait(0.6), shot("house_door_shut"), walk(SpotKind::Home, 0), wait(0.3), shot("house_door_open"), hold(Up, 0.6), wait(0.6), inside("the door leads inside", true), shot("house_inside"),
        walk(SpotKind::WaterBed, 0), wait(0.3), shot("house_bed"), tap(Use), wait(0.2), shot("house_jump_1"), wait(0.2), shot("house_jump_2"), wait(0.2), shot("house_jump_3"), wait(1.6), shot("house_sit"),
        check("a bounce is no sleep", |p| p.day == 1), hold(Down, 0.4), wait(0.4),
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            (play.today.cups, play.today.earned, play.today.tips) = (6, 48, 9);
        }),
        hour(20.6), jump(SpotKind::WaterBed, 0), wait(0.5), shot("house_evening"), tap(Use), until(Mode::Night), wait(0.7), shot("house_night_jump"), wait(1.6), shot("house_asleep"),
        wait(1.0), shot("house_moon"), wait(0.8), shot("house_dawn"), wait(0.8), shot("house_sunrise"), wait(0.9), shot("house_summary"), check("the night is over", |p| p.day == 2),
        tap(Use), wait(0.15), shot("house_hop"), wait(0.8), shot("house_stretch"), until(Mode::World), wait(0.3), shot("house_coffee"),
        walk(SpotKind::Way, 0), hold(Down, 0.5), wait(0.8), inside("and out again", false), shot("house_out"),
    ])
}

/// The editor before a new game, the same look at work, and the mirror at home.
pub fn looks() -> Vec<Step> {
    use Control::*;
    let mut steps = vec![until(Mode::Title), wait(0.4), tap(Use), until(Mode::Mirror), wait(0.6), shot("looks_first")];
    steps.extend([tap(Right), wait(0.1), tap(Down), tap(Right), wait(0.5), shot("looks_man"), tap(Up), tap(Up), wait(0.1), tap(Up), wait(0.1)]);
    for name in ["looks_1", "looks_2", "looks_3", "looks_4"] {
        steps.extend([tap(Use), wait(1.1), shot(name)]);
    }
    steps.extend([
        check("no secrets for beginners", |p| !p.look.is_secret()), tap(Down), wait(0.05), tap(Use), until(Mode::Story), know_all(), wait(0.3), tap(Back), until(Mode::World), wait(1.2), shot("looks_world"),
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            play.upgrades.insert(Upgrade::Mirror);
            play.look.set(Part::Hair, 2);
        }),
        jump(SpotKind::Tree, 0), wait(1.0), hold(Use, 0.4), shot("looks_work"), wait(1.0), until(Mode::World), jump(SpotKind::Mirror, 0), wait(0.6), shot("looks_mirror"), tap(Use), until(Mode::Mirror), wait(0.3), tap(Down), wait(0.05),
        tap(Right), wait(0.05), tap(Right), wait(0.05), tap(Right), wait(0.5), shot("looks_secret"), check("it can be tried on", |p| p.look.is_secret()), tap(Back), until(Mode::World), check("but not kept", |p| p.look.get(Part::Hair) == 4), wait(0.5), shot("looks_home"),
    ]);
    steps
}
