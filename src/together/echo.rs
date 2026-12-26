//! What one player does can be seen and heard by the others: dust, splashes, hearts, and the sounds that go with them.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Happened, Happening, Party};
use crate::{
    Mode,
    fx::{Puff, Scenery},
    player::Player,
    world::nearness,
};

/// How far away a friend can be heard.
const EARSHOT: f32 = 300.0;
const MOST: usize = 24;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Echo {
    Puff { kind: Puff, at: (f32, f32), height: f32, count: u8 },
    Ring { at: (f32, f32) },
    Icon { at: (f32, f32), icon: String },
    Sound { name: String, volume: f32, pitch: f32 },
}

/// Everything the player caused since the last look.
#[derive(Resource, Default)]
pub struct Echoes(Vec<Echo>);

impl Echoes {
    pub fn push(&mut self, echo: Echo) {
        if self.0.len() < MOST {
            self.0.push(echo);
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Echoes>().add_systems(Update, hear).add_systems(PostUpdate, call.before(super::speak));
}

/// What happens in a close-up stays there.
fn call(mode: Res<State<Mode>>, player: Single<&Player>, mut echoes: ResMut<Echoes>, mut party: ResMut<Party>) {
    let echoes = std::mem::take(&mut echoes.bypass_change_detection().0);
    if !echoes.is_empty() && party.has_company() && !mode.hides_valley() {
        party.bypass_change_detection().tell(Happening::Echoes { at: player.at.into(), echoes });
    }
}

fn hear(mut happened: MessageReader<Happened>, mode: Res<State<Mode>>, player: Single<&Player>, mut fx: Scenery) {
    for Happened(_, happening) in happened.read() {
        let Happening::Echoes { at, echoes } = happening else { continue };
        let near = nearness(Vec2::from(*at), player.at, EARSHOT);
        for echo in echoes {
            match echo {
                Echo::Puff { kind, at, height, count } => fx.puff(*kind, Vec2::from(*at), *height, *count as usize),
                Echo::Ring { at } => fx.ring(Vec2::from(*at), "ring"),
                Echo::Icon { at, icon } => fx.icon(Vec2::from(*at), icon),
                Echo::Sound { name, volume, pitch } if near > 0.02 && !mode.hides_valley() => fx.sounds.play_at(name, volume * near, *pitch),
                Echo::Sound { .. } => {}
            }
        }
    }
}
