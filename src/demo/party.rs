//! Three games that play together. They tell each other through files in the folder above theirs how far they are.

use std::{fs, path::PathBuf, process::Command};

use bevy::input::{
    ButtonState,
    keyboard::{Key, KeyboardInput},
};
use coffee_sim::{boons::Boon, latte::Star};

use super::*;
use crate::{
    together::{Link, Party, lobby::Lobby},
    typing::Typing,
};

/// More than the network waits for somebody who says nothing.
const SILENCE: &str = "13";

fn file(name: &str) -> PathBuf {
    PathBuf::from(std::env::var("COFFEE_DEMO").unwrap_or_default()).join("..").join(name)
}

fn tell(what: &'static str) -> Step {
    act(move |_| fs::write(file(what), "").expect("the folder is there"))
}

fn hear(what: &'static str) -> Step {
    Box::new(move |_, _| file(what).exists())
}

fn called(name: &'static str) -> Step {
    act(move |w| w.resource_mut::<Settings>().name = Some(name.into()))
}

fn verify(what: &'static str, holds: impl Fn(&mut World) -> bool + Send + Sync + 'static) -> Step {
    act(move |w| {
        if holds(w) {
            info!("demo check passed: {what}");
        } else {
            error!("demo check FAILED: {what}");
        }
    })
}

/// Waits a moment for it, because news needs its time.
fn soon(what: &'static str, holds: impl Fn(&mut World) -> bool + Send + Sync + 'static) -> Step {
    Box::new(move |w, t| {
        let fine = holds(w);
        if fine {
            info!("demo check passed: {what}, after {t:.2} s");
        } else if t > 8.0 {
            error!("demo check FAILED: {what}");
        }
        fine || t > 8.0
    })
}

fn cheered(what: &'static str, boon: Boon) -> Step {
    soon(what, move |w| w.resource::<Play>().boons().iter().any(|(b, _)| *b == boon))
}

fn company(count: usize) -> Step {
    Box::new(move |w, _| w.resource::<Party>().mates.len() == count && w.resource::<Party>().mates.values().all(|mate| mate.at().is_some()))
}

pub fn letters(what: impl Fn() -> String + Send + Sync + 'static) -> Step {
    act(move |w| {
        assert!(w.resource::<Typing>().is_on(), "nobody listens to letters");
        let entity = w.query_filtered::<Entity, With<Window>>().single(w).expect("there is a window");
        let mut press = |logical_key: Key, text: Option<&str>| {
            w.write_message(KeyboardInput { key_code: KeyCode::KeyA, logical_key, state: ButtonState::Pressed, text: text.map(Into::into), repeat: false, window: entity });
        };
        for letter in what().chars() {
            let letter = letter.to_string();
            press(Key::Character(letter.as_str().into()), Some(&letter));
        }
    })
}

pub fn enter() -> Step {
    act(|w| {
        let window = w.query_filtered::<Entity, With<Window>>().single(w).expect("there is a window");
        w.write_message(KeyboardInput { key_code: KeyCode::Enter, logical_key: Key::Enter, state: ButtonState::Pressed, text: None, repeat: false, window });
    })
}

fn join(offset: Vec2) -> Step {
    act(move |w| {
        let at = w.resource::<Party>().mates[&0].at().expect("the host is there");
        put(w, at + offset);
    })
}

/// What has to be the same for everybody, once nothing moves any more.
fn valley(play: &Play) -> String {
    let mut common = serde_json::to_value(play.common()).expect("a valley can be written down");
    let fields = common.as_object_mut().expect("it has fields");
    ["hour", "fires", "omens", "casks", "plots", "scraps"].iter().for_each(|volatile| _ = fields.remove(*volatile));
    serde_json::to_string_pretty(&common).expect("it is plain")
}

/// The host writes down how the valley is, and waits until everybody else has compared.
fn agree(name: &'static str, who: &'static str) -> Vec<Step> {
    let compared = move |who: &str| file(&format!("{name}_{who}"));
    if who == "host" {
        return vec![wait(1.2), act(move |w| fs::write(file(name), valley(w.resource::<Play>())).expect("the folder is there")), Box::new(move |_, _| compared("friend").exists() && compared("third").exists())];
    }
    let ours = PathBuf::from(std::env::var("COFFEE_DEMO").unwrap_or_default()).join(name);
    vec![
        hear(name),
        soon("the valley is the same for everybody", move |w| {
            let mine = valley(w.resource::<Play>());
            _ = fs::write(&ours, &mine);
            fs::read_to_string(file(name)).is_ok_and(|theirs| theirs == mine)
        }),
        act(move |_| fs::write(compared(who), "").expect("the folder is there")),
    ]
}

/// The whole game holds its breath, as if the network was gone.
fn vanish() -> Step {
    act(|_| {
        let me = std::process::id().to_string();
        _ = Command::new("sh").args(["-c", "kill -STOP $1; sleep $2; kill -CONT $1", "sh", &me, SILENCE]).spawn();
    })
}

fn to_together() -> Vec<Step> {
    use Control::*;
    vec![until(Mode::Title), wait(0.4), tap(Down), wait(0.1), tap(Use), wait(0.3)]
}

fn latte() -> Coffee {
    Coffee { drink: Drink::Latte, variety: Variety::Cloud, roast: RoastLevel::Light, beans: 0.9, shot: 0.9, art: Star::Gold, heat: Coffee::fresh() }
}

fn has_wood(play: &Play) -> bool {
    play.pack.iter().any(|p| p.what == Material::Wood)
}

/// Opens the valley, lets everybody in, and goes home at the end.
pub fn host() -> Vec<Step> {
    use Control::*;
    let mut steps = vec![called("Anna")];
    steps.extend(start());
    steps.extend(vec![
        hour(10.0), act(|w| w.resource_mut::<Play>().coins = 500), act(|w| put(w, Vec2::new(1310.0, 830.0))), wait(0.3),
        tap(Back), until(Mode::Paused), wait(0.2), tap(Down), wait(0.1), tap(Use), wait(0.3), shot("party_invite_shut"), tap(Use), wait(0.4), shot("party_invite"),
        act(|w| fs::write(file("code"), &w.resource::<Lobby>().code).expect("the folder is there")),
        tap(Back), wait(0.1), tap(Back), until(Mode::World),
        Box::new(|w, _| w.resource::<Party>().at_the_door().is_some()), wait(0.8), shot("party_door"), tap(Yes), company(1), tell("first"),
        Box::new(|w, _| w.resource::<Party>().at_the_door().is_some()), wait(0.2), tap(Yes), company(2), wait(1.0), shot("party_three"), tell("all"),
        hear("signs"), wait(0.3), shot("party_signs"), hear("said"), wait(0.3), shot("party_said"),
        // A cup goes round.
        act(|w| w.resource_mut::<Play>().cup = Some(latte())), hear("near"), wait(0.5), shot("party_hand"), tap(Use), wait(0.4), check("the cup is given away", |p| p.cup.is_none()), tell("given"),
        hear("cupped"), act(|w| w.resource_mut::<Play>().cup = Some(latte())), wait(0.5), shot("party_clink_offer"), tap(Use), wait(0.4), shot("party_clink"), cheered("a toast", Boon::Cheers), act(|w| w.resource_mut::<Play>().cup = None), tell("clinked"),
        hear("hug"), wait(0.5), shot("party_hug"), cheered("a hug", Boon::Hug), hear("hand up"), wait(0.4), tap(Sign(2)), wait(0.2), shot("party_five"), cheered("a high five", Boon::Five), tell("slapped"),
        // One tree, two axes.
        hear("bought"), soon("what a friend buys costs all", |w| w.resource::<Play>().coins < 500), super::beside(Job::Tree(2), Side::Left), wait(0.6), swing(Job::Tree(2), None, 4), shot("party_axes"), hear("felled"), wait(1.5), check("a friend felled a tree", |p| !p.can_fell(2)),
        hear("thrown"), soon("the wood of a friend lies there", |w| w.resource::<Play>().loose.iter().any(|l| l.what == Material::Wood)), shot("party_wood"),
    ]);
    steps.extend(agree("valley_1", "host"));
    // Two hands reach for the same log.
    steps.extend([
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            play.loose.clear();
            play.drop_at(Material::Skystone, (1310.0, 830.0));
            play.pack.clear();
        }),
        wait(1.0), tell("log"), act(|w| put(w, Vec2::new(1300.0, 830.0))), wait(1.0), tell("grab"), tap(Use), wait(1.5),
        act(|w| {
            let mine = w.resource::<Play>().pack.iter().filter(|p| p.what == Material::Skystone).count();
            fs::write(file("got_host"), mine.to_string()).expect("the folder is there");
        }),
        tell("served?"), hear("served"), soon("a friend served a guest", |w| w.resource::<Play>().today.cups == 1), shot("party_served"),
    ]);
    steps.extend(agree("valley_2", "host"));
    // Gone for a while, and back.
    steps.extend([
        tell("silence"), wait(0.3), vanish(), wait(14.0), company(2), wait(0.5), shot("party_back"), hear("mended"), hear("back"), company(2),
        hour(20.6), jump(SpotKind::WaterBed, 0), wait(0.6), tell("tired"), hear("friend in bed"), wait(0.6), shot("party_beds"), tap(Use), until(Mode::Night), wait(3.0), shot("party_waiting"), check("the night waits", |p| p.day == 1), tell("waits"),
        Box::new(|w, _| w.resource::<Play>().day == 2), wait(0.6), shot("party_morning"), tap(Use), until(Mode::World), hear("friend up"), hear("third up"),
    ]);
    steps.extend(agree("valley_3", "host"));
    steps.extend([
        tell("over"), wait(0.5), tap(Back), until(Mode::Paused), wait(0.2), act(|w| w.resource_mut::<list::List>().row = 4), tap(Use), until(Mode::Title), wait(1.0), shot("party_host_title"),
        verify("the door is shut", |w| !w.resource::<Party>().is_open()),
        verify("the save knows the friends", |_| crate::save::load(0).is_some_and(|saved| saved.companions.len() == 2 && saved.day == 2)),
    ]);
    steps
}

/// Comes in with the code, and does most of the work.
pub fn friend() -> Vec<Step> {
    use Control::*;
    let mut steps = vec![called("Ben"), hear("code")];
    steps.extend(to_together());
    steps.extend(vec![
        shot("party_together"), tap(Up), wait(0.1), tap(Up), wait(0.1), tap(Up), wait(0.1), tap(Use), wait(0.2), letters(|| "abcd".into()), wait(0.2), shot("party_code"), enter(), wait(0.3), shot("party_code_wrong"),
        verify("half a code leads nowhere", |w| w.resource::<Lobby>().failure.is_some()),
        tap(Use), wait(0.2), letters(|| fs::read_to_string(file("code")).expect("the host wrote it").to_lowercase()), wait(0.1), enter(),
        Box::new(|w, _| w.resource::<Party>().link().is_some_and(|(link, _)| link != Link::Calling)), wait(0.2), shot("party_way"),
        until(Mode::Mirror), wait(0.5), shot("party_mirror"), know_all(), tap(Right), wait(0.1), tap(Up), wait(0.1), tap(Use), until(Mode::World), wait(0.5), shot("party_arrived"),
        check("the coins are for all", |p| p.coins == 500),
        hear("all"), company(2), join(Vec2::new(34.0, 0.0)), wait(0.5), tap(Sign(0)), wait(0.2), tell("signs"), shot("party_sign"), wait(1.0),
        tap(Chat), wait(0.2), letters(|| "Coffee?".into()), wait(0.2), shot("party_chat"), enter(), wait(0.2), tell("said"), wait(0.5), tell("near"),
        hear("given"), soon("a cup from a friend", |w| w.resource::<Play>().cup.is_some()), shot("party_cup"), tell("cupped"), hear("clinked"), cheered("a toast", Boon::Cheers), wait(1.4), act(|w| w.resource_mut::<Play>().cup = None),
        tap(Hug), tell("hug"), wait(0.4), shot("party_hugs"), wait(1.8), tap(Sign(2)), tell("hand up"), hear("slapped"), cheered("a high five", Boon::Five), wait(0.8),
        jump(SpotKind::Market, 0), wait(0.4), tap(Use), until(Mode::Market), wait(0.4), tap(Use), wait(0.3), tap(Back), until(Mode::World), check("milk was bought", |p| p.coins < 500), wait(0.4), tell("bought"),
        super::beside(Job::Tree(2), Side::Front), wait(0.6), swing(Job::Tree(2), None, 12), Box::new(|w, _| !w.resource::<Tools>().is_busy()), wait(1.0), check("the tree is down", |p| !p.can_fell(2)), cheered("two axes", Boon::Team), tell("felled"),
        carry(&[Material::Wood]), jump(SpotKind::Sign, 0), hold(Down, 0.3), wait(0.3), tap(Remove), wait(1.5), check("the wood lies there", |p| !has_wood(p)), tell("thrown"),
    ]);
    steps.extend(agree("valley_1", "friend"));
    steps.extend(vec![
        hear("log"), act(|w| put(w, Vec2::new(1320.0, 830.0))), act(|w| w.resource_mut::<Play>().pack.clear()), hear("grab"), tap(Use), hear("got_host"), wait(0.5),
        verify("only one hand got it", |w| {
            let mine = w.resource::<Play>().pack.iter().filter(|p| p.what == Material::Skystone).count();
            let theirs: usize = fs::read_to_string(file("got_host")).unwrap_or_default().parse().unwrap_or(9);
            info!("demo the host has {theirs}, the friend has {mine}");
            mine + theirs == 1
        }),
        hear("served?"), jump(SpotKind::Sign, 0), wait(0.8), tap(Use), wait(0.4), check("the cafe is open", |p| p.open),
        Box::new(|w, _| w.query::<&Guest>().iter(w).next().is_some()), wait(0.5), shot("party_guest"), tell("guest"),
        meet(|p| p == Phase::Ordering, Vec2::new(0.0, -62.0)), wait(0.8), tap(Use), until(Mode::Talk), wait(0.4), tap(Use), until(Mode::World),
        act(|w| w.resource_mut::<Play>().cup = Some(latte())),
        meet(|p| p == Phase::Waiting, Vec2::new(0.0, 16.0)), wait(0.8), tap(Use), wait(0.8), shot("party_serve"), check("the guest took the cup", |p| p.cup.is_none()), tell("served"),
    ]);
    steps.extend(agree("valley_2", "friend"));
    steps.extend(vec![
        carry(&[Material::Wood]), hear("silence"),
        Box::new(|w, _| w.resource::<Party>().is_cut()), wait(0.5), shot("party_cut"),
        Box::new(|w, _| !w.resource::<Party>().is_cut()), wait(0.5), shot("party_mended"), check("everything is still in the pack", has_wood), tell("mended"),
        hear("tired"), jump(SpotKind::WaterBed, 1), wait(0.5), tap(Use), until(Mode::Night), wait(1.5), tell("friend in bed"), hear("waits"), shot("party_friend_waits"),
        Box::new(|w, _| w.resource::<Play>().day == 2), wait(4.5), tap(Use), until(Mode::World), check("a new day", |p| p.hour < 8.0), tell("friend up"),
    ]);
    steps.extend(agree("valley_3", "friend"));
    steps.extend(vec![
        hear("over"), until(Mode::Title), wait(0.8), shot("party_over"), verify("it is said why", |w| w.resource::<Lobby>().failure.is_some()),
        check("the own valley is behind the title", |p| p.companions.is_empty() && p.coins != 500),
    ]);
    steps
}

/// Finds the valley in the same network, goes home for a while, and comes back.
pub fn third() -> Vec<Step> {
    use Control::*;
    let near = || Box::new(|w: &mut World, _: f32| w.resource::<Lobby>().valleys.iter().any(|v| matches!(v.state, crate::together::lobby::Door::Open { .. }))) as Step;
    let mut steps = vec![called("Cleo"), hear("first")];
    steps.extend(to_together());
    steps.extend(vec![
        near(), wait(0.3), shot("party_near"), tap(Down), wait(0.1), tap(Use), until(Mode::Mirror), wait(0.3), know_all(), tap(Up), wait(0.1), tap(Use), until(Mode::World),
        hear("all"), company(2), join(Vec2::new(-64.0, 0.0)), wait(0.4), tap(Sign(1)), hear("said"), wait(0.3), shot("party_heard"),
    ]);
    steps.extend(agree("valley_1", "third"));
    steps.extend(vec![hear("guest"), soon("guests come for all", |w| w.query::<&Guest>().iter(w).next().is_some())]);
    steps.extend(agree("valley_2", "third"));
    steps.extend(vec![
        hear("mended"), wait(1.0), Box::new(|w, _| !w.resource::<Party>().is_cut()), carry(&[Material::Clay]), act(|w| put(w, Vec2::new(1340.0, 850.0))), wait(0.5),
        tap(Back), until(Mode::Paused), wait(0.2), shot("party_pause"), act(|w| w.resource_mut::<list::List>().row = 4), tap(Use), until(Mode::Title), wait(0.6), shot("party_home"), check("alone again", |p| p.pack.is_empty()),
    ]);
    steps.extend(to_together());
    steps.extend(vec![
        near(), wait(0.2), shot("party_known"), tap(Down), wait(0.1), tap(Use), until(Mode::World), wait(0.5), shot("party_again"),
        check("the clay is still there", |p| p.pack.iter().any(|m| m.what == Material::Clay)), see("back in the same place", |p| p.at.distance(Vec2::new(1340.0, 850.0)) < 12.0), tell("back"),
        hear("waits"), wait(0.4), jump(SpotKind::WaterBed, 0), wait(0.4), shot("party_two_asleep"), tap(Use), until(Mode::Night), Box::new(|w, _| w.resource::<Play>().day == 2), wait(4.5), tap(Use), until(Mode::World), tell("third up"),
    ]);
    steps.extend(agree("valley_3", "third"));
    steps.extend(vec![hear("over"), until(Mode::Title), wait(0.5)]);
    steps
}
