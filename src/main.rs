mod backend;
mod layouts;
mod misc_lib;
mod themes;
mod widgets;
use clap::Parser;
use iced::widget::container;
use iced::{Element, Length, Task};
use iced_layershell::application;
use iced_layershell::reexport::{Anchor, KeyboardInteractivity, Layer};
use iced_layershell::settings::{LayerShellSettings, Settings, StartMode};
use iced_layershell::to_layer_message;

use crate::backend::ActiveBackend;
use crate::misc_lib::key_mapping::KeyCode;

#[derive(Parser, Debug, Clone)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value = "qwerty")]
    layout: String,
    #[arg(short, long, default_value = "default")]
    theme: String,
    #[arg(short, long, default_value = "dummy")]
    backend: String,
    #[arg(short = 'H', long, default_value_t = 300)]
    height: u32,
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
    theme: String,
    layout: String,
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
            theme: args.theme,
            layout: args.layout,
        }
    }
}

#[to_layer_message]
#[derive(Debug, Clone)]
enum Message {
    KeyPressed(KeyCode),
    KeyReleased(KeyCode),
}

fn update(state: &mut KeyboardState, message: Message) -> Task<Message> {
    match message {
        Message::KeyPressed(keycode) => {
            state.backend.press_key(keycode);
        }
        Message::KeyReleased(keycode) => {
            state.backend.release_key(keycode);
        }
        _ => {}
    }
    Task::none()
}

fn view(state: &KeyboardState) -> Element<'_, Message> {
    let layout = match state.layout.as_str() {
        _ => crate::layouts::qwerty::build_layout,
    };
    let theme = match state.theme.as_str() {
        _ => crate::themes::default::theme(),
    };
    container(layout(theme))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(10)
        .into()
}
