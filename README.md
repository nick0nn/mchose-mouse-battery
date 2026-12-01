# MCHOSE Battery

A lightweight Windows system tray application that displays battery status for MCHOSE mice.

## Features

- Battery level and charging status in the system tray
- Color-coded battery indicator
- USB and 2.4 GHz wireless support
- Automatic device reconnection
- Embedded JSON device configuration
- File logging with automatic rotation

## Device Support

The list of supported devices will be expanded over time.

## Build

```bash
cargo build --release
```

The executable will be available at `target/release/mchose-battery.exe`.

## Device Configuration

Supported devices are defined in `src/mouse/devices.json` and embedded into the executable at compile time.

Use `scripts/discover.py` to identify HID interfaces:

```bash
pip install hidapi
python scripts/discover.py
```

Adding a device requires a compatible HID battery protocol.

## Logs

Logs are stored in `%LOCALAPPDATA%\mchose_battery\` with daily rotation and a seven-file retention limit.
