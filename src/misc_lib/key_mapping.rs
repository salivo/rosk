#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyCode {
    pub bt_hid: u8,
    pub character: char,
    pub name: &'static str,
    pub shift_name: &'static str,
}

impl KeyCode {
    pub const A: KeyCode = KeyCode {
        bt_hid: 0x04,
        character: 'a',
        name: "a",
        shift_name: "A",
    };
    pub const B: KeyCode = KeyCode {
        bt_hid: 0x05,
        character: 'b',
        name: "b",
        shift_name: "B",
    };
    pub const C: KeyCode = KeyCode {
        bt_hid: 0x06,
        character: 'c',
        name: "c",
        shift_name: "C",
    };
    pub const D: KeyCode = KeyCode {
        bt_hid: 0x07,
        character: 'd',
        name: "d",
        shift_name: "D",
    };
    pub const E: KeyCode = KeyCode {
        bt_hid: 0x08,
        character: 'e',
        name: "e",
        shift_name: "E",
    };
    pub const F: KeyCode = KeyCode {
        bt_hid: 0x09,
        character: 'f',
        name: "f",
        shift_name: "F",
    };
    pub const G: KeyCode = KeyCode {
        bt_hid: 0x0A,
        character: 'g',
        name: "g",
        shift_name: "G",
    };
    pub const H: KeyCode = KeyCode {
        bt_hid: 0x0B,
        character: 'h',
        name: "h",
        shift_name: "H",
    };
    pub const I: KeyCode = KeyCode {
        bt_hid: 0x0C,
        character: 'i',
        name: "i",
        shift_name: "I",
    };
    pub const J: KeyCode = KeyCode {
        bt_hid: 0x0D,
        character: 'j',
        name: "j",
        shift_name: "J",
    };
    pub const K: KeyCode = KeyCode {
        bt_hid: 0x0E,
        character: 'k',
        name: "k",
        shift_name: "K",
    };
    pub const L: KeyCode = KeyCode {
        bt_hid: 0x0F,
        character: 'l',
        name: "l",
        shift_name: "L",
    };
    pub const M: KeyCode = KeyCode {
        bt_hid: 0x10,
        character: 'm',
        name: "m",
        shift_name: "M",
    };
    pub const N: KeyCode = KeyCode {
        bt_hid: 0x11,
        character: 'n',
        name: "n",
        shift_name: "N",
    };
    pub const O: KeyCode = KeyCode {
        bt_hid: 0x12,
        character: 'o',
        name: "o",
        shift_name: "O",
    };
    pub const P: KeyCode = KeyCode {
        bt_hid: 0x13,
        character: 'p',
        name: "p",
        shift_name: "P",
    };
    pub const Q: KeyCode = KeyCode {
        bt_hid: 0x14,
        character: 'q',
        name: "q",
        shift_name: "Q",
    };
    pub const R: KeyCode = KeyCode {
        bt_hid: 0x15,
        character: 'r',
        name: "r",
        shift_name: "R",
    };
    pub const S: KeyCode = KeyCode {
        bt_hid: 0x16,
        character: 's',
        name: "s",
        shift_name: "S",
    };
    pub const T: KeyCode = KeyCode {
        bt_hid: 0x17,
        character: 't',
        name: "t",
        shift_name: "T",
    };
    pub const U: KeyCode = KeyCode {
        bt_hid: 0x18,
        character: 'u',
        name: "u",
        shift_name: "U",
    };
    pub const V: KeyCode = KeyCode {
        bt_hid: 0x19,
        character: 'v',
        name: "v",
        shift_name: "V",
    };
    pub const W: KeyCode = KeyCode {
        bt_hid: 0x1A,
        character: 'w',
        name: "w",
        shift_name: "W",
    };
    pub const X: KeyCode = KeyCode {
        bt_hid: 0x1B,
        character: 'x',
        name: "x",
        shift_name: "X",
    };
    pub const Y: KeyCode = KeyCode {
        bt_hid: 0x1C,
        character: 'y',
        name: "y",
        shift_name: "Y",
    };
    pub const Z: KeyCode = KeyCode {
        bt_hid: 0x1D,
        character: 'z',
        name: "z",
        shift_name: "Z",
    };

    pub const KEY_1: KeyCode = KeyCode {
        bt_hid: 0x1E,
        character: '1',
        name: "1",
        shift_name: "!",
    };
    pub const KEY_2: KeyCode = KeyCode {
        bt_hid: 0x1F,
        character: '2',
        name: "2",
        shift_name: "@",
    };
    pub const KEY_3: KeyCode = KeyCode {
        bt_hid: 0x20,
        character: '3',
        name: "3",
        shift_name: "#",
    };
    pub const KEY_4: KeyCode = KeyCode {
        bt_hid: 0x21,
        character: '4',
        name: "4",
        shift_name: "$",
    };
    pub const KEY_5: KeyCode = KeyCode {
        bt_hid: 0x22,
        character: '5',
        name: "5",
        shift_name: "%",
    };
    pub const KEY_6: KeyCode = KeyCode {
        bt_hid: 0x23,
        character: '6',
        name: "6",
        shift_name: "^",
    };
    pub const KEY_7: KeyCode = KeyCode {
        bt_hid: 0x24,
        character: '7',
        name: "7",
        shift_name: "&",
    };
    pub const KEY_8: KeyCode = KeyCode {
        bt_hid: 0x25,
        character: '8',
        name: "8",
        shift_name: "*",
    };
    pub const KEY_9: KeyCode = KeyCode {
        bt_hid: 0x26,
        character: '9',
        name: "9",
        shift_name: "(",
    };
    pub const KEY_0: KeyCode = KeyCode {
        bt_hid: 0x27,
        character: '0',
        name: "0",
        shift_name: ")",
    };

    pub const RETURN: KeyCode = KeyCode {
        bt_hid: 0x28,
        character: '\n',
        name: "return",
        shift_name: "return",
    };
    pub const ESCAPE: KeyCode = KeyCode {
        bt_hid: 0x29,
        character: '\x1B',
        name: "esc",
        shift_name: "esc",
    };
    pub const DELETE: KeyCode = KeyCode {
        bt_hid: 0x4C,
        character: '\0',
        name: "del",
        shift_name: "del",
    };
    pub const BACKSPACE: KeyCode = KeyCode {
        bt_hid: 0x2A,
        character: '\x08',
        name: "backspace",
        shift_name: "backspace",
    };
    pub const TAB: KeyCode = KeyCode {
        bt_hid: 0x2B,
        character: '\t',
        name: "tab",
        shift_name: "tab",
    };
    pub const SPACE: KeyCode = KeyCode {
        bt_hid: 0x2C,
        character: ' ',
        name: "space",
        shift_name: "space",
    };
    pub const MINUS: KeyCode = KeyCode {
        bt_hid: 0x2D,
        character: '-',
        name: "-",
        shift_name: "_",
    };
    pub const EQUAL: KeyCode = KeyCode {
        bt_hid: 0x2E,
        character: '=',
        name: "=",
        shift_name: "+",
    };
    pub const LEFT_BRACKET: KeyCode = KeyCode {
        bt_hid: 0x2F,
        character: '[',
        name: "[",
        shift_name: "{",
    };
    pub const RIGHT_BRACKET: KeyCode = KeyCode {
        bt_hid: 0x30,
        character: ']',
        name: "]",
        shift_name: "}",
    };
    pub const BACKSLASH: KeyCode = KeyCode {
        bt_hid: 0x31,
        character: '\\',
        name: "\\",
        shift_name: "|",
    };
    pub const SEMICOLON: KeyCode = KeyCode {
        bt_hid: 0x33,
        character: ';',
        name: ";",
        shift_name: ":",
    };
    pub const QUOTE: KeyCode = KeyCode {
        bt_hid: 0x34,
        character: '\'',
        name: "'",
        shift_name: "\"",
    };
    pub const GRAVE: KeyCode = KeyCode {
        bt_hid: 0x35,
        character: '`',
        name: "`",
        shift_name: "~",
    };
    pub const COMMA: KeyCode = KeyCode {
        bt_hid: 0x36,
        character: ',',
        name: ",",
        shift_name: "<",
    };
    pub const DOT: KeyCode = KeyCode {
        bt_hid: 0x37,
        character: '.',
        name: ".",
        shift_name: ">",
    };
    pub const SLASH: KeyCode = KeyCode {
        bt_hid: 0x38,
        character: '/',
        name: "/",
        shift_name: "?",
    };

    pub const LEFT_CTRL: KeyCode = KeyCode {
        bt_hid: 0xE0,
        character: '\0',
        name: "ctrl",
        shift_name: "ctrl",
    };
    pub const LEFT_SHIFT: KeyCode = KeyCode {
        bt_hid: 0xE1,
        character: '\0',
        name: "shift",
        shift_name: "shift",
    };
    pub const LEFT_ALT: KeyCode = KeyCode {
        bt_hid: 0xE2,
        character: '\0',
        name: "alt",
        shift_name: "alt",
    };
    pub const LEFT_META: KeyCode = KeyCode {
        bt_hid: 0xE3,
        character: '\0',
        name: "meta",
        shift_name: "meta",
    };

    pub const CTRL: KeyCode = Self::LEFT_CTRL;
    pub const SHIFT: KeyCode = Self::LEFT_SHIFT;
    pub const ALT: KeyCode = Self::LEFT_ALT;
    pub const META: KeyCode = Self::LEFT_META;

    // Right-side modifiers
    pub const RIGHT_CTRL: KeyCode = KeyCode {
        bt_hid: 0xE4,
        character: '\0',
        name: "ctrl",
        shift_name: "ctrl",
    };
    pub const RIGHT_SHIFT: KeyCode = KeyCode {
        bt_hid: 0xE5,
        character: '\0',
        name: "shift",
        shift_name: "shift",
    };
    pub const RIGHT_ALT: KeyCode = KeyCode {
        bt_hid: 0xE6,
        character: '\0',
        name: "alt",
        shift_name: "alt",
    };
    pub const RIGHT_META: KeyCode = KeyCode {
        bt_hid: 0xE7,
        character: '\0',
        name: "meta",
        shift_name: "meta",
    };

    // Function keys (keyboard page 0x07, usage 0x3A–0x45)
    pub const F1: KeyCode = KeyCode {
        bt_hid: 0x3A,
        character: '\0',
        name: "F1",
        shift_name: "F1",
    };
    pub const F2: KeyCode = KeyCode {
        bt_hid: 0x3B,
        character: '\0',
        name: "F2",
        shift_name: "F2",
    };
    pub const F3: KeyCode = KeyCode {
        bt_hid: 0x3C,
        character: '\0',
        name: "F3",
        shift_name: "F3",
    };
    pub const F4: KeyCode = KeyCode {
        bt_hid: 0x3D,
        character: '\0',
        name: "F4",
        shift_name: "F4",
    };
    pub const F5: KeyCode = KeyCode {
        bt_hid: 0x3E,
        character: '\0',
        name: "F5",
        shift_name: "F5",
    };
    pub const F6: KeyCode = KeyCode {
        bt_hid: 0x3F,
        character: '\0',
        name: "F6",
        shift_name: "F6",
    };
    pub const F7: KeyCode = KeyCode {
        bt_hid: 0x40,
        character: '\0',
        name: "F7",
        shift_name: "F7",
    };
    pub const F8: KeyCode = KeyCode {
        bt_hid: 0x41,
        character: '\0',
        name: "F8",
        shift_name: "F8",
    };
    pub const F9: KeyCode = KeyCode {
        bt_hid: 0x42,
        character: '\0',
        name: "F9",
        shift_name: "F9",
    };
    pub const F10: KeyCode = KeyCode {
        bt_hid: 0x43,
        character: '\0',
        name: "F10",
        shift_name: "F10",
    };
    pub const F11: KeyCode = KeyCode {
        bt_hid: 0x44,
        character: '\0',
        name: "F11",
        shift_name: "F11",
    };
    pub const F12: KeyCode = KeyCode {
        bt_hid: 0x45,
        character: '\0',
        name: "F12",
        shift_name: "F12",
    };

    // Navigation keys (keyboard page 0x07)
    pub const INSERT: KeyCode = KeyCode {
        bt_hid: 0x49,
        character: '\0',
        name: "ins",
        shift_name: "ins",
    };
    pub const HOME: KeyCode = KeyCode {
        bt_hid: 0x4A,
        character: '\0',
        name: "home",
        shift_name: "home",
    };
    pub const PAGE_UP: KeyCode = KeyCode {
        bt_hid: 0x4B,
        character: '\0',
        name: "pg up",
        shift_name: "pg up",
    };
    pub const PG_UP: KeyCode = Self::PAGE_UP;
    pub const DEL_FWD: KeyCode = KeyCode {
        bt_hid: 0x4C,
        character: '\0',
        name: "del",
        shift_name: "del",
    };
    pub const END: KeyCode = KeyCode {
        bt_hid: 0x4D,
        character: '\0',
        name: "end",
        shift_name: "end",
    };
    pub const PAGE_DOWN: KeyCode = KeyCode {
        bt_hid: 0x4E,
        character: '\0',
        name: "pg dn",
        shift_name: "pg dn",
    };
    pub const PG_DOWN: KeyCode = Self::PAGE_DOWN;

    // Arrow keys (keyboard page 0x07)
    pub const ARROW_RIGHT: KeyCode = KeyCode {
        bt_hid: 0x4F,
        character: '\0',
        name: "→",
        shift_name: "→",
    };
    pub const ARROW_LEFT: KeyCode = KeyCode {
        bt_hid: 0x50,
        character: '\0',
        name: "←",
        shift_name: "←",
    };
    pub const ARROW_DOWN: KeyCode = KeyCode {
        bt_hid: 0x51,
        character: '\0',
        name: "↓",
        shift_name: "↓",
    };
    pub const ARROW_UP: KeyCode = KeyCode {
        bt_hid: 0x52,
        character: '\0',
        name: "↑",
        shift_name: "↑",
    };

    // Media / Consumer Control keys (HID consumer page 0x0C)
    pub const MEDIA_PLAY_PAUSE: KeyCode = KeyCode {
        bt_hid: 0xCD,
        character: '\0',
        name: "⏯",
        shift_name: "⏯",
    };
    pub const MEDIA_NEXT: KeyCode = KeyCode {
        bt_hid: 0xB5,
        character: '\0',
        name: "⏭",
        shift_name: "⏭",
    };
    pub const MEDIA_PREV: KeyCode = KeyCode {
        bt_hid: 0xB6,
        character: '\0',
        name: "⏮",
        shift_name: "⏮",
    };
    pub const MEDIA_STOP: KeyCode = KeyCode {
        bt_hid: 0xB7,
        character: '\0',
        name: "⏹",
        shift_name: "⏹",
    };
    pub const MEDIA_MUTE: KeyCode = KeyCode {
        bt_hid: 0xE2,
        character: '\0',
        name: "🔇",
        shift_name: "🔇",
    };
    pub const MEDIA_VOL_UP: KeyCode = KeyCode {
        bt_hid: 0xE9,
        character: '\0',
        name: "🔊",
        shift_name: "🔊",
    };
    pub const MEDIA_VOL_DOWN: KeyCode = KeyCode {
        bt_hid: 0xEA,
        character: '\0',
        name: "🔉",
        shift_name: "🔉",
    };
}
