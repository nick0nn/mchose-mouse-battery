
import argparse
import json
import time

import hid


def enumerate_devices():
    return hid.enumerate()


def device_path(device):
    return device["path"]


def to_config(device):
    return {
        "name": device.get("product_string") or "Unknown HID device",
        "vid": f"0x{device['vendor_id']:04X}",
        "pid": f"0x{device['product_id']:04X}",
        "usage_page": f"0x{device['usage_page']:04X}",
        "usage": f"0x{device['usage']:04X}",
        "interface_num": device["interface_number"],
    }


def print_device(device, index):
    print(f"\n--- HID Interface #{index} ---")
    print(f"Product:      {device.get('product_string') or 'Unknown'}")
    print(f"Manufacturer: {device.get('manufacturer_string') or 'Unknown'}")
    print(f"VID:          0x{device['vendor_id']:04X}")
    print(f"PID:          0x{device['product_id']:04X}")
    print(f"Usage Page:   0x{device['usage_page']:04X}")
    print(f"Usage:        0x{device['usage']:04X}")
    print(f"Interface:    {device['interface_number']}")
    print(f"Path:         {device['path']!r}")


def main():
    parser = argparse.ArgumentParser(
        description="Discover HID devices and generate MCHOSE config entries"
    )
    parser.add_argument(
        "--all",
        action="store_true",
        help="List all HID devices",
    )
    args = parser.parse_args()

    if args.all:
        devices = enumerate_devices()
    else:
        input("Disconnect the USB receiver and/or mouse. Press Enter...")

        before = {
            device_path(device)
            for device in enumerate_devices()
        }

        input("Connect the USB receiver and/or mouse. Press Enter...")

        time.sleep(2)

        devices = [
            device
            for device in enumerate_devices()
            if device_path(device) not in before
        ]

    devices.sort(
        key=lambda d: (
            d["vendor_id"],
            d["product_id"],
            d["interface_number"],
            d["usage_page"],
            d["usage"],
        )
    )

    if not devices:
        print("\nNo new HID devices found.")
        return

    for index, device in enumerate(devices, start=1):
        print_device(device, index)

    configs = [to_config(device) for device in devices]

    print("\n--- Generated devices.json entries ---\n")
    print(json.dumps(configs, indent=2, ensure_ascii=False))

    print(f"\nFound {len(devices)} HID interface(s).")


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        print("\nCancelled.")
