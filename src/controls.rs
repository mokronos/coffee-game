//! Keys by what they mean. Everything with a letter or a name follows the layout and remaps of the system,
//! so a swapped Escape works here too. Only walking goes by the position of the keys.

use bevy::{
    input::{
        ButtonState, InputSystems,
        keyboard::{Key, KeyboardFocusLost, KeyboardInput},
    },
    platform::collections::HashMap,
    prelude::*,
};

use crate::{together::Party, typing::Typing};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Control {
    Up,
    Down,
    Left,
    Right,
    Sprint,
    Space,
    Enter,
    Back,
    /// E
    Use,
    /// Q
    Swap,
    /// B
    Build,
    /// R
    Turn,
    /// C
    Color,
    /// X
    Remove,
    /// M
    Map,
    /// J
    Journal,
    /// K
    Skills,
    /// I
    Pack,
    /// Y
    Yes,
    /// N
    No,
    /// T
    Chat,
    /// H
    Hug,
    /// 1 to 5
    Sign(u8),
}

impl Control {
    /// The sign with the hand.
    pub const HIGH_FIVE: Self = Self::Sign(2);
}

pub type Controls = ButtonInput<Control>;

/// What was pressed while the valley does not listen: in the middle of a line of text, or while the line to the host is cut.
#[derive(Resource, Default)]
pub struct Aside(pub Vec<Control>);

/// Says yes in a menu.
pub const YES: [Control; 3] = [Control::Use, Control::Enter, Control::Space];

pub fn plugin(app: &mut App) {
    app.init_resource::<Controls>().init_resource::<Aside>().add_systems(PreUpdate, read.after(InputSystems));
}

fn meaning(event: &KeyboardInput) -> Option<Control> {
    let by_position = match event.key_code {
        KeyCode::KeyW => Some(Control::Up),
        KeyCode::KeyS => Some(Control::Down),
        KeyCode::KeyA => Some(Control::Left),
        KeyCode::KeyD => Some(Control::Right),
        _ => None,
    };
    by_position.or_else(|| match &event.logical_key {
        Key::ArrowUp => Some(Control::Up),
        Key::ArrowDown => Some(Control::Down),
        Key::ArrowLeft => Some(Control::Left),
        Key::ArrowRight => Some(Control::Right),
        Key::Shift => Some(Control::Sprint),
        Key::Space => Some(Control::Space),
        Key::Enter => Some(Control::Enter),
        Key::Escape => Some(Control::Back),
        Key::Character(text) if text.is_ascii() => letter(text.to_ascii_lowercase().as_str()),
        // Layouts without latin letters: the place where the letter would be.
        Key::Character(_) => match event.key_code {
            KeyCode::KeyE => letter("e"),
            KeyCode::KeyQ => letter("q"),
            KeyCode::KeyB => letter("b"),
            KeyCode::KeyR => letter("r"),
            KeyCode::KeyC => letter("c"),
            KeyCode::KeyX => letter("x"),
            KeyCode::KeyM => letter("m"),
            KeyCode::KeyJ => letter("j"),
            KeyCode::KeyK => letter("k"),
            KeyCode::KeyI => letter("i"),
            KeyCode::KeyY => letter("y"),
            KeyCode::KeyN => letter("n"),
            KeyCode::KeyT => letter("t"),
            KeyCode::KeyH => letter("h"),
            _ => None,
        },
        _ => None,
    })
}

fn letter(letter: &str) -> Option<Control> {
    match letter {
        " " => Some(Control::Space),
        "e" => Some(Control::Use),
        "q" => Some(Control::Swap),
        "b" => Some(Control::Build),
        "r" => Some(Control::Turn),
        "c" => Some(Control::Color),
        "x" => Some(Control::Remove),
        "m" => Some(Control::Map),
        "j" => Some(Control::Journal),
        "k" => Some(Control::Skills),
        "i" => Some(Control::Pack),
        "y" => Some(Control::Yes),
        "n" => Some(Control::No),
        "t" => Some(Control::Chat),
        "h" => Some(Control::Hug),
        "1" => Some(Control::Sign(0)),
        "2" => Some(Control::Sign(1)),
        "3" => Some(Control::Sign(2)),
        "4" => Some(Control::Sign(3)),
        "5" => Some(Control::Sign(4)),
        _ => None,
    }
}

pub fn read(
    mut events: MessageReader<KeyboardInput>,
    mut focus_lost: MessageReader<KeyboardFocusLost>,
    mut controls: ResMut<Controls>,
    mut aside: ResMut<Aside>,
    typing: Res<Typing>,
    party: Res<Party>,
    // A key means the same when it is let go as when it was pressed, whatever Shift did in between.
    mut down: Local<HashMap<KeyCode, Control>>,
) {
    controls.bypass_change_detection().clear();
    aside.0.clear();
    if typing.is_on() || party.is_cut() {
        aside.0.extend(events.read().filter(|event| event.state.is_pressed()).filter_map(meaning));
        focus_lost.clear();
        down.clear();
        controls.release_all();
        return;
    }
    for event in events.read() {
        match event.state {
            ButtonState::Pressed => {
                if let Some(control) = meaning(event) {
                    down.insert(event.key_code, control);
                    controls.press(control);
                }
            }
            ButtonState::Released => {
                if let Some(control) = down.remove(&event.key_code)
                    && !down.values().any(|c| *c == control)
                {
                    controls.release(control);
                }
            }
        }
    }
    if focus_lost.read().count() > 0 {
        down.clear();
        controls.release_all();
    }
}
