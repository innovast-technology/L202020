# Quickstart: 20-20-20 Pop-up Reminder

## Prerequisites

- Linux desktop with GTK4 development libraries installed.
- Rust toolchain (stable) with Cargo.

## Build

```bash
cargo build --release
```

## Run Manually

Start the daemon and watch for a pop-up every 20 minutes:

```bash
./target/release/20-20-20-popup
```

Open a single pop-up immediately for testing:

```bash
./target/release/20-20-20-popup popup
```

## Install as a User Service

Copy the systemd user unit and enable it:

```bash
mkdir -p ~/.config/systemd/user
cp systemd/20-20-20-popup.service ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now 20-20-20-popup.service
```

View logs:

```bash
journalctl --user -u 20-20-20-popup.service -f
```

## Stop the Service

```bash
systemctl --user stop 20-20-20-popup.service
systemctl --user disable 20-20-20-popup.service
```

## Development

Run tests:

```bash
cargo test
```

Run the pop-up once for a quick UI check:

```bash
cargo run -- popup
```
