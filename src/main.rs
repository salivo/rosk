mod backend;
mod layouts;
mod misc_lib;
mod themes;
mod widgets;

use std::collections::HashSet;

use clap::Parser;
use iced::widget::container;
use iced::{Background, Element, Length, Task};
use iced_layershell::application;
use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer};
use iced_layershell::settings::{LayerShellSettings, Settings, StartMode};
use iced_layershell::to_layer_message;

use crate::backend::ActiveBackend;
use crate::layouts::{available_layouts, get_layout};
use crate::misc_lib::key_mapping::KeyCode;
use crate::themes::{available_themes, get_theme};

#[derive(Parser, Debug, Clone, Default)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(
        short, long,
        default_value = "qwerty",
        value_parser = clap::builder::PossibleValuesParser::new(available_layouts()),
    )]
    layout: String,
    #[arg(
        short, long,
        default_value = "default",
        value_parser = clap::builder::PossibleValuesParser::new(available_themes()),
    )]
    theme: String,
    #[arg(short, long, default_value = "dummy")]
    backend: String,
    #[arg(short = 'H', long, default_value_t = 300)]
    height: u32,
    #[arg(short = 's', long)]
    font_size: Option<f32>,
}

fn main() -> Result<(), iced_layershell::Error> {
    let args = Args::parse();
    let keyboard_height = args.height;
    let start_mode = StartMode::Active;
    application(
        move || KeyboardState::new(args.clone()),
        "rosk-namespace",
        update,
        view,
    )
    .settings(Settings {
        layer_settings: LayerShellSettings {
            anchor: Anchor::Bottom | Anchor::Left | Anchor::Right,
            size: Some((0, keyboard_height)),
            exclusive_zone: keyboard_height as i32,
            layer: Layer::Top,
            keyboard_interactivity: KeyboardInteractivity::None,
            start_mode,
            ..Default::default()
        },
        ..Default::default()
    })
    .run()
}

#[derive(Default)]
struct KeyboardState {
    backend: ActiveBackend,
    args: Args,
    active_layer: u8,
    active_keys: HashSet<KeyCode>,
}

impl KeyboardState {
    fn new(args: Args) -> Self {
        let backend = if args.backend == "bluetooth" {
            ActiveBackend::Bluetooth(backend::bluetooth::BackendEngine::new())
        } else {
            ActiveBackend::Dummy(backend::dummy::BackendEngine::new())
        };
        Self {
            backend,
            args,
            active_layer: 0,
            active_keys: HashSet::new(),
        }
    }
}

#[to_layer_message]
#[derive(Debug, Clone)]
enum Message {
    KeyPressed(KeyCode),
    KeyReleased(KeyCode),
    ToggleKey(KeyCode),
    RetainKeys(Vec<KeyCode>),
    SetLayer(u8),
    Batch(Vec<Message>),
}

fn update(state: &mut KeyboardState, message: Message) -> Task<Message> {
    match message {
        Message::KeyPressed(keycode) => {
            state.backend.press_key(keycode);
        }
        Message::KeyReleased(keycode) => {
            state.backend.release_key(keycode);
        }
        Message::ToggleKey(key) => {
            if state.active_keys.contains(&key) {
                state.active_keys.remove(&key);
                state.backend.release_key(key);
            } else {
                state.active_keys.insert(key);
                state.backend.press_key(key);
            }
        }
        Message::RetainKeys(keep_keys) => {
            let keep_set: std::collections::HashSet<_> = keep_keys.into_iter().collect();
            let keys_to_release: Vec<KeyCode> = state
                .active_keys
                .iter()
                .filter(|k| !keep_set.contains(k))
                .cloned()
                .collect();
            for key in keys_to_release {
                state.active_keys.remove(&key);
                state.backend.release_key(key);
            }
        }
        Message::SetLayer(layer) => {
            state.active_layer = layer;
        }
        Message::Batch(messages) => {
            for msg in messages {
                let _ = update(state, msg);
            }
        }
        _ => {}
    }
    Task::none()
}

fn view(state: &KeyboardState) -> Element<'_, Message> {
    let layout =
        get_layout(state.args.layout.as_str()).unwrap_or(crate::layouts::qwerty::build_layout);
    let mut theme = get_theme(state.args.theme.as_str()).unwrap_or(crate::themes::default::new());
    if let Some(size) = state.args.font_size {
        theme.geometry.key.font_size = size;
    }
    container(layout(theme, state))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(theme.geometry.padding)
        .style(move |t: &iced::Theme| {
            let palette = theme.get_palette(t);

            iced::widget::container::Style {
                background: Some(Background::Color(palette.background)),
                ..Default::default()
            }
        })
        .into()
}
