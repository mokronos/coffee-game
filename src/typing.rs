//! A line of text that is typed or pasted. While one is open, no key means anything else.

use bevy::{
    clipboard::Clipboard,
    input::{
        InputSystems,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
};

use crate::controls;

#[derive(Resource, Default)]
pub struct Typing {
    line: Option<Line>,
}

struct Line {
    text: String,
    limit: usize,
    end: Option<bool>,
}

impl Typing {
    pub fn begin(&mut self, text: &str, limit: usize) {
        self.line = Some(Line { text: text.into(), limit, end: None });
    }

    pub fn stop(&mut self) {
        self.line = None;
    }

    pub fn is_on(&self) -> bool {
        self.line.is_some()
    }

    /// What was typed so far, with a mark where the next letter goes.
    pub fn shown(&self) -> Option<String> {
        self.line.as_ref().map(|line| format!("{}_", line.text))
    }

    /// Hands over the line once Enter was pressed, and nothing after Escape. Either closes it.
    pub fn finished(&mut self) -> Option<Option<String>> {
        let done = self.line.as_ref()?.end?;
        self.line.take().map(|line| done.then(|| line.text.trim().to_string()))
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Typing>().add_systems(PreUpdate, write.after(InputSystems).after(controls::read));
}

pub fn write(mut events: MessageReader<KeyboardInput>, keys: Res<ButtonInput<Key>>, mut clipboard: ResMut<Clipboard>, mut typing: ResMut<Typing>) {
    if !typing.is_on() {
        events.clear();
        return;
    }
    let command = keys.pressed(Key::Control) || keys.pressed(Key::Super);
    for event in events.read().filter(|event| event.state.is_pressed()) {
        let Some(line) = &mut typing.line else { return };
        let fresh = match &event.logical_key {
            Key::Enter => {
                line.end = Some(true);
                return;
            }
            Key::Escape => {
                line.end = Some(false);
                return;
            }
            Key::Backspace => {
                line.text.pop();
                continue;
            }
            Key::Character(letter) if command && letter.eq_ignore_ascii_case("v") => clipboard.fetch_text().poll_result().and_then(Result::ok).unwrap_or_default(),
            Key::Paste => clipboard.fetch_text().poll_result().and_then(Result::ok).unwrap_or_default(),
            Key::Insert if keys.pressed(Key::Shift) => clipboard.fetch_text().poll_result().and_then(Result::ok).unwrap_or_default(),
            _ if command => continue,
            _ => event.text.as_ref().map(|text| text.to_string()).unwrap_or_default(),
        };
        let room = line.limit.saturating_sub(line.text.chars().count());
        line.text.extend(fresh.chars().filter(|c| !c.is_control()).take(room));
    }
}
