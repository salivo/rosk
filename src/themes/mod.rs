use iced::{Color, Theme};

#[derive(Clone, Copy)]
pub struct KeyGeometry {
    pub border_radius: f32,
    pub border_width: f32,
    pub font_size: f32,
}

#[derive(Clone, Copy)]
pub struct KeyboardGeometry {
    pub padding: f32,
    pub spacing: f32,
    pub key: KeyGeometry,
}
#[derive(Clone, Copy)]
pub struct KeyStateColors {
    pub background: Color,
    pub text_color: Color,
    pub border_color: Color,
    pub hovered_background: Color,
    pub pressed_background: Color,
    pub toggled_background: Color,
}

#[derive(Clone, Copy)]
pub struct KeyPalette {
    pub primary: KeyStateColors,
    pub secondary: KeyStateColors,
    pub accent: KeyStateColors,
}

#[derive(Clone, Copy)]
pub struct KeyboardPalette {
    pub background: Color,
    pub key: KeyPalette,
}

#[derive(Clone, Copy)]
pub struct KeyboardTheme {
    pub dark: KeyboardPalette,
    pub light: KeyboardPalette,
    pub geometry: KeyboardGeometry,
}

impl KeyboardTheme {
    pub fn get_palette(self, _theme: &Theme) -> KeyboardPalette {
        match _theme {
            iced::Theme::Light => self.light,
            _ => self.dark,
        }
    }
}

macro_rules! define_themes {
    ($($name:ident),* $(,)?) => {
        $(pub mod $name;)*
        pub fn available_themes() -> &'static [&'static str] {
            &[$(stringify!($name)),*]
        }
        pub fn get_theme(name: &str) -> Option<KeyboardTheme> {
            match name {
                $(stringify!($name) => Some($name::new()),)*
                _ => None,
            }
        }
    };
}

define_themes!(default, terminal_punk);
