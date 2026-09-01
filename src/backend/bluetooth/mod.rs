mod ble;
use crate::backend::bluetooth::ble::ble_task;
use crate::misc_lib::key_mapping::KeyCode;
use std::sync::Mutex;
use std::{sync::Arc, thread};
use tokio::sync::mpsc;
use tokio::{runtime::Runtime, sync::oneshot};

enum BleCommand {
    Sleep,
    Wake,
}

pub struct BackendEngine {
    cmd_sender: mpsc::Sender<BleCommand>,
    report_sender: mpsc::UnboundedSender<[u8; 8]>,
    passkey_sender: Arc<Mutex<Option<oneshot::Sender<u32>>>>,
    active_keys: Vec<u8>,
    active_modifiers: u8,
}

impl BackendEngine {
    pub fn new() -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel(32);
        let (report_tx, report_rx) = mpsc::unbounded_channel::<[u8; 8]>();
        let report_rx = Arc::new(tokio::sync::Mutex::new(report_rx));
        let passkey_sender = Arc::new(Mutex::new(None::<oneshot::Sender<u32>>));
        let task_passkey_sender = passkey_sender.clone();

        let sleep_cmd_tx = cmd_tx.clone();

        thread::spawn(move || {
            let rt = Runtime::new().unwrap();
            rt.block_on(async {
                tokio::spawn(sleep_watcher(sleep_cmd_tx));

                if let Err(e) = ble_task(cmd_rx, report_rx, task_passkey_sender).await {
                    eprintln!("BLE task failed: {:?}", e);
                }
            });
        });

        println!("Bluetooth backend initialized");
        Self {
            cmd_sender: cmd_tx,
            report_sender: report_tx,
            passkey_sender,
            active_keys: Vec::new(),
            active_modifiers: 0,
        }
    }

    pub fn press_key(&mut self, keycode: KeyCode) {
        let sender_opt = self.passkey_sender.lock().unwrap().take();
        if let Some(sender) = sender_opt {
            if let Some(pin) = collect_pin(keycode) {
                let _ = sender.send(pin);
            } else {
                *self.passkey_sender.lock().unwrap() = Some(sender);
            }
            return;
        }
        // Modifier keys (0xE0–0xE7) go into byte 0 as a bitmask
        if keycode.bt_hid >= 0xE0 && keycode.bt_hid <= 0xE7 {
            self.active_modifiers |= 1 << (keycode.bt_hid - 0xE0);
        } else if !self.active_keys.contains(&keycode.bt_hid) {
            self.active_keys.push(keycode.bt_hid);
            if self.active_keys.len() > 6 {
                self.active_keys.remove(0);
            }
        }

        self.send_current_report();
    }

    pub fn release_key(&mut self, keycode: KeyCode) {
        if self.passkey_sender.lock().unwrap().is_some() {
            return;
        }
        if keycode.bt_hid >= 0xE0 && keycode.bt_hid <= 0xE7 {
            self.active_modifiers &= !(1 << (keycode.bt_hid - 0xE0));
        } else if let Some(pos) = self.active_keys.iter().position(|x| *x == keycode.bt_hid) {
            self.active_keys.remove(pos);
        }

        self.send_current_report();
    }

    fn send_current_report(&self) {
        let mut report = [0u8; 8];
        report[0] = self.active_modifiers;
        for (i, &key) in self.active_keys.iter().enumerate() {
            if i < 6 {
                report[2 + i] = key;
            }
        }
        let _ = self.report_sender.send(report);
    }
}

fn collect_pin(keycode: KeyCode) -> Option<u32> {
    static PIN_BUFFER: Mutex<String> = Mutex::new(String::new());
    let mut buffer = PIN_BUFFER.lock().unwrap();
    if keycode == KeyCode::RETURN {
        let pin = buffer.parse().unwrap_or(0);
        buffer.clear();
        return Some(pin);
    } else if keycode == KeyCode::BACKSPACE || keycode == KeyCode::DELETE {
        buffer.pop();
    } else if keycode.character.is_ascii_digit() {
        buffer.push(keycode.character);
    }
    None
}

async fn sleep_watcher(cmd_tx: mpsc::Sender<BleCommand>) {
    use futures::StreamExt;

    let mut was_sleeping = false;

    loop {
        let connection = match zbus::Connection::system().await {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Failed to connect to system D-Bus: {e}, retrying in 2s");
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                continue;
            }
        };

        let proxy: zbus::Proxy<'_> = match zbus::proxy::Builder::new(&connection)
            .destination("org.freedesktop.login1")
            .unwrap()
            .path("/org/freedesktop/login1")
            .unwrap()
            .interface("org.freedesktop.login1.Manager")
            .unwrap()
            .build()
            .await
        {
            Ok(p) => p,
            Err(e) => {
                eprintln!("Failed to create logind proxy: {e}, retrying in 2s");
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                continue;
            }
        };

        let mut stream = match proxy.receive_signal("PrepareForSleep").await {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Failed to subscribe to PrepareForSleep: {e}, retrying in 2s");
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                continue;
            }
        };

        if was_sleeping {
            println!("D-Bus reconnected after sleep, sending Wake");
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            let _ = cmd_tx.send(BleCommand::Wake).await;
            was_sleeping = false;
        }

        println!("Listening for sleep/wake signals");
        while let Some(signal) = stream.next().await {
            match signal.body().deserialize::<(bool,)>() {
                Ok((going_to_sleep,)) => {
                    if going_to_sleep {
                        println!("System going to sleep — tearing down BLE");
                        let _ = cmd_tx.send(BleCommand::Sleep).await;
                        was_sleeping = true;
                    } else {
                        println!("System waking up — re-registering BLE");
                        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                        let _ = cmd_tx.send(BleCommand::Wake).await;
                        was_sleeping = false;
                    }
                }
                Err(e) => {
                    eprintln!("Failed to parse PrepareForSleep signal: {e}");
                }
            }
        }
        eprintln!("D-Bus signal stream ended, reconnecting...");
    }
}
