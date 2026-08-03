use crate::layouts::{KeyClass, KeyEntry, build_default_layout};
use crate::misc_lib::key_mapping::KeyCode;
use crate::themes::KeyboardTheme;
use crate::{KeyboardState, Message};
use iced::Element;

const CAPSLOCK: KeyCode = KeyCode {
    bt_hid: KeyCode::SHIFT.bt_hid,
    character: KeyCode::SHIFT.character,
    name: "⇧",
    shift_name: "⇧",
};

const BACKSPACE: KeyCode = KeyCode {
    bt_hid: KeyCode::BACKSPACE.bt_hid,
    character: KeyCode::BACKSPACE.character,
    name: "⌫",
    shift_name: "⌫",
};

const TAB: KeyCode = KeyCode {
    bt_hid: KeyCode::TAB.bt_hid,
    character: KeyCode::TAB.character,
    name: "⇥",
    shift_name: "⇥",
};

const LAYER_0: &[&[KeyEntry]] = &[
    &[
        KeyEntry::Standard {
            key: KeyCode::ESCAPE,
            width: 12,
            class: KeyClass::Accent,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_1,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_2,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_3,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_4,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_5,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Spacer { width: 66 },
        KeyEntry::Standard {
            key: KeyCode::KEY_6,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_7,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_8,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_9,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::KEY_0,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::MINUS,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::EQUAL,
            width: 12,
            class: KeyClass::Primary,
        },
    ],
    &[
        KeyEntry::Standard {
            key: TAB,
            width: 15,
            class: KeyClass::Secondary,
        },
        KeyEntry::Standard {
            key: KeyCode::Q,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::W,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::E,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::R,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::T,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Spacer { width: 59 },
        KeyEntry::Standard {
            key: KeyCode::Y,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::U,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::I,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::O,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::P,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: BACKSPACE,
            width: 20,
            class: KeyClass::Secondary,
        },
        KeyEntry::Standard {
            key: KeyCode::DELETE,
            width: 12,
            class: KeyClass::Secondary,
        },
    ],
    &[
        KeyEntry::Modifier {
            key: CAPSLOCK,
            width: 15,
            class: KeyClass::Secondary,
        },
        KeyEntry::Standard {
            key: KeyCode::A,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::S,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::D,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::F,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::G,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Spacer { width: 59 },
        KeyEntry::Standard {
            key: KeyCode::H,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::J,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::K,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::L,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::SEMICOLON,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::RETURN,
            width: 32,
            class: KeyClass::Accent,
        },
    ],
    &[
        KeyEntry::Modifier {
            key: KeyCode::SHIFT,
            width: 15,
            class: KeyClass::Secondary,
        },
        KeyEntry::Standard {
            key: KeyCode::Z,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::X,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::C,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::V,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::GRAVE,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Spacer { width: 54 },
        KeyEntry::Standard {
            key: KeyCode::PAGE_UP,
            width: 12,
            class: KeyClass::Secondary,
        },
        KeyEntry::Standard {
            key: KeyCode::B,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::N,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::M,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::COMMA,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::DOT,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::ARROW_UP,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::SLASH,
            width: 12,
            class: KeyClass::Secondary,
        },
    ],
    &[
        KeyEntry::Modifier {
            key: KeyCode::CTRL,
            width: 15,
            class: KeyClass::Secondary,
        },
        KeyEntry::Modifier {
            key: KeyCode::META,
            width: 15,
            class: KeyClass::Secondary,
        },
        KeyEntry::Modifier {
            key: KeyCode::ALT,
            width: 15,
            class: KeyClass::Secondary,
        },
        KeyEntry::Standard {
            key: KeyCode::HOME,
            width: 12,
            class: KeyClass::Secondary,
        },
        KeyEntry::Standard {
            key: KeyCode::END,
            width: 12,
            class: KeyClass::Secondary,
        },
        KeyEntry::Spacer { width: 58 },
        KeyEntry::Standard {
            key: KeyCode::PAGE_DOWN,
            width: 12,
            class: KeyClass::Secondary,
        },
        KeyEntry::Standard {
            key: KeyCode::SPACE,
            width: 52,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::ARROW_LEFT,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::ARROW_DOWN,
            width: 12,
            class: KeyClass::Primary,
        },
        KeyEntry::Standard {
            key: KeyCode::ARROW_RIGHT,
            width: 12,
            class: KeyClass::Primary,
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
