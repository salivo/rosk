use crate::layouts::{KeyClass, KeyEntry, build_default_layout};
use crate::misc_lib::key_mapping::KeyCode;
use crate::themes::KeyboardTheme;
use crate::{KeyboardState, Message};
use iced::Element;

const CAPSLOCK: KeyCode = KeyCode {
    bt_hid: KeyCode::SHIFT.bt_hid,
    character: KeyCode::SHIFT.character,
    name: "capslock",
    shift_name: "capslock",
};

const LAYER_0: &[&[KeyEntry]] = &[
    &[
        KeyEntry::Standard {
            key: KeyCode::GRAVE,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_1,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_2,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_3,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_4,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_5,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_6,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_7,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_8,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_9,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_0,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::MINUS,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::EQUAL,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::BACKSPACE,
            width: 20,
            class: KeyClass::Secondary,
        },
    ],
    &[
        KeyEntry::Standard {
            key: KeyCode::TAB,
            width: 15,
            class: KeyClass::Secondary,
        },
        KeyEntry::Standard {
            key: KeyCode::Q,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::W,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::E,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::R,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::T,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::Y,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::U,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::I,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::O,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::P,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::LEFT_BRACKET,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::RIGHT_BRACKET,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::BACKSLASH,
            width: 15,
            class: KeyClass::Secondary,
        },
    ],
    &[
        KeyEntry::Modifier {
            key: CAPSLOCK,
            width: 18,
            class: KeyClass::Secondary,
        },
        KeyEntry::Standard {
            key: KeyCode::A,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::S,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::D,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::F,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::G,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::H,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::J,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::K,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::L,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::SEMICOLON,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::QUOTE,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::RETURN,
            width: 22,
            class: KeyClass::Accent,
        },
    ],
    &[
        KeyEntry::Modifier {
            key: KeyCode::SHIFT,
            width: 22,
            class: KeyClass::Secondary,
        },
        KeyEntry::Standard {
            key: KeyCode::Z,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::X,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::C,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::V,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::B,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::N,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::M,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::COMMA,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::DOT,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::SLASH,
            width: 10,
            class: KeyClass::Primary,
        },
        KeyEntry::Modifier {
            key: KeyCode::SHIFT,
            width: 28,
            class: KeyClass::Secondary,
        },
    ],
    &[
        KeyEntry::Modifier {
            key: KeyCode::CTRL,
            width: 10,
            class: KeyClass::Secondary,
        },
        KeyEntry::Modifier {
            key: KeyCode::META,
            width: 10,
            class: KeyClass::Secondary,
        },
        KeyEntry::Modifier {
            key: KeyCode::ALT,
            width: 10,
            class: KeyClass::Secondary,
        },
        KeyEntry::Standard {
            key: KeyCode::SPACE,
            width: 64,
            class: KeyClass::Primary,
        },
        KeyEntry::Modifier {
            key: KeyCode::ALT,
            width: 10,
            class: KeyClass::Secondary,
        },
        KeyEntry::Modifier {
            key: KeyCode::META,
            width: 10,
            class: KeyClass::Secondary,
        },
        KeyEntry::Modifier {
            key: KeyCode::CTRL,
            width: 10,
            class: KeyClass::Secondary,
        },
    ],
];

pub fn build_layout<'a>(theme: KeyboardTheme, state: &KeyboardState) -> Element<'a, Message> {
    let keys_to_retain = vec![CAPSLOCK];
    let shift_keys = vec![KeyCode::SHIFT, CAPSLOCK];
    let layers = &[LAYER_0];
    let layer_index = 0;
    build_default_layout(
        theme,
        state,
        keys_to_retain,
        shift_keys,
        layers,
        layer_index,
    )
}
