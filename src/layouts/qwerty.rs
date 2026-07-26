use crate::Message;
use crate::misc_lib::key_mapping::KeyCode;
use crate::themes::KeyboardTheme;
use crate::widgets::key_button::KeyButton;
use iced::widget::{column, row, text};
use iced::{Element, Length};

pub fn build_layout<'a>(theme: KeyboardTheme) -> Element<'a, Message> {
    macro_rules! key {
        ($key_code:expr, $width:expr, $class:ident) => {
            KeyButton::new(text($key_code.name).center())
                .width(Length::FillPortion($width))
                .height(Length::Fill)
                .on_press(Message::KeyPressed($key_code))
                .on_release(Message::KeyReleased($key_code))
                .style(move |t, s| (theme.key).$class(t, s))
        };
        ($key_code:expr, $width:expr) => {
            key!($key_code, $width, primary_style)
        };

        ($key_code:expr) => {
            key!($key_code:expr, 10)
        };
    }

    let row_1 = row![
        key!(KeyCode::GRAVE, 10),
        key!(KeyCode::KEY_1, 10),
        key!(KeyCode::KEY_2, 10),
        key!(KeyCode::KEY_3, 10),
        key!(KeyCode::KEY_4, 10),
        key!(KeyCode::KEY_5, 10),
        key!(KeyCode::KEY_6, 10),
        key!(KeyCode::KEY_7, 10),
        key!(KeyCode::KEY_8, 10),
        key!(KeyCode::KEY_9, 10),
        key!(KeyCode::KEY_0, 10),
        key!(KeyCode::MINUS, 10),
        key!(KeyCode::EQUAL, 10),
        key!(KeyCode::BACKSPACE, 20, secondary_style),
    ]
    .spacing(5)
    .height(Length::Fill);

    let row_2 = row![
        key!(KeyCode::TAB, 15, secondary_style),
        key!(KeyCode::Q, 10),
        key!(KeyCode::W, 10),
        key!(KeyCode::E, 10),
        key!(KeyCode::R, 10),
        key!(KeyCode::T, 10),
        key!(KeyCode::Y, 10),
        key!(KeyCode::U, 10),
        key!(KeyCode::I, 10),
        key!(KeyCode::O, 10),
        key!(KeyCode::P, 10),
        key!(KeyCode::LEFT_BRACKET, 10),
        key!(KeyCode::RIGHT_BRACKET, 10),
        key!(KeyCode::BACKSLASH, 15, secondary_style),
    ]
    .spacing(5)
    .height(Length::Fill);

    let row_3 = row![
        key!(KeyCode::CTRL, 18, secondary_style), // No caps yet, map to ctrl or ignore
        key!(KeyCode::A, 10),
        key!(KeyCode::S, 10),
        key!(KeyCode::D, 10),
        key!(KeyCode::F, 10),
        key!(KeyCode::G, 10),
        key!(KeyCode::H, 10),
        key!(KeyCode::J, 10),
        key!(KeyCode::K, 10),
        key!(KeyCode::L, 10),
        key!(KeyCode::SEMICOLON, 10),
        key!(KeyCode::QUOTE, 10),
        key!(KeyCode::RETURN, 22, secondary_style),
    ]
    .spacing(5)
    .height(Length::Fill);

    let row_4 = row![
        key!(KeyCode::SHIFT, 22, secondary_style),
        key!(KeyCode::Z, 10),
        key!(KeyCode::X, 10),
        key!(KeyCode::C, 10),
        key!(KeyCode::V, 10),
        key!(KeyCode::B, 10),
        key!(KeyCode::N, 10),
        key!(KeyCode::M, 10),
        key!(KeyCode::COMMA, 10),
        key!(KeyCode::DOT, 10),
        key!(KeyCode::SLASH, 10),
        key!(KeyCode::SHIFT, 28, secondary_style),
    ]
    .spacing(5)
    .height(Length::Fill);

    let row_5 = row![
        key!(KeyCode::CTRL, 10, secondary_style),
        key!(KeyCode::GUI, 10, secondary_style),
        key!(KeyCode::ALT, 10, secondary_style),
        key!(KeyCode::SPACE, 64),
        key!(KeyCode::ALT, 10, secondary_style),
        key!(KeyCode::GUI, 10, secondary_style),
        key!(KeyCode::CTRL, 10, secondary_style),
    ]
    .spacing(5)
    .height(Length::Fill);

    column![row_1, row_2, row_3, row_4, row_5]
        .spacing(5)
        .height(Length::Fill)
        .into()
}
