use crate::widgets::key_button::{Status, Style};
use iced::{Background, Border, Color, Theme};

pub mod default;

#[derive(Clone, Copy)]
pub struct KeyboardTheme {
    pub background: Color,
    pub padding: f32,
    pub spacing: f32,

    pub key: KeyTheme,
}
#[derive(Clone, Copy)]
pub struct KeyTheme {
    pub primary: KeyStateColors,
    pub secondary: KeyStateColors,
    pub border_radius: f32,
    pub border_width: f32,
    // pub shadow: ShadowStyle,
    pub font_size: f32,
}
#[derive(Clone, Copy)]
pub struct KeyStateColors {
    pub background: Color,
    pub text_color: Color,
    pub border_color: Color,
    pub hovered_background: Color,
    pub pressed_background: Color,
}

impl KeyTheme {
    pub fn primary_style(&self, _theme: &Theme, status: Status) -> Style {
        let ks = &self.primary;
        let bg = match status {
            Status::Active => ks.background,
            Status::Hovered => ks.hovered_background,
            Status::Pressed => ks.pressed_background,
            Status::Disabled => ks.background.scale_alpha(0.5),
        };
        Style {
            background: Some(Background::Color(bg)),
            text_color: ks.text_color,
            border: Border {
                radius: self.border_radius.into(),
                width: self.border_width,
                color: ks.border_color,
            },
            ..Style::default()
        }
    }
    pub fn secondary_style(&self, _theme: &Theme, status: Status) -> Style {
        let ks = &self.secondary;
        let bg = match status {
            Status::Active => ks.background,
            Status::Hovered => ks.hovered_background,
            Status::Pressed => ks.pressed_background,
            Status::Disabled => ks.background.scale_alpha(0.5),
        };
        Style {
            background: Some(Background::Color(bg)),
            text_color: ks.text_color,
            border: Border {
                radius: self.border_radius.into(),
                width: self.border_width,
                color: ks.border_color,
            },
            ..Style::default()
        }
    }
}
