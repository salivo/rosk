use iced::Color;

use crate::themes::{KeyStateColors, KeyTheme, KeyboardTheme};

pub fn theme() -> KeyboardTheme {
    KeyboardTheme {
        background: Color::from_rgb(0.1, 0.1, 0.15),
        padding: 16.0,
        spacing: 8.0,
        key: KeyTheme {
            primary: KeyStateColors {
                background: Color::from_rgb(0.2, 0.2, 0.25),
                text_color: Color::WHITE,
                border_color: Color::from_rgb(0.3, 0.3, 0.35),
                hovered_background: Color::from_rgb(0.3, 0.3, 0.35),
                pressed_background: Color::from_rgb(0.15, 0.15, 0.2),
            },
            secondary: KeyStateColors {
                background: Color::from_rgb(0.4, 0.4, 0.45),
                text_color: Color::WHITE,
                border_color: Color::from_rgb(0.3, 0.3, 0.35),
                hovered_background: Color::from_rgb(0.3, 0.3, 0.35),
                pressed_background: Color::from_rgb(0.15, 0.15, 0.2),
            },
            border_radius: 8.0,
            border_width: 1.0,
            font_size: 16.0,
        },
    }
}
