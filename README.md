# rosk (Rust On-Screen Keyboard)

## What is it?
`rosk` is a virtual on-screen keyboard built with Rust and [Iced](https://github.com/iced-rs/iced). It acts as an input device for your local machine or an external device.

## Architecture & Design
The project is built with a **monolithic architecture** and is highly **build-time configurable**. 
Because of this modular and expandable design, it can support many different features and backends:
- **Themes & Layouts:** They are entirely build-time configurable, but designed to be seamlessly runtime switchable.
- **Backends:** It currently supports **Bluetooth (BLE)** to act as a wireless HID device. Because it is highly expandable, it could easily support **whatever else you code** (for instance, USB gadget mode, direct evdev/uinput for local input, or raw serial).

## Why was it created?
This project was specifically designed to serve as the input interface for a custom [cyberdeck project]().

## How to use it

### Prerequisites
- A Linux environment with BlueZ installed and a working Bluetooth adapter.
- Rust and Cargo installed to compile the project.

### Running the application
To launch the keyboard in Bluetooth mode, run:

```bash
cargo run -- -b bluetooth
```

### Pairing with a host device
1. Start `rosk` with the command above.
2. The application will start advertising itself via Bluetooth Low Energy.
3. On your target host device (e.g., your smartphone or secondary PC), go to the Bluetooth settings and scan for new devices.
4. Select the keyboard to pair. 
5. If the host device requires a pairing PIN:
   - A prompt may appear in the terminal running `rosk` showing that it is waiting for a PIN.
   - Use the `rosk` on-screen keyboard UI to type the PIN number and press **Enter** / **Return**.
6. Once connected, tapping the keys on the `rosk` GUI will instantly send those keystrokes to your host device.

## License
This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
