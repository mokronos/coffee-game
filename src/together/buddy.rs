//! The figures of everybody else. Each computer sends the picture of its own player twenty times a second, and shows those of the others a moment later.

use std::collections::VecDeque;

use bevy::{prelude::*, sprite::Anchor};
use serde::{Deserialize, Serialize};

use super::{Mate, Party, SEATS};
use crate::{
    Mode,
    anim::{Animation, Sheets},
    player::Player,
    ui::{INK, PixelFont},
    wardrobe::Wardrobe,
    world::{BUBBLE_LAYER, place},
};

pub const COLOURS: [Color; SEATS] = [Color::srgb(1.0, 0.85, 0.45), Color::srgb(0.55, 0.88, 0.95), Color::srgb(0.98, 0.65, 0.72), Color::srgb(0.7, 0.92, 0.55)];
/// Behind the newest picture, so that there is always one to go to.
const DELAY: f32 = 0.11;
const KEEP: f32 = 1.0;
/// Whoever moves further than this between two pictures went through a door.
const JUMP: f32 = 60.0;
const SHEETS: [&str; 9] = ["player", "axe_old_work", "axe_copper_work", "axe_iron_work", "axe_star_work", "pick_old_work", "pick_copper_work", "pick_iron_work", "pick_star_work"];
const NAME: f32 = 47.0;

/// How somebody looks at one moment.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Where the feet are.
    pub at: (f32, f32),
    /// Where the picture is, seen from there, with y pointing up.
    shift: (f32, f32),
    sheet: u8,
    frame: u16,
    pub sunk: u8,
    tint: [f32; 4],
    /// One of `Mode`, for what they are busy with.
    busy: Option<u8>,
    /// In the valley, and not in a menu.
    pub out: bool,
    /// On a bench, letting time fly.
    pub dozes: bool,
    /// With a cup in their hands.
    pub carries: bool,
}

#[derive(Default)]
pub struct Track(VecDeque<(f32, Pose)>);

impl Track {
    pub fn push(&mut self, now: f32, pose: Pose) {
        self.0.push_back((now, pose));
        while self.0.front().is_some_and(|(then, _)| now - then > KEEP) {
            self.0.pop_front();
        }
    }

    pub fn last(&self) -> Option<&Pose> {
        self.0.back().map(|(_, pose)| pose)
    }

    /// The pose at a moment, between the two pictures around it.
    fn show(&self, now: f32) -> Option<Pose> {
        let next = self.0.iter().position(|(then, _)| *then >= now);
        let (before, after) = match next {
            Some(0) => return Some(self.0[0].1),
            Some(i) => (self.0[i - 1], self.0[i]),
            None => return self.last().copied(),
        };
        let (from, to) = (Vec2::from(before.1.at), Vec2::from(after.1.at));
        if from.distance(to) > JUMP {
            return Some(before.1);
        }
        let share = ((now - before.0) / (after.0 - before.0).max(0.001)).clamp(0.0, 1.0);
        let shift = Vec2::from(before.1.shift).lerp(after.1.shift.into(), share);
        Some(Pose { at: from.lerp(to, share).into(), shift: shift.into(), ..before.1 })
    }
}

/// A sign over the head for what somebody does while they stand there.
const SIGNS: [(&[Mode], &str); 12] = [
    (&[Mode::Pick], "cherry_valley"),
    (&[Mode::Wash], "drop"),
    (&[Mode::Roast], "medium_valley"),
    (&[Mode::Bench, Mode::Grind, Mode::Lever, Mode::Sand, Mode::Drip, Mode::Steam, Mode::Toss, Mode::Pour], "espresso"),
    (&[Mode::Potter, Mode::Throw], "vase"),
    (&[Mode::Carpenter, Mode::Hammer, Mode::Decorate], "hammer"),
    (&[Mode::Smithy, Mode::Forge], "iron"),
    (&[Mode::Market, Mode::Chest], "bag"),
    (&[Mode::Notebook, Mode::Board, Mode::Skills], "notebook"),
    (&[Mode::Chart], "map"),
    (&[Mode::Mirror], "brush"),
    (&[Mode::Paused], "clock"),
];

#[derive(Component)]
pub struct Buddy(pub u8);
#[derive(Component)]
struct Label(u8);
#[derive(Component)]
struct Busy(u8, Option<u8>);

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (appear, act).chain());
}

pub fn pose(mode: Mode, player: &Player, carries: bool, animation: &Animation, sprite: &Sprite, transform: &Transform, sheets: &Sheets) -> Pose {
    let shift = (transform.translation - place(player.at)).truncate();
    let sunk = sprite.rect.map_or(0.0, |rect| sheets.size(animation.sheet()).y - rect.max.y);
    let c = sprite.color.to_srgba();
    Pose {
        at: player.at.into(),
        shift: shift.into(),
        sheet: SHEETS.iter().position(|sheet| *sheet == animation.sheet()).unwrap_or(0) as u8,
        frame: sprite.texture_atlas.as_ref().map_or(0, |atlas| atlas.index as u16),
        sunk: sunk as u8,
        tint: [c.red, c.green, c.blue, c.alpha],
        busy: SIGNS.iter().position(|(modes, _)| modes.contains(&mode)).map(|i| i as u8),
        out: matches!(mode, Mode::World | Mode::Talk),
        dozes: player.rest.is_some_and(|rest| rest.flies),
        carries,
    }
}

/// Figures come and go with their players.
fn appear(mut commands: Commands, party: Res<Party>, wardrobe: Res<Wardrobe>, sheets: Res<Sheets>, font: Res<PixelFont>, buddies: Query<(Entity, &Buddy)>, labels: Query<(&Label, &Text2d)>) {
    for (entity, buddy) in &buddies {
        let label = labels.iter().find(|(label, _)| label.0 == buddy.0);
        if party.mates.get(&buddy.0).is_none_or(|mate| label.is_some_and(|(_, text)| text.0 != mate.name)) {
            commands.entity(entity).despawn();
        }
    }
    for (&seat, mate) in &party.mates {
        if mate.track.last().is_none() || buddies.iter().any(|(_, buddy)| buddy.0 == seat) {
            continue;
        }
        let mut sprite = sheets.still("player", 0);
        sprite.image = wardrobe.picture(seat, "player").unwrap_or_default();
        let words = |color| (Text2d::new(&mate.name), TextFont { font: font.0.clone().into(), font_size: 44.0.into(), ..default() }, TextColor(color));
        let colour = COLOURS[seat as usize % SEATS];
        commands.spawn((Buddy(seat), sprite, Anchor::BOTTOM_CENTER, Transform::default(), Visibility::Hidden)).with_children(|body| {
            body.spawn((Label(seat), words(colour), Transform::from_xyz(0.0, NAME, BUBBLE_LAYER).with_scale(Vec3::splat(0.2)))).with_child((words(INK), Transform::from_xyz(4.0, -4.0, -0.1)));
            body.spawn((Busy(seat, None), sheets.tagged("icons", "clock"), Transform::from_xyz(0.0, NAME + 13.0, BUBBLE_LAYER), Visibility::Hidden));
        });
    }
}

fn act(
    time: Res<Time<Real>>,
    party: Res<Party>,
    wardrobe: Res<Wardrobe>,
    sheets: Res<Sheets>,
    mut buddies: Query<(&Buddy, &mut Sprite, &mut Transform, &mut Visibility)>,
    mut signs: Query<(&mut Busy, &mut Sprite, &mut Transform, &mut Visibility), Without<Buddy>>,
) {
    let now = time.elapsed_secs() - DELAY;
    for (buddy, mut sprite, mut transform, mut visibility) in &mut buddies {
        let Some(pose) = party.mates.get(&buddy.0).and_then(|mate| mate.track.show(now)) else { continue };
        visibility.set_if_neq(Visibility::Inherited);
        transform.translation = place(pose.at.into()) + Vec2::from(pose.shift).extend(0.0);
        let sheet = SHEETS[pose.sheet as usize % SHEETS.len()];
        let size = sheets.size(sheet);
        let rect = (pose.sunk > 0).then(|| Rect::new(0.0, 0.0, size.x, size.y - pose.sunk as f32));
        let mut atlas = sheets.atlas_of(sheet);
        atlas.index = pose.frame as usize;
        let color = Color::srgba(pose.tint[0], pose.tint[1], pose.tint[2], pose.tint[3]);
        let image = wardrobe.picture(buddy.0, sheet).unwrap_or_default();
        if sprite.texture_atlas.as_ref() != Some(&atlas) || sprite.rect != rect || sprite.color != color || sprite.image != image {
            *sprite = Sprite { image, texture_atlas: Some(atlas), custom_size: Some(size), rect, color, ..default() };
        }
    }
    for (mut busy, mut sprite, mut transform, mut visibility) in &mut signs {
        let now = party.mates.get(&busy.0).and_then(Mate::busy);
        visibility.set_if_neq(if now.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        transform.translation.y = NAME + 13.0 + (time.elapsed_secs() * 3.0).sin();
        if busy.1 != now {
            busy.1 = now;
            if let Some(sign) = now {
                *sprite = sheets.tagged("icons", SIGNS[sign as usize % SIGNS.len()].1);
            }
        }
    }
}

impl Mate {
    fn busy(&self) -> Option<u8> {
        self.track.last()?.busy
    }
}
