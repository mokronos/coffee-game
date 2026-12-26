//! Small things that make actions feel good: particles, pop-up numbers, squash and shake.

use bevy::{
    ecs::system::SystemParam,
    prelude::*,
    sprite::{Anchor, SpriteImageMode},
    text::{TextBounds, TextLayoutInfo},
};
use coffee_sim::rng::Rng;
use serde::{Deserialize, Serialize};

use crate::{
    anim::Sheets,
    quiet::News,
    sound::Sounds,
    together::echo::{Echo, Echoes},
    ui::{GOLD, INK, PixelFont},
    world::{BUBBLE_LAYER, FLOOR, place},
};

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub enum Puff {
    Dust,
    Water,
    Leaf,
    Soil,
    Bean,
    Cherry,
    Spark,
    Steam,
    Smoke,
    Ember,
    Chip,
    Shard,
    Gem,
    Petal,
    /// One drop from wet clothes.
    Drip,
    Sweat,
}

#[derive(Component)]
struct Particle {
    at: Vec2,
    drift: Vec2,
    height: f32,
    rise: f32,
    gravity: f32,
    life: f32,
    age: f32,
    layer: f32,
}

/// Rises and fades: numbers, hearts, coins.
#[derive(Component)]
struct Floating {
    life: f32,
    age: f32,
    speed: f32,
}

/// Words that make room for newer ones, with what they say.
#[derive(Component)]
struct Words {
    text: String,
    spoken: bool,
    /// Room for the picture in front of them.
    room: f32,
}

/// The sheet behind spoken words. It grows to fit them.
#[derive(Component)]
struct Paper;

#[derive(Component)]
pub struct Fading(pub f32);

/// Stays for so many seconds.
#[derive(Component)]
struct Passing(f32);

/// How long the pictures of `splash_ring` take.
const RING: f32 = 0.49;

/// A springy squash of anything that stands on its feet.
#[derive(Component, Default)]
pub struct Squash(f32);

#[derive(Resource, Default)]
pub struct Shake(pub f32);

/// Lifts new effects above a full-screen close-up while it is not zero.
#[derive(Resource, Default)]
pub struct FxLayer(pub f32);

#[derive(Resource)]
pub struct Dice(pub Rng);

/// Whatever the player causes (`MINE`) is also shown to friends who play along.
#[derive(SystemParam)]
pub struct Fx<'w, 's, const MINE: bool = true> {
    pub commands: Commands<'w, 's>,
    pub sheets: Res<'w, Sheets>,
    font: Res<'w, PixelFont>,
    pub dice: ResMut<'w, Dice>,
    pub shake: ResMut<'w, Shake>,
    pub news: ResMut<'w, News>,
    layer: Res<'w, FxLayer>,
    echoes: ResMut<'w, Echoes>,
    pub sounds: Sounds<'w, 's, MINE>,
}

/// For what the valley does by itself. Everybody sees their own.
pub type Scenery<'w, 's> = Fx<'w, 's, false>;

pub fn plugin(app: &mut App) {
    app.init_resource::<Shake>()
        .init_resource::<FxLayer>()
        .insert_resource(Dice(Rng::new(0x5eed_c0ff_ee01)))
        .add_systems(Update, (fly, float, make_room, fit_paper, fade, pass, squash).chain());
}

impl<const MINE: bool> Fx<'_, '_, MINE> {
    /// The valley goes on behind a close-up.
    fn layer(&self) -> f32 {
        if MINE { self.layer.0 } else { 0.0 }
    }

    fn echo(&mut self, echo: Echo) {
        if MINE {
            self.echoes.push(echo);
        }
    }

    pub fn puff(&mut self, kind: Puff, at: Vec2, height: f32, count: usize) {
        let (colors, size, speed, rise, gravity, life): (&[u32], f32, f32, f32, f32, f32) = match kind {
            Puff::Dust => (&[0xefcf9f, 0xe0b782, 0xcf9d68], 3.0, 26.0, 22.0, 40.0, 0.45),
            Puff::Water => (&[0x5cb0c4, 0x93d3d6, 0xd6f3ea], 2.0, 34.0, 60.0, 260.0, 0.6),
            Puff::Leaf => (&[0x6ba046, 0x9cc552, 0x437a3f], 2.0, 40.0, 55.0, 130.0, 0.9),
            Puff::Soil => (&[0x7a4b35, 0x9c6643, 0x6b3a2e], 2.0, 30.0, 60.0, 260.0, 0.55),
            Puff::Bean => (&[0x7e4322, 0xa8672f, 0xe3ab68], 2.0, 36.0, 80.0, 300.0, 0.7),
            Puff::Cherry => (&[0xc2443f, 0xe5735a, 0x8f2a35], 3.0, 42.0, 80.0, 280.0, 0.7),
            Puff::Spark => (&[0xffe58a, 0xfffaea, 0xefb845], 2.0, 55.0, 60.0, 90.0, 0.6),
            Puff::Steam => (&[0xfffaea, 0xdfe8ee], 3.0, 7.0, 24.0, -6.0, 1.0),
            Puff::Smoke => (&[0x7b778c, 0xa19eac, 0x565269], 4.0, 9.0, 28.0, -4.0, 1.2),
            Puff::Chip => (&[0xf0c98a, 0xd9a05c, 0x9c6643], 2.0, 48.0, 62.0, 280.0, 0.7),
            Puff::Shard => (&[0xb9b4bd, 0x7b778c, 0xe08a3c], 2.0, 52.0, 66.0, 300.0, 0.7),
            Puff::Gem => (&[0xc9b2ff, 0xf3ecff, 0x9a7be0], 1.0, 6.0, 14.0, 10.0, 0.8),
            Puff::Petal => (&[0xf0a3bb, 0xfbd0d6, 0xfff0ee], 2.0, 46.0, 14.0, 26.0, 2.2),
            Puff::Drip => (&[0x5cb0c4, 0x93d3d6], 1.0, 7.0, 4.0, 200.0, 0.5),
            Puff::Sweat => (&[0x8fd0e6, 0xe6f8fb], 1.0, 26.0, 40.0, 190.0, 0.5),
            Puff::Ember => (&[0xf58a25, 0xffd34d, 0xd9431f], 2.0, 20.0, 60.0, 40.0, 0.7),
        };
        self.echo(Echo::Puff { kind, at: at.into(), height, count: count.min(255) as u8 });
        let layer = self.layer();
        let dice = &mut self.dice.0;
        for _ in 0..count {
            let angle = Vec2::from_angle(dice.range(0.0, std::f32::consts::TAU)) * Vec2::new(1.0, 0.55);
            let hex = dice.choose(colors);
            let color = Color::srgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
            let particle = Particle {
                at: at + angle * dice.range(0.0, 5.0),
                drift: angle * speed * dice.range(0.3, 1.0),
                height,
                rise: rise * dice.range(0.5, 1.15),
                gravity,
                life: life * dice.range(0.6, 1.1),
                age: 0.0,
                layer,
            };
            let transform = Transform::from_translation(place(particle.at) + Vec3::new(0.0, height, particle.layer));
            self.commands.spawn((Sprite::from_color(color, Vec2::splat(size)), transform, particle));
        }
    }

    /// Waves on water, or the small splash of a raindrop.
    pub fn ring(&mut self, at: Vec2, tag: &'static str) {
        self.echo(Echo::Ring { at: at.into() });
        let transform = Transform::from_xyz(at.x, -at.y - 8.0, FLOOR + 0.1);
        self.commands.spawn((self.sheets.looping("splash_ring", tag), transform, Passing(RING)));
    }

    pub fn text(&mut self, at: Vec2, text: impl Into<String>, color: Color) {
        let text = text.into();
        let line = Words { text: text.clone(), spoken: false, room: 0.0 };
        let words = |color| (Text2d::new(text.clone()), TextFont { font: self.font.0.clone().into(), font_size: 48.0.into(), ..default() }, TextColor(color));
        // Bevy's own text shadow has the same depth as the text and may end up in front of it.
        let shadow = (words(INK), Transform::from_xyz(4.0, -4.0, -0.1), Floating { life: 1.3, age: 0.0, speed: 0.0 });
        let place = self.above(at, 48.0).with_scale(Vec3::splat(0.25));
        self.commands.spawn((line, words(color), place, Floating { life: 1.3, age: 0.0, speed: 16.0 }, children![shadow]));
    }

    /// What somebody gets: a small picture and how many of it.
    pub fn gain(&mut self, at: Vec2, icon: &str, amount: impl std::fmt::Display) {
        let words = |color| (Text2d::new(format!("+{amount}")), TextFont { font: self.font.0.clone().into(), font_size: 48.0.into(), ..default() }, TextColor(color), Anchor::CENTER_LEFT);
        let rising = |speed| Floating { life: 1.5, age: 0.0, speed };
        let shadow = (words(INK), Transform::from_xyz(4.0, -4.0, -0.1), rising(0.0));
        let picture = (self.sheets.tagged("icons", icon), Transform::from_xyz(-38.0, 0.0, 0.0).with_scale(Vec3::splat(3.4)), rising(0.0));
        let place = self.above(at, 48.0).with_scale(Vec3::splat(0.25));
        self.commands.spawn((Words { text: String::new(), spoken: false, room: 20.0 }, words(GOLD), place, rising(14.0), children![shadow, picture]));
    }

    /// Something said out loud, readable for a few seconds.
    pub fn say(&mut self, at: Vec2, text: &str) {
        let mut atlas = self.sheets.atlas("panel", "frames");
        atlas.index = 1;
        let mut paper = Sprite::from_atlas_image(self.sheets.image("panel"), atlas);
        paper.image_mode = SpriteImageMode::Sliced(TextureSlicer { border: BorderRect::from(6.0), max_corner_scale: 4.0, ..default() });
        paper.custom_size = Some(Vec2::ZERO);
        self.commands.spawn((
            Words { text: text.into(), spoken: true, room: 0.0 },
            Text2d::new(text),
            TextFont { font: self.font.0.clone().into(), font_size: 40.0.into(), ..default() },
            TextLayout::new(Justify::Center, LineBreak::WordBoundary),
            TextBounds::new_horizontal(480.0),
            TextColor(INK),
            self.above(at, 62.0).with_scale(Vec3::splat(0.25)),
            Floating { life: 4.0, age: 0.0, speed: 2.0 },
            children![(Paper, paper, Transform::from_xyz(0.0, 0.0, -0.1))],
        ));
    }

    pub fn icon(&mut self, at: Vec2, icon: &str) {
        self.echo(Echo::Icon { at: at.into(), icon: icon.into() });
        let sprite = self.sheets.tagged("icons", icon);
        self.lift(at, sprite);
    }

    /// Lets a small picture rise and fade.
    pub fn lift(&mut self, at: Vec2, sprite: Sprite) {
        let at = at + Vec2::X * self.dice.0.range(-9.0, 9.0);
        self.commands.spawn((sprite, self.above(at, 34.0), Floating { life: 1.1, age: 0.0, speed: 22.0 }));
    }

    fn above(&self, at: Vec2, height: f32) -> Transform {
        let layer = if self.layer() > 0.0 { self.layer() + 60.0 } else { BUBBLE_LAYER };
        Transform::from_translation(place(at) + Vec3::new(0.0, height, layer))
    }

    pub fn squash(&mut self, entity: Entity) {
        self.commands.entity(entity).insert(Squash::default());
    }
}

fn fly(mut commands: Commands, time: Res<Time>, mut particles: Query<(Entity, &mut Particle, &mut Transform, &mut Sprite)>) {
    let dt = time.delta_secs();
    for (entity, mut p, mut transform, mut sprite) in &mut particles {
        p.age += dt;
        if p.age > p.life {
            commands.entity(entity).despawn();
            continue;
        }
        p.rise -= p.gravity * dt;
        p.height += p.rise * dt;
        if p.height < 0.0 {
            p.height = 0.0;
            p.rise *= -0.35;
            p.drift *= 0.5;
        }
        let drift = p.drift;
        p.at += drift * dt;
        transform.translation = place(p.at) + Vec3::new(0.0, p.height, p.layer);
        sprite.color.set_alpha(((1.0 - p.age / p.life) * 2.0).min(1.0));
    }
}

fn float(
    mut commands: Commands,
    time: Res<Time>,
    mut floating: Query<(Entity, &mut Floating, &mut Transform, Option<&mut Sprite>, Option<&mut TextColor>)>,
) {
    for (entity, mut f, mut transform, sprite, color) in &mut floating {
        f.age += time.delta_secs();
        if f.age > f.life {
            commands.entity(entity).try_despawn();
            continue;
        }
        transform.translation.y += f.speed * time.delta_secs() * (1.0 - f.age / f.life);
        let alpha = ((f.life - f.age) * 3.0).min(1.0);
        if let Some(mut sprite) = sprite {
            sprite.color.set_alpha(alpha);
        }
        if let Some(mut color) = color {
            color.0.set_alpha(alpha);
        }
    }
}

/// Texts never cover each other: older ones move up, somebody who speaks again stops the last sentence, and the same words are only shown once.
fn make_room(mut commands: Commands, new: Query<Entity, Added<Words>>, mut lines: Query<(Entity, &Words, &mut Floating, &mut Transform, &TextLayoutInfo)>) {
    let mut gone: Vec<Entity> = Vec::new();
    for fresh in &new {
        let Ok((_, words, _, place, _)) = lines.get(fresh) else { continue };
        let (text, spoken, at) = (words.text.clone(), words.spoken, place.translation);
        for (entity, words, mut floating, place, _) in &mut lines {
            let gap = (place.translation - at).abs();
            if entity == fresh || gone.contains(&entity) || floating.age == 0.0 || gap.x > 60.0 || gap.y > 60.0 {
                continue;
            }
            if spoken && words.spoken {
                gone.push(entity);
            } else if !text.is_empty() && words.text == text {
                floating.age = floating.age.min(0.3);
                gone.push(fresh);
            }
        }
    }
    gone.iter().for_each(|&entity| commands.entity(entity).try_despawn());
    let mut order: Vec<(f32, bool, Entity)> = lines.iter().filter(|l| !gone.contains(&l.0)).map(|(entity, words, floating, ..)| (floating.age, words.spoken, entity)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut placed: Vec<Rect> = Vec::new();
    for (_, spoken, entity) in order {
        let Ok((_, words, _, mut place, layout)) = lines.get_mut(entity) else { continue };
        let size = layout.size * place.scale.truncate() + if spoken { Vec2::new(18.0, 14.0) } else { Vec2::new(6.0 + words.room, 2.0) };
        let mut area = Rect::from_center_size(place.translation.truncate(), size);
        while let Some(other) = placed.iter().find(|other| !other.intersect(area).is_empty()) {
            let up = other.max.y - area.min.y + 0.5;
            area = Rect::from_center_size(area.center() + Vec2::Y * up, size);
        }
        if layout.size.x > 0.0 {
            placed.push(area);
        }
        place.translation.y = area.center().y;
    }
}

fn fit_paper(mut papers: Query<(&ChildOf, &mut Sprite), With<Paper>>, words: Query<(&TextLayoutInfo, &TextColor)>) {
    for (parent, mut paper) in &mut papers {
        if let Ok((layout, color)) = words.get(parent.parent()) {
            paper.custom_size = Some(layout.size + Vec2::new(72.0, 56.0));
            paper.color.set_alpha(color.0.alpha());
        }
    }
}

fn fade(mut commands: Commands, time: Res<Time>, mut fading: Query<(Entity, &Fading, &mut Sprite)>) {
    for (entity, fading, mut sprite) in &mut fading {
        let alpha = sprite.color.alpha() - fading.0 * time.delta_secs();
        if alpha <= 0.0 {
            commands.entity(entity).despawn();
        } else {
            sprite.color.set_alpha(alpha);
        }
    }
}

fn pass(mut commands: Commands, time: Res<Time>, mut passing: Query<(Entity, &mut Passing)>) {
    for (entity, mut left) in &mut passing {
        left.0 -= time.delta_secs();
        if left.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn squash(mut commands: Commands, time: Res<Time>, mut squashed: Query<(Entity, &mut Squash, &mut Transform)>) {
    for (entity, mut squash, mut transform) in &mut squashed {
        squash.0 += time.delta_secs();
        let wave = 0.24 * (-squash.0 * 7.0).exp() * (squash.0 * 24.0).cos();
        if squash.0 > 0.8 {
            transform.scale = Vec3::ONE;
            commands.entity(entity).remove::<Squash>();
        } else {
            transform.scale = Vec3::new(1.0 + wave, 1.0 - wave, 1.0);
        }
    }
}
