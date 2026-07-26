#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyCode {
    pub bt_hid: u8,
    pub character: char,
    pub name: &'static str,
}

impl KeyCode {
    pub const A: KeyCode = KeyCode {
        bt_hid: 0x04,
        character: 'a',
        name: "a",
    };
    pub const B: KeyCode = KeyCode {
        bt_hid: 0x05,
        character: 'b',
        name: "b",
    };
    pub const C: KeyCode = KeyCode {
        bt_hid: 0x06,
        character: 'c',
        name: "c",
    };
    pub const D: KeyCode = KeyCode {
        bt_hid: 0x07,
        character: 'd',
        name: "d",
    };
    pub const E: KeyCode = KeyCode {
        bt_hid: 0x08,
        character: 'e',
        name: "e",
    };
    pub const F: KeyCode = KeyCode {
        bt_hid: 0x09,
        character: 'f',
        name: "f",
    };
    pub const G: KeyCode = KeyCode {
        bt_hid: 0x0A,
        character: 'g',
        name: "g",
    };
    pub const H: KeyCode = KeyCode {
        bt_hid: 0x0B,
        character: 'h',
        name: "h",
    };
    pub const I: KeyCode = KeyCode {
        bt_hid: 0x0C,
        character: 'i',
        name: "i",
    };
    pub const J: KeyCode = KeyCode {
        bt_hid: 0x0D,
        character: 'j',
        name: "j",
    };
    pub const K: KeyCode = KeyCode {
        bt_hid: 0x0E,
        character: 'k',
        name: "k",
    };
    pub const L: KeyCode = KeyCode {
        bt_hid: 0x0F,
        character: 'l',
        name: "l",
    };
    pub const M: KeyCode = KeyCode {
        bt_hid: 0x10,
        character: 'm',
        name: "m",
    };
    pub const N: KeyCode = KeyCode {
        bt_hid: 0x11,
        character: 'n',
        name: "n",
    };
    pub const O: KeyCode = KeyCode {
        bt_hid: 0x12,
        character: 'o',
        name: "o",
    };
    pub const P: KeyCode = KeyCode {
        bt_hid: 0x13,
        character: 'p',
        name: "p",
    };
    pub const Q: KeyCode = KeyCode {
        bt_hid: 0x14,
        character: 'q',
        name: "q",
    };
    pub const R: KeyCode = KeyCode {
        bt_hid: 0x15,
        character: 'r',
        name: "r",
    };
    pub const S: KeyCode = KeyCode {
        bt_hid: 0x16,
        character: 's',
        name: "s",
    };
    pub const T: KeyCode = KeyCode {
        bt_hid: 0x17,
        character: 't',
        name: "t",
    };
    pub const U: KeyCode = KeyCode {
        bt_hid: 0x18,
        character: 'u',
        name: "u",
    };
    pub const V: KeyCode = KeyCode {
        bt_hid: 0x19,
        character: 'v',
        name: "v",
    };
    pub const W: KeyCode = KeyCode {
        bt_hid: 0x1A,
        character: 'w',
        name: "w",
    };
    pub const X: KeyCode = KeyCode {
        bt_hid: 0x1B,
        character: 'x',
        name: "x",
    };
    pub const Y: KeyCode = KeyCode {
        bt_hid: 0x1C,
        character: 'y',
        name: "y",
    };
    pub const Z: KeyCode = KeyCode {
        bt_hid: 0x1D,
        character: 'z',
        name: "z",
    };

    pub const KEY_1: KeyCode = KeyCode {
        bt_hid: 0x1E,
        character: '1',
        name: "1",
    };
    pub const KEY_2: KeyCode = KeyCode {
        bt_hid: 0x1F,
        character: '2',
        name: "2",
    };
    pub const KEY_3: KeyCode = KeyCode {
        bt_hid: 0x20,
        character: '3',
        name: "3",
    };
    pub const KEY_4: KeyCode = KeyCode {
        bt_hid: 0x21,
        character: '4',
        name: "4",
    };
    pub const KEY_5: KeyCode = KeyCode {
        bt_hid: 0x22,
        character: '5',
        name: "5",
    };
    pub const KEY_6: KeyCode = KeyCode {
        bt_hid: 0x23,
        character: '6',
        name: "6",
    };
    pub const KEY_7: KeyCode = KeyCode {
        bt_hid: 0x24,
        character: '7',
        name: "7",
    };
    pub const KEY_8: KeyCode = KeyCode {
        bt_hid: 0x25,
        character: '8',
        name: "8",
    };
    pub const KEY_9: KeyCode = KeyCode {
        bt_hid: 0x26,
        character: '9',
        name: "9",
    };
    pub const KEY_0: KeyCode = KeyCode {
        bt_hid: 0x27,
        character: '0',
        name: "0",
    };

    pub const RETURN: KeyCode = KeyCode {
        bt_hid: 0x28,
        character: '\n',
        name: "return",
    };
    pub const ESCAPE: KeyCode = KeyCode {
        bt_hid: 0x29,
        character: '\x1B',
        name: "escape",
    };
    pub const DELETE: KeyCode = KeyCode {
        bt_hid: 0x2A,
        character: '\x08',
        name: "delete",
    };
    pub const BACKSPACE: KeyCode = Self::DELETE;
    pub const TAB: KeyCode = KeyCode {
        bt_hid: 0x2B,
        character: '\t',
        name: "tab",
    };
    pub const SPACE: KeyCode = KeyCode {
        bt_hid: 0x2C,
        character: ' ',
        name: "space",
    };
    pub const MINUS: KeyCode = KeyCode {
        bt_hid: 0x2D,
        character: '-',
        name: "-",
    };
    pub const EQUAL: KeyCode = KeyCode {
        bt_hid: 0x2E,
        character: '=',
        name: "=",
    };
    pub const LEFT_BRACKET: KeyCode = KeyCode {
        bt_hid: 0x2F,
        character: '[',
        name: "[",
    };
    pub const RIGHT_BRACKET: KeyCode = KeyCode {
        bt_hid: 0x30,
        character: ']',
        name: "]",
    };
    pub const BACKSLASH: KeyCode = KeyCode {
        bt_hid: 0x31,
        character: '\\',
        name: "\\",
    };
    pub const SEMICOLON: KeyCode = KeyCode {
        bt_hid: 0x33,
        character: ';',
        name: ";",
    };
    pub const QUOTE: KeyCode = KeyCode {
        bt_hid: 0x34,
        character: '\'',
        name: "'",
    };
    pub const GRAVE: KeyCode = KeyCode {
        bt_hid: 0x35,
        character: '`',
        name: "`",
    };
    pub const COMMA: KeyCode = KeyCode {
        bt_hid: 0x36,
        character: ',',
        name: ",",
    };
    pub const DOT: KeyCode = KeyCode {
        bt_hid: 0x37,
        character: '.',
        name: ".",
    };
    pub const SLASH: KeyCode = KeyCode {
        bt_hid: 0x38,
        character: '/',
        name: "/",
    };

    pub const LEFT_CTRL: KeyCode = KeyCode {
        bt_hid: 0xE0,
        character: '\0',
        name: "ctrl",
    };
    pub const LEFT_SHIFT: KeyCode = KeyCode {
        bt_hid: 0xE1,
        character: '\0',
        name: "shift",
    };
    pub const LEFT_ALT: KeyCode = KeyCode {
        bt_hid: 0xE2,
        character: '\0',
        name: "alt",
    };
    pub const LEFT_GUI: KeyCode = KeyCode {
        bt_hid: 0xE3,
        character: '\0',
        name: "gui",
    };

    pub const CTRL: KeyCode = Self::LEFT_CTRL;
    pub const SHIFT: KeyCode = Self::LEFT_SHIFT;
    pub const ALT: KeyCode = Self::LEFT_ALT;
    pub const GUI: KeyCode = Self::LEFT_GUI;
}
