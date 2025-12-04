# hci_scanner

Minimalistic program demonstrating a raw BLE scanning implementation without using the host-side of the Linux Bluetooth stack (BlueZ).
The program interfaces directly with the Bluetooth controller via HCI.

### Preconditions
- Linux
- Access to the hci device (example: "hci0")
- Root privileges (or equivalent capabilities)

---

#### Build
```bash
cargo build
```

#### Run
Start scanner:
```bash
cargo run
```

#### Troubleshooting
If you encounter `PermissionDenied` errors, run the program as root or ensure the process has access to the HCI device.