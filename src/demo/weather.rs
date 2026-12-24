//! Every kind of weather, and what is in crates, barrels and chests.

use coffee_sim::{
    stash::Barrel,
    weather::{Sky, Weather, sky},
};

use super::*;

/// The first time the sky looks most like this.
fn moment(what: impl Fn(&Sky) -> f32) -> (u32, f32) {
    let hours = (3..60).flat_map(|day| (30..115).map(move |q| (day, q as f32 / 5.0)));
    let look = |(day, hour): (u32, f32)| what(&sky(day, hour)) - 0.004 * (hour - 13.0).abs();
    hours.max_by(|a, b| look(*a).total_cmp(&look(*b)).then(b.0.cmp(&a.0))).expect("there are days")
}

fn under(what: impl Fn(&Sky) -> f32 + Send + Sync + 'static) -> Step {
    act(move |w| {
        let mut play = w.resource_mut::<Play>();
        (play.day, play.hour) = moment(&what);
    })
}

pub fn storm() -> Step {
    under(|s| s.thunder)
}

/// Knows every place, so that no banner hides the sky.
fn travelled() -> Step {
    act(|w| {
        let names: Vec<_> = w.resource::<Valley>().areas.iter().map(|a| a.name).collect();
        names.into_iter().for_each(|name| _ = w.resource_mut::<Play>().visit(name));
    })
}

/// Storm, wind, fog and grey.
pub fn rough() -> Vec<Step> {
    let mut steps = vec![travelled(), storm(), jump(SpotKind::Tree, 3), wait(2.0), shot("storm_wood")];
    steps.push(Box::new(|w, t| w.resource::<crate::weather::Air>().flash > 0.85 || t > 20.0));
    steps.extend([shot("storm_flash"), wait(0.25), shot("storm_after"), Box::new(|w, t| w.resource::<Play>().loose.iter().any(|l| l.burning || l.what == Material::Charcoal) || t > 20.0), wait(0.6), shot("storm_burns")]);
    steps.extend([check("lightning broke off a branch", |p| p.skills.knows("Struck by lightning")), jump(SpotKind::Sign, 0), wait(2.0), shot("storm_cafe")]);
    steps.extend([under(|s| s.wind - s.rain), jump(SpotKind::Wild, 0), wait(2.5), shot("wind_forest"), jump(SpotKind::Plot, 2), wait(2.0), shot("wind_field"), wait(0.8), shot("wind_field_2")]);
    steps.extend([under(|s| s.fog), jump(SpotKind::Wash, 0), wait(2.0), shot("fog_mill"), jump(SpotKind::Sign, 0), wait(2.0), shot("fog_cafe")]);
    steps.extend([under(|s| s.cloud - s.rain - s.thunder - s.wet), jump(SpotKind::Market, 0), wait(1.5), shot("grey_market")]);
    after_start(steps)
}

/// Rain, sun and rain, heat, seeds, falling stars and lights.
pub fn mild() -> Vec<Step> {
    let mut steps = vec![travelled(), under(|s| s.rain - s.thunder - s.rainbow), jump(SpotKind::Market, 0), wait(2.0), shot("rain_market"), hold(Control::Left, 1.0), shot("rain_walk")];
    steps.extend([under(|s| s.rainbow + 0.2 * s.rain), wait(0.4), act(|w| {
        let at = w.resource::<crate::weather::Air>().rainbow.expect("there is a rainbow");
        put(w, at - Vec2::new(90.0, 0.0));
    }), wait(2.0), shot("bow_near"), act(|w| {
        let at = w.resource::<crate::weather::Air>().rainbow.expect("there is a rainbow");
        put(w, at - Vec2::new(8.0, 0.0));
    }), wait(0.5), shot("bow_jar"), check("the rainbow has an end", |p| p.skills.knows("The end of the rainbow") && !p.awaits_rainbow())]);
    steps.extend([under(|s| s.heat), jump(SpotKind::Bed, 0), wait(1.5), shot("heat_patio"), under(|s| s.fluff), jump(SpotKind::Plot, 2), wait(2.0), shot("fluff_field")]);
    steps.extend([under(|s| s.meteors), jump(SpotKind::Board, 0), Box::new(|w, t| !w.resource::<Play>().awaits_meteor() || t > 20.0), shot("stars_landed"), wait(0.7), shot("stars"), wait(0.6), shot("stars_2"), wait(0.6), shot("stars_3"), check("a star came down", |p| p.loose.iter().any(|l| l.what == Material::Skystone))]);
    steps.extend([under(|s| s.lights), jump(SpotKind::Plot, 2), wait(1.5), shot("lights_field"), jump(SpotKind::Stones, 0), wait(1.5), shot("lights_stones")]);
    steps.extend([act(|w| w.resource_mut::<Play>().day = (3..40).find(|&d| Weather::on(d + 1) == Weather::Storm).expect("a storm comes")), hour(21.5), jump(SpotKind::WaterBed, 0), wait(0.5), tap(Control::Use), until(Mode::Night), wait(6.6), shot("omen"), tap(Control::Use), until(Mode::World)]);
    after_start(steps)
}

fn barrel(world: &World) -> Barrel {
    let at = world.resource::<Valley>().things.iter().filter(|t| t.thing == Thing::Barrel).nth(2).expect("there are barrels").at;
    world.resource::<Play>().barrel(at.into())
}

pub fn stash() -> Vec<Step> {
    use Control::*;
    let is = |what: &'static str, wanted: fn(Barrel) -> bool| act(move |w| if wanted(barrel(w)) { info!("demo check passed: {what}") } else { error!("demo check FAILED: {what}") });
    after_start(vec![
        face(Thing::Crate, 2, -20.0), wait(0.8), shot("crate_full"), tap(Use), until(Mode::Talk), wait(0.8), shot("crate_keepsake"), tap(Use), until(Mode::World), wait(0.4), shot("crate_empty"),
        check("a keepsake was in it", |p| p.keepsakes() == 1), wait(2.0), shot("crate_note"),
        act(|w| { let mut play = w.resource_mut::<Play>(); play.loose.clear(); play.pockets.push(Material::Berry); }), wait(1.4), shot("crate_leave"), tap(Use), wait(0.8), shot("crate_left"), check("something was left", |p| p.skills.knows("left something in a crate")),
        face(Thing::Sack, 2, 16.0), wait(0.8), shot("sack"), tap(Use), wait(0.8), shot("sack_seed"), check("seeds were in the sack", |p| p.seeds.values().sum::<u32>() > 1),
        act(|w| w.resource_mut::<Play>().pantry.add(Beans { variety: Variety::Valley, form: Form::Green, quality: 0.5, amount: 9 })),
        face(Thing::Barrel, 2, 16.0), wait(0.8), shot("barrel_fill"), tap(Use), wait(0.8), shot("barrel_filled"), is("the barrel is full", |b| b == Barrel::Resting(3)),
        act(|w| w.resource_mut::<Play>().day += 3), wait(1.2), shot("barrel_ready"), tap(Use), wait(0.8), shot("barrel_done"), is("and empty again", |b| b == Barrel::Empty),
        check("the beans got better", |p| p.pantry.iter().any(|b| b.form == Form::Green && b.quality > 0.6)),
        act(|w| { let mut play = w.resource_mut::<Play>(); play.pockets.clear(); play.pack.clear(); Material::ALL.into_iter().for_each(|m| play.add_materials(m, 3)); }),
        jump(SpotKind::Store, 0), wait(1.2), shot("chest_closed"), tap(Use), until(Mode::Chest), wait(0.4), shot("chest"), tap(Use), wait(0.2), tap(Down), tap(Use), wait(0.2), shot("chest_taken"), tap(Back), until(Mode::World), wait(0.6), shot("chest_after"),
        check("two things came along", |p| p.pockets.len() + p.pack.len() == 2),
    ])
}
