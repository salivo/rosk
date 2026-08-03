use iced::{
    Background, Border, Element, Length,
    widget::{column, row, space, text},
};

use crate::{
    KeyboardState, Message,
    misc_lib::key_mapping::KeyCode,
    themes::{KeyGeometry, KeyStateColors, KeyboardTheme},
    widgets::key_button::KeyButton,
};

macro_rules! define_layouts {
    ($($name:ident),* $(,)?) => {
        $(pub mod $name;)*
        pub fn available_layouts() -> &'static [&'static str] {
            &[$(stringify!($name)),*]
        }
        pub fn get_layout(name: &str) -> Option<fn(crate::themes::KeyboardTheme, &crate::KeyboardState) -> iced::Element<'static, crate::Message>> {
            match name {
                $(stringify!($name) => Some($name::build_layout),)*
                _ => None,
            }
        }
    };
}

define_layouts!(qwerty, split_terminal);

pub fn style_key(
    status: crate::widgets::key_button::Status,
    key_palette: &KeyStateColors,
    geometry: &KeyGeometry,
) -> crate::widgets::key_button::Style {
    let bg = match status {
        crate::widgets::key_button::Status::Active => key_palette.background,
        crate::widgets::key_button::Status::Hovered => key_palette.hovered_background,
        crate::widgets::key_button::Status::Toggled => key_palette.toggled_background,
        crate::widgets::key_button::Status::Pressed => key_palette.pressed_background,
        crate::widgets::key_button::Status::Disabled => key_palette.background.scale_alpha(0.5),
    };
    crate::widgets::key_button::Style {
        background: Some(Background::Color(bg)),
        text_color: key_palette.text_color,
        border: Border {
            radius: geometry.border_radius.into(),
            width: geometry.border_width,
            color: key_palette.border_color,
        },
        ..crate::widgets::key_button::Style::default()
    }
}

#[derive(Clone, Copy)]
pub enum KeyEntry {
    Standard {
        key: KeyCode,
        width: u16,
        class: KeyClass,
    },

    Modifier {
        key: KeyCode,
        width: u16,
        class: KeyClass,
    },

    LayerSwitch {
        target_layer: u8,
        label: &'static str,
        width: u16,
        class: KeyClass,
    },

    Spacer {
        width: u16,
    },
}
#[derive(Clone, Copy)]
pub enum KeyClass {
    Primary,
    Secondary,
    Accent,
}

pub fn build_default_layout<'a>(
    theme: KeyboardTheme,
    state: &KeyboardState,
    keys_to_retain: Vec<KeyCode>,
    shift_keys: Vec<KeyCode>,
    layers: &'static [&'static [&'static [KeyEntry]]],
    layer_index: usize,
) -> Element<'a, Message> {
    let is_shifted = shift_keys.iter().any(|key| state.active_keys.contains(key));
    let mut column_elements = Vec::new();
    for row_data in layers[layer_index] {
        // TODO: do it right
        let mut row_elements = Vec::new();
        for key_def in *row_data {
            match key_def {
                KeyEntry::Standard { key, width, class } => {
                    let label = if is_shifted { key.shift_name } else { key.name };
                    let button =
                        KeyButton::new(text(label).size(theme.geometry.key.font_size).center())
                            .width(Length::FillPortion(*width))
                            .height(Length::Fill)
                            .on_press(Message::KeyPressed(*key))
                            .on_release(Message::Batch(vec![
                                Message::KeyReleased(*key),
                                Message::RetainKeys(keys_to_retain.clone()),
                            ]))
                            .style(move |t, s| {
                                let palette = theme.get_palette(t);
                                let key_colors = match class {
                                    KeyClass::Primary => &palette.key.primary,
                                    KeyClass::Secondary => &palette.key.secondary,
                                    KeyClass::Accent => &palette.key.accent,
                                };
                                style_key(s, key_colors, &theme.geometry.key)
                            });
                    row_elements.push(button.into());
                }
                KeyEntry::Modifier { key, width, class } => {
                    let label = if state.active_keys.contains(&KeyCode::SHIFT) {
                        key.shift_name
                    } else {
                        key.name
                    };
                    let button =
                        KeyButton::new(text(label).size(theme.geometry.key.font_size).center())
                            .width(Length::FillPortion(*width))
                            .height(Length::Fill)
                            .on_press(Message::ToggleKey(*key))
                            .style(move |t, s| {
                                let palette = theme.get_palette(t);
                                let key_colors = match class {
                                    KeyClass::Primary => &palette.key.primary,
                                    KeyClass::Secondary => &palette.key.secondary,
                                    KeyClass::Accent => &palette.key.accent,
                                };
                                style_key(s, key_colors, &theme.geometry.key)
                            })
                            .set_toggled(state.active_keys.contains(key));
                    row_elements.push(button.into());
                }
                KeyEntry::Spacer { width } => {
                    row_elements.push(space().width(Length::FillPortion(*width)).into());
                }
                _ => {}
            }
        }
        let row_widget = row(row_elements)
            .spacing(theme.geometry.spacing)
            .height(Length::Fill);

        column_elements.push(row_widget.into());
    }
    column(column_elements)
        .spacing(theme.geometry.spacing)
        .height(Length::Fill)
        .into()
}
