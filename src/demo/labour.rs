//! Axe and pickaxe from every side, and everything that is good for something once a day.

use super::*;
use coffee_sim::skills::Skill;

type Names = [&'static str; 6];

/// One long swing, looked at step by step, and the next one.
fn study(job: Job, side: Side, names: Names) -> Vec<Step> {
    use Control::*;
    let [ready, raise, glint, strain, strike, hit] = names;
    vec![
        beside(job, side), wait(0.9), shot(ready), act(|w| key(w, Use, true)), wait(0.3), shot(raise), Box::new(|w, _| w.resource::<Tools>().glints()), wait(0.04), shot(glint), wait(0.6), shot(strain),
        act(|w| key(w, Use, false)), wait(0.045), shot(strike), wait(0.07), shot(hit), wait(0.7),
    ]
}

pub fn labour() -> Vec<Step> {
    let falls = || Box::new(|w: &mut World, _: f32| !w.resource::<Tools>().is_busy()) as Step;
    let (tree, rock) = (Job::Tree(2), Job::Rock(1));
    let mut steps = vec![hour(10.0)];
    steps.extend(study(tree, Side::Left, ["axe_right_1", "axe_right_2", "axe_right_3", "axe_right_4", "axe_right_5", "axe_right_6"]));
    steps.extend(study(tree, Side::Front, ["axe_up_1", "axe_up_2", "axe_up_3", "axe_up_4", "axe_up_5", "axe_up_6"]));
    steps.extend(study(tree, Side::Right, ["axe_left_1", "axe_left_2", "axe_left_3", "axe_left_4", "axe_left_5", "axe_left_6"]));
    steps.extend([swing(tree, None, 12), falls(), wait(0.2), shot("axe_wipe")]);
    steps.extend(study(rock, Side::Left, ["pick_right_1", "pick_right_2", "pick_right_3", "pick_right_4", "pick_right_5", "pick_right_6"]));
    steps.extend(study(rock, Side::Front, ["pick_up_1", "pick_up_2", "pick_up_3", "pick_up_4", "pick_up_5", "pick_up_6"]));
    steps.extend(study(rock, Side::Behind, ["pick_down_1", "pick_down_2", "pick_down_3", "pick_down_4", "pick_down_5", "pick_down_6"]));
    steps.extend([swing(rock, None, 12), wait(1.3), shot("pick_wipe")]);
    after_start(steps)
}

/// Hammers on E and looks at what is said.
fn mash(name: &'static str) -> Vec<Step> {
    let mut steps: Vec<Step> = (0..14).flat_map(|_| [tap(Control::Use), wait(0.09)]).collect();
    steps.push(shot(name));
    steps
}

pub fn useful() -> Vec<Step> {
    let falls = || Box::new(|w: &mut World, _: f32| !w.resource::<Tools>().is_busy()) as Step;
    let giant = Job::Rock(20);
    let mut steps = vec![hour(10.0), act(|w| w.resource_mut::<Play>().coins = 20)];
    for (thing, name) in [
        (Thing::FruitTree, "use_apple"), (Thing::Well, "use_well"), (Thing::Beehives, "use_honey"), (Thing::Shrine, "use_shrine"), (Thing::Fountain, "use_wish"), (Thing::FairyRing, "use_dance"), (Thing::Easel, "use_easel"),
        (Thing::Scarecrow, "use_scarecrow"), (Thing::Mailbox, "use_mail"), (Thing::Birdhouse, "use_birdhouse"), (Thing::Cairn, "use_cairn"), (Thing::Coop, "use_coop"), (Thing::Mushrooms, "use_mushroom"), (Thing::Woodpile, "use_woodpile"),
        (Thing::HollowOak, "use_oak"),
    ] {
        steps.extend([face(thing, 0, 0.0), wait(0.5), tap(Control::Use), wait(0.5), shot(name), act(move |w| {
            let map = w.resource::<Valley>();
            let i = map.things.iter().position(|t| t.thing == thing).expect("the map has this thing");
            let used = !w.resource::<Play>().is_good_for_something(i, thing);
            if used { info!("demo check passed: {thing:?} gave something") } else { error!("demo check FAILED: {thing:?} gave something") }
        })]);
    }
    steps.extend([check("seven boons at once", |p| p.boons().len() == 7), face(Thing::Sign, 2, 0.0), wait(0.6)]);
    steps.extend(mash("mash_sign"));
    steps.extend([face(Thing::AxeStump, 1, 0.0), wait(0.6), shot("axe_stump")]);
    steps.extend(mash("mash_axe"));
    steps.extend([
        wait(0.8), act(|w| (0..60).for_each(|_| _ = w.resource_mut::<Play>().practise(Skill::Woodcutting, 30.0, 30.0, 1.0))), tap(Control::Use), wait(1.0), shot("axe_out"), check("the axe came out", |p| lies(p, Material::Iron) == 3),
        beside(giant, Side::Left), wait(1.6), shot("crystal"), swing(giant, None, 3), wait(0.1), shot("crystal_rings"), check("the old pickaxe leaves no mark", |p| p.can_open(20)),
        fit(Part::Pick, Metal::Copper), swing(giant, None, 3), shot("crystal_cracks"), swing(giant, None, 20), wait(0.4), shot("crystal_down"), falls(), check("crystals lie around", |p| lies(p, Material::Crystal) + p.carried(Material::Crystal) as usize >= 1),
    ]);
    after_start(steps)
}
