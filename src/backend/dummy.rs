use crate::misc_lib::key_mapping::KeyCode;

pub struct BackendEngine;

impl BackendEngine {
    pub fn new() -> Self {
        println!("Dummy backend initialized");
        Self
    }

    pub fn press_key(&mut self, keycode: KeyCode) {
        println!("Dummy: Sending key press: {}", keycode.name);
    }

    pub fn release_key(&mut self, keycode: KeyCode) {
        println!("Dummy: Sending key release: {}", keycode.name);
    }
}
