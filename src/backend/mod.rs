use crate::misc_lib::key_mapping::KeyCode;

pub mod bluetooth;
pub mod dummy;

pub enum ActiveBackend {
    Dummy(dummy::BackendEngine),
    Bluetooth(bluetooth::BackendEngine),
}

impl Default for ActiveBackend {
    fn default() -> Self {
        ActiveBackend::Dummy(dummy::BackendEngine::new())
    }
}
impl ActiveBackend {
    pub fn press_key(&mut self, keycode: KeyCode) {
        match self {
            ActiveBackend::Dummy(engine) => engine.press_key(keycode),
            ActiveBackend::Bluetooth(engine) => engine.press_key(keycode),
        }
    }

    pub fn release_key(&mut self, keycode: KeyCode) {
        match self {
            ActiveBackend::Dummy(engine) => engine.release_key(keycode),
            ActiveBackend::Bluetooth(engine) => engine.release_key(keycode),
        }
    }
}
