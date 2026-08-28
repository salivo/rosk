use bluer::agent::Agent;
use bluer::gatt::local::{
    Application, Characteristic, CharacteristicNotify, CharacteristicNotifyMethod,
    CharacteristicWrite, CharacteristicWriteMethod, Descriptor, DescriptorRead, Service,
};
use std::sync::Arc;
use std::sync::Mutex;
use tokio::sync::mpsc;
use tokio::sync::oneshot;

use crate::backend::bluetooth::BleCommand;

// HID keyboard report descriptor (boot-compatible, 8-key rollover)
const HID_REPORT_DESCRIPTOR: &[u8] = &[
    0x05, 0x01, // Usage Page (Generic Desktop)
    0x09, 0x06, // Usage (Keyboard)
    0xA1, 0x01, // Collection (Application)
    // Modifier keys (Ctrl, Shift, Alt, GUI) — 1 byte
    0x05, 0x07, //   Usage Page (Key Codes)
    0x19, 0xE0, //   Usage Minimum (224)
    0x29, 0xE7, //   Usage Maximum (231)
    0x15, 0x00, //   Logical Minimum (0)
    0x25, 0x01, //   Logical Maximum (1)
    0x75, 0x01, //   Report Size (1)
    0x95, 0x08, //   Report Count (8)
    0x81, 0x02, //   Input (Data, Variable, Absolute)
    // Reserved byte
    0x95, 0x01, //   Report Count (1)
    0x75, 0x08, //   Report Size (8)
    0x81, 0x01, //   Input (Constant)
    // LEDs — 5 bits + 3 padding
    0x95, 0x05, //   Report Count (5)
    0x75, 0x01, //   Report Size (1)
    0x05, 0x08, //   Usage Page (LEDs)
    0x19, 0x01, //   Usage Minimum (1)
    0x29, 0x05, //   Usage Maximum (5)
    0x91, 0x02, //   Output (Data, Variable, Absolute)
    0x95, 0x01, //   Report Count (1)
    0x75, 0x03, //   Report Size (3)
    0x91, 0x01, //   Output (Constant)
    // Keycodes — 6 bytes
    0x95, 0x06, //   Report Count (6)
    0x75, 0x08, //   Report Size (8)
    0x15, 0x00, //   Logical Minimum (0)
    0x25, 0x65, //   Logical Maximum (101)
    0x05, 0x07, //   Usage Page (Key Codes)
    0x19, 0x00, //   Usage Minimum (0)
    0x29, 0x65, //   Usage Maximum (101)
    0x81, 0x00, //   Input (Data, Array)
    0xC0, // End Collection
];

// UUIDs
const HID_SERVICE: &str = "00001812-0000-1000-8000-00805f9b34fb";
const DEVICE_INFO_SERVICE: &str = "0000180a-0000-1000-8000-00805f9b34fb";
const BATTERY_SERVICE: &str = "0000180f-0000-1000-8000-00805f9b34fb";

const HID_INFO: &str = "00002a4a-0000-1000-8000-00805f9b34fb";
const HID_CONTROL_POINT: &str = "00002a4c-0000-1000-8000-00805f9b34fb";
const REPORT_MAP: &str = "00002a4b-0000-1000-8000-00805f9b34fb";
const REPORT: &str = "00002a4d-0000-1000-8000-00805f9b34fb";
const PROTOCOL_MODE: &str = "00002a4e-0000-1000-8000-00805f9b34fb";
const BATTERY_LEVEL: &str = "00002a19-0000-1000-8000-00805f9b34fb";
const PNP_ID: &str = "00002a50-0000-1000-8000-00805f9b34fb";

struct BleHandles {
    _agent_handle: bluer::agent::AgentHandle,
    _app_handle: bluer::gatt::local::ApplicationHandle,
    _adv_handle: bluer::adv::AdvertisementHandle,
}

async fn register_ble(
    report_rx: &Arc<tokio::sync::Mutex<mpsc::UnboundedReceiver<[u8; 8]>>>,
    passkey_sender: &Arc<Mutex<Option<oneshot::Sender<u32>>>>,
) -> bluer::Result<(bluer::Session, BleHandles)> {
    let session = bluer::Session::new().await?;
    let adapter = session.default_adapter().await?;
    adapter.set_powered(true).await?;
    adapter.set_pairable(true).await?;
    adapter.set_pairable_timeout(0).await?;

    let passkey_sender_clone = passkey_sender.clone();
    let agent = Agent {
        request_default: true,
        request_passkey: Some(Box::new(move |_req| {
            let sender = passkey_sender_clone.clone();
            Box::pin(async move {
                println!("agent started, waiting for pin...");
                let (tx, rx) = oneshot::channel();
                *sender.lock().unwrap() = Some(tx);
                let pin = rx.await.unwrap_or(0);
                println!("agent resolving with pin: {:06}", pin);
                Ok(pin)
            })
        })),
        ..Default::default()
    };

    let _agent_handle = session.register_agent(agent).await?;

    println!(
        "Advertising on Bluetooth adapter {} with address {}",
        adapter.name(),
        adapter.address().await?
    );
    let report_rx_notify = report_rx.clone();

    let app = Application {
        services: vec![
            // ── HID Service ──────────────────────────────────────────────
            Service {
                uuid: HID_SERVICE.parse().unwrap(),
                primary: true,
                characteristics: vec![
                    // HID Information: version 1.11, not localised, normally connectable + wake
                    Characteristic {
                        uuid: HID_INFO.parse().unwrap(),
                        read: Some(bluer::gatt::local::CharacteristicRead {
                            read: true,
                            fun: Box::new(|_req| {
                                Box::pin(async { Ok(vec![0x11, 0x01, 0x00, 0x03]) })
                            }),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                    // HID Control Point (write-without-response only)
                    Characteristic {
                        uuid: HID_CONTROL_POINT.parse().unwrap(),
                        write: Some(CharacteristicWrite {
                            write_without_response: true,
                            method: CharacteristicWriteMethod::Fun(Box::new(|_val, _req| {
                                Box::pin(async { Ok(()) })
                            })),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                    // Protocol Mode: 0x01 = Report Protocol (not Boot Protocol)
                    Characteristic {
                        uuid: PROTOCOL_MODE.parse().unwrap(),
                        read: Some(bluer::gatt::local::CharacteristicRead {
                            read: true,
                            fun: Box::new(|_req| Box::pin(async { Ok(vec![0x01]) })),
                            ..Default::default()
                        }),
                        write: Some(CharacteristicWrite {
                            write_without_response: true,
                            method: CharacteristicWriteMethod::Fun(Box::new(|_val, _req| {
                                Box::pin(async { Ok(()) })
                            })),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                    // Report Map
                    Characteristic {
                        uuid: REPORT_MAP.parse().unwrap(),
                        read: Some(bluer::gatt::local::CharacteristicRead {
                            read: true,
                            fun: Box::new(|_req| {
                                Box::pin(async { Ok(HID_REPORT_DESCRIPTOR.to_vec()) })
                            }),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                    // Input Report (notify)
                    Characteristic {
                        uuid: REPORT.parse().unwrap(),
                        read: Some(bluer::gatt::local::CharacteristicRead {
                            read: true,
                            fun: Box::new(|_req| Box::pin(async { Ok(vec![0u8; 8]) })),
                            ..Default::default()
                        }),
                        notify: Some(CharacteristicNotify {
                            notify: true,
                            method: CharacteristicNotifyMethod::Fun(Box::new(
                                move |mut notifier| {
                                    let rx = report_rx_notify.clone();
                                    Box::pin(async move {
                                        println!(">>> Notify session started");
                                        let mut rx = rx.lock().await;
                                        loop {
                                            let report = match rx.recv().await {
                                                Some(r) => r,
                                                None => break,
                                            };

                                            if notifier.is_stopped() {
                                                break;
                                            }

                                            if let Err(e) = notifier.notify(report.to_vec()).await {
                                                eprintln!("Notify error: {e}");
                                                break;
                                            }
                                        }
                                    })
                                },
                            )),
                            ..Default::default()
                        }),
                        descriptors: vec![Descriptor {
                            uuid: "00002908-0000-1000-8000-00805f9b34fb".parse().unwrap(),
                            read: Some(DescriptorRead {
                                read: true,
                                fun: Box::new(|_req| {
                                    // Report ID = 0, Report Type = 1 (Input)
                                    Box::pin(async { Ok(vec![0x00, 0x01]) })
                                }),
                                ..Default::default()
                            }),
                            ..Default::default()
                        }],
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
            // ── Device Information Service ────────────────────────────────
            Service {
                uuid: DEVICE_INFO_SERVICE.parse().unwrap(),
                primary: true,
                characteristics: vec![Characteristic {
                    uuid: PNP_ID.parse().unwrap(),
                    read: Some(bluer::gatt::local::CharacteristicRead {
                        read: true,
                        fun: Box::new(|_req| {
                            // Source=USB, VID=0x1D6B (Linux Foundation), PID=0x0104, version=1
                            Box::pin(async { Ok(vec![0x02, 0x6B, 0x1D, 0x04, 0x01, 0x00, 0x01]) })
                        }),
                        ..Default::default()
                    }),
                    ..Default::default()
                }],
                ..Default::default()
            },
            // ── Battery Service ───────────────────────────────────────────
            Service {
                uuid: BATTERY_SERVICE.parse().unwrap(),
                primary: true,
                characteristics: vec![Characteristic {
                    uuid: BATTERY_LEVEL.parse().unwrap(),
                    read: Some(bluer::gatt::local::CharacteristicRead {
                        read: true,
                        fun: Box::new(|_req| {
                            Box::pin(async { Ok(vec![100u8]) }) // always 100%
                            //TODO: is that really needed?
                        }),
                        ..Default::default()
                    }),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
        ..Default::default()
    };

    let _app_handle = adapter.serve_gatt_application(app).await?;
    let le_advertisement = bluer::adv::Advertisement {
        advertisement_type: bluer::adv::Type::Peripheral,
        service_uuids: vec!["00001812-0000-1000-8000-00805f9b34fb".parse().unwrap()]
            .into_iter()
            .collect(),
        discoverable: Some(true),
        local_name: Some("rosk".to_string()),
        appearance: Some(0x03C1),
        ..Default::default()
    };

    let _adv_handle = adapter.advertise(le_advertisement).await?;

    Ok((
        session,
        BleHandles {
            _agent_handle,
            _app_handle,
            _adv_handle,
        },
    ))
}

pub async fn ble_task(
    mut cmd_rx: mpsc::Receiver<BleCommand>,
    report_rx: Arc<tokio::sync::Mutex<mpsc::UnboundedReceiver<[u8; 8]>>>,
    passkey_sender: Arc<Mutex<Option<oneshot::Sender<u32>>>>,
) -> bluer::Result<()> {
    let (session, handles) = register_ble(&report_rx, &passkey_sender).await?;
    let mut active: Option<(bluer::Session, BleHandles)> = Some((session, handles));

    while let Some(msg) = cmd_rx.recv().await {
        match msg {
            BleCommand::Sleep => {
                active = None;
            }
            BleCommand::Wake => {
                if active.is_some() {
                    continue;
                }
                match register_ble(&report_rx, &passkey_sender).await {
                    Ok((s, h)) => {
                        active = Some((s, h));
                        println!("BLE: re-registered successfully");
                    }
                    Err(e) => {
                        eprintln!("BLE: failed to re-register after wake: {e}");
                    }
                }
            }
        }
    }
    Ok(())
}
