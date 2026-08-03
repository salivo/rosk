use crate::themes::{
    KeyGeometry, KeyPalette, KeyStateColors, KeyboardGeometry, KeyboardPalette, KeyboardTheme,
};
use iced::Color;

pub fn new() -> KeyboardTheme {
    KeyboardTheme {
        dark: dark(),
        light: light(),
        geometry: geometry(),
    }
}

pub fn geometry() -> KeyboardGeometry {
    KeyboardGeometry {
        padding: 4.0,
        spacing: 4.0,
        key: KeyGeometry {
            border_radius: 6.0,
            border_width: 1.5,
            font_size: 28.0,
        },
    }
}

pub fn dark() -> KeyboardPalette {
    KeyboardPalette {
        background: Color::from_rgb(0.05, 0.05, 0.07),
        key: KeyPalette {
            primary: KeyStateColors {
                background: Color::from_rgb(0.22, 0.22, 0.24),
                text_color: Color::WHITE,
                border_color: Color::from_rgb(0.15, 0.15, 0.17),
                hovered_background: Color::from_rgb(0.28, 0.28, 0.30),
                pressed_background: Color::from_rgb(0.18, 0.18, 0.20),
                toggled_background: Color::from_rgb(0.35, 0.35, 0.37),
            },
            secondary: KeyStateColors {
                background: Color::from_rgb(0.14, 0.14, 0.16),
                text_color: Color::WHITE,
                border_color: Color::from_rgb(0.10, 0.10, 0.12),
                hovered_background: Color::from_rgb(0.20, 0.20, 0.22),
                pressed_background: Color::from_rgb(0.10, 0.10, 0.12),
                toggled_background: Color::from_rgb(0.25, 0.25, 0.27),
            },
            accent: KeyStateColors {
                background: Color::from_rgb(0.12, 0.40, 0.85),
                text_color: Color::WHITE,
                border_color: Color::from_rgb(0.10, 0.35, 0.75),
                hovered_background: Color::from_rgb(0.16, 0.45, 0.90),
                pressed_background: Color::from_rgb(0.08, 0.30, 0.70),
                toggled_background: Color::from_rgb(0.25, 0.55, 1.0),
            },
        },
    }
}

pub fn light() -> KeyboardPalette {
    KeyboardPalette {
        background: Color::from_rgb(0.85, 0.85, 0.87),
        key: KeyPalette {
            primary: KeyStateColors {
                background: Color::WHITE,
                text_color: Color::BLACK,
                border_color: Color::from_rgb(0.75, 0.75, 0.77),
                hovered_background: Color::from_rgb(0.95, 0.95, 0.95),
                pressed_background: Color::from_rgb(0.90, 0.90, 0.90),
                toggled_background: Color::from_rgb(0.80, 0.80, 0.82),
            },
            secondary: KeyStateColors {
                background: Color::from_rgb(0.90, 0.90, 0.92),
                text_color: Color::BLACK,
                border_color: Color::from_rgb(0.70, 0.70, 0.72),
                hovered_background: Color::from_rgb(0.85, 0.85, 0.87),
                pressed_background: Color::from_rgb(0.80, 0.80, 0.82),
                toggled_background: Color::from_rgb(0.72, 0.72, 0.75),
            },
            accent: KeyStateColors {
                background: Color::from_rgb(0.32, 0.50, 0.76),
                text_color: Color::WHITE,
                border_color: Color::from_rgb(0.22, 0.40, 0.66),
                hovered_background: Color::from_rgb(0.26, 0.44, 0.70),
                pressed_background: Color::from_rgb(0.22, 0.40, 0.66),
                toggled_background: Color::from_rgb(0.18, 0.35, 0.60),
            },
        },
    }
}
