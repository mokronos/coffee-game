//! The small key that shows up right where E does something. Its words fade once they are familiar.

use bevy::{prelude::*, sprite::Anchor, text::TextLayoutInfo};

use crate::{
    Mode, Play,
    anim::Sheets,
    controls::{Control, Controls},
    interact::{Action, Offer},
    player::Player,
    ui::{CREAM, INK, PixelFont},
    world::GLOW_LAYER,
};

/// Standing still this long shows what can be done with quiet things, and later what a known key does.
const PAUSE: f32 = 0.3;
const WONDER: f32 = 1.1;
/// The key slides over to things this close by instead of fading.
const NEAR: f32 = 44.0;
const TEXT_SCALE: f32 = 0.18;
const KEY: f32 = 11.0;
const GAP: f32 = 3.0;
/// After using something the prompt stays away for a moment.
const DISCREET: f32 = 2.5;
/// Half the width and the height of the space the player needs to stay visible.
const FIGURE: Vec2 = Vec2::new(26.0, 44.0);

#[derive(Component, Default)]
pub struct Prompt {
    action: Option<Action>,
    /// Where it floats, with y pointing up.
    at: Vec2,
    shown: f32,
    words: f32,
    still: f32,
    fresh: bool,
}

#[derive(Component)]
struct Cap;
#[derive(Component)]
struct Words;

pub fn plugin(app: &mut App) {
    app.add_systems(PostStartup, build).add_systems(PostUpdate, float.before(TransformSystems::Propagate).before(bevy::sprite::update_text2d_layout));
}

fn build(mut commands: Commands, sheets: Res<Sheets>, font: Res<PixelFont>) {
    let text = |color| (Words, Text2d::default(), Anchor::CENTER_LEFT, TextFont { font: font.0.clone().into(), font_size: 48.0.into(), ..default() }, TextColor(color));
    commands.spawn((Prompt::default(), Transform::default(), Visibility::Hidden)).with_children(|prompt| {
        prompt.spawn((Cap, sheets.still("keycap", 0), Transform::default()));
        for (offset, color) in [(Vec3::new(1.0, -1.0, -0.1), INK), (Vec3::ZERO, CREAM)] {
            prompt.spawn((text(color), Transform::from_translation(offset).with_scale(Vec3::splat(TEXT_SCALE))));
        }
    });
}

fn float(
    time: Res<Time<Real>>,
    mode: Res<State<Mode>>,
    play: Res<Play>,
    controls: Res<Controls>,
    offer: Res<Offer>,
    player: Single<&Player>,
    prompt: Single<(&mut Prompt, &mut Transform, &mut Visibility)>,
    cap: Single<(&mut Sprite, &mut Transform), (With<Cap>, Without<Prompt>, Without<Words>)>,
    mut words: Query<(&mut Text2d, &mut TextColor, &mut Transform, &TextLayoutInfo), (With<Words>, Without<Prompt>)>,
) {
    let dt = time.delta_secs();
    let (mut prompt, mut transform, mut visibility) = prompt.into_inner();
    let ease = |rate: f32| 1.0 - (-rate * dt).exp();
    let offered = offer.action.filter(|_| *mode == Mode::World && player.busy <= 0.0);
    let mut to = Vec2::new(offer.at.x, offer.height - offer.at.y);
    let above_feet = to.y + player.at.y;
    if !player.swimming && (to.x - player.at.x).abs() < FIGURE.x && (0.0..FIGURE.y).contains(&above_feet) {
        to.y = FIGURE.y - player.at.y;
    }
    prompt.still = if player.velocity.length() < 8.0 { prompt.still + dt } else { (prompt.still + dt).min(0.0) };
    if offer.quiet && controls.just_pressed(Control::Use) {
        prompt.still = -DISCREET;
    }
    if let Some(action) = offered
        && prompt.action != offered
    {
        let slides = prompt.shown > 0.3 && prompt.at.distance(to) < NEAR;
        if !slides && prompt.shown > 0.05 {
            // Let the last one go before the next one comes.
            prompt.shown = (prompt.shown - 9.0 * dt).max(0.0);
        } else {
            prompt.action = offered;
            prompt.still = prompt.still.max(0.0);
            prompt.fresh = play.is_new_to(&action.habit(&offer.label));
            prompt.words = 0.0;
            if !slides {
                prompt.at = to;
            }
            let text = offer.hint.filter(|_| prompt.fresh).unwrap_or(&offer.label);
            words.iter_mut().for_each(|(mut words, ..)| words.0 = text.into());
        }
    }
    let same = offered.is_some() && prompt.action == offered;
    let wanted = same && (!offer.quiet || prompt.still > PAUSE);
    let shown = prompt.shown;
    prompt.shown += (wanted as u8 as f32 - shown) * ease(if wanted { 14.0 } else { 18.0 });
    if offered.is_none() && prompt.shown < 0.02 {
        prompt.action = None;
    }
    let talks = wanted && (prompt.fresh || prompt.still > WONDER);
    let old = prompt.words;
    prompt.words += (talks as u8 as f32 - old) * ease(12.0);
    visibility.set_if_neq(if prompt.shown > 0.02 { Visibility::Inherited } else { Visibility::Hidden });
    if prompt.shown <= 0.02 {
        return;
    }
    if same {
        let at = prompt.at;
        prompt.at += (to - at) * ease(16.0);
    }
    let bob = (time.elapsed_secs() * 2.6).sin() * 0.8;
    transform.translation = Vec3::new(prompt.at.x, prompt.at.y + bob - 5.0 * (1.0 - prompt.shown), GLOW_LAYER + 10.0);
    transform.scale = Vec3::splat(0.7 + 0.3 * prompt.shown);

    let width = words.iter().next().map_or(0.0, |(.., layout)| layout.size.x * TEXT_SCALE);
    let left = -0.5 * (width + GAP) * prompt.words;
    let (mut sprite, mut key) = cap.into_inner();
    sprite.color.set_alpha(prompt.shown * if offer.quiet { 0.85 } else { 1.0 });
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = controls.pressed(Control::Use) as usize;
    }
    key.translation.x = left;
    for (_, mut color, mut transform, _) in &mut words {
        color.0.set_alpha(prompt.shown * prompt.words.powi(2));
        let shift = if transform.translation.z < 0.0 { 1.0 } else { 0.0 };
        transform.translation.x = left + KEY / 2.0 + GAP + shift;
    }
}
