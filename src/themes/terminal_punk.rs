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
        padding: 8.0,
        spacing: 5.0,
        key: KeyGeometry {
            border_radius: 2.0,
            border_width: 1.5,
            font_size: 26.0,
        },
    }
}

pub fn dark() -> KeyboardPalette {
    KeyboardPalette {
        background: Color::from_rgb(0.0, 0.0, 0.0),
        key: KeyPalette {
            primary: KeyStateColors {
                background: Color::from_rgb(0.02, 0.04, 0.05),
                text_color: Color::from_rgb(0.10, 1.0, 0.95),
                border_color: Color::from_rgb(0.10, 0.40, 0.45),
                hovered_background: Color::from_rgb(0.08, 0.18, 0.22),
                pressed_background: Color::from_rgb(0.20, 0.80, 0.80),
                toggled_background: Color::from_rgb(0.10, 0.60, 0.65),
            },
            secondary: KeyStateColors {
                background: Color::from_rgb(0.05, 0.02, 0.04),
                text_color: Color::from_rgb(1.0, 0.20, 0.65),
                border_color: Color::from_rgb(0.50, 0.10, 0.35),
                hovered_background: Color::from_rgb(0.20, 0.08, 0.15),
                pressed_background: Color::from_rgb(0.80, 0.15, 0.50),
                toggled_background: Color::from_rgb(0.60, 0.10, 0.40),
            },
            accent: KeyStateColors {
                background: Color::from_rgb(0.05, 0.04, 0.01),
                text_color: Color::from_rgb(1.0, 0.85, 0.10),
                border_color: Color::from_rgb(0.60, 0.50, 0.10),
                hovered_background: Color::from_rgb(0.20, 0.17, 0.05),
                pressed_background: Color::from_rgb(0.90, 0.75, 0.10),
                toggled_background: Color::from_rgb(0.70, 0.60, 0.10),
            },
        },
    }
}

pub fn light() -> KeyboardPalette {
    KeyboardPalette {
        background: Color::from_rgb(0.90, 0.92, 0.94),
        key: KeyPalette {
            primary: KeyStateColors {
                background: Color::from_rgb(0.97, 0.99, 1.0),
                text_color: Color::from_rgb(0.0, 0.45, 0.50),
                border_color: Color::from_rgb(0.20, 0.75, 0.80),
                hovered_background: Color::from_rgb(0.85, 0.95, 1.0),
                pressed_background: Color::from_rgb(0.60, 0.85, 0.95),
                toggled_background: Color::from_rgb(0.40, 0.75, 0.85),
            },
            secondary: KeyStateColors {
                background: Color::from_rgb(1.0, 0.95, 0.97),
                text_color: Color::from_rgb(0.70, 0.0, 0.35),
                border_color: Color::from_rgb(0.90, 0.30, 0.50),
                hovered_background: Color::from_rgb(1.0, 0.85, 0.90),
                pressed_background: Color::from_rgb(1.0, 0.60, 0.75),
                toggled_background: Color::from_rgb(0.90, 0.40, 0.60),
            },
            accent: KeyStateColors {
                background: Color::from_rgb(1.0, 0.98, 0.90),
                text_color: Color::from_rgb(0.65, 0.50, 0.0),
                border_color: Color::from_rgb(0.85, 0.70, 0.10),
                hovered_background: Color::from_rgb(1.0, 0.95, 0.75),
                pressed_background: Color::from_rgb(1.0, 0.85, 0.40),
                toggled_background: Color::from_rgb(0.95, 0.75, 0.20),
            },
        },
    }
}
