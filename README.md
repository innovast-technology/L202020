# 20-20-20 Popup

A lightweight Linux reminder for the [20-20-20 eye care rule](https://en.wikipedia.org/wiki/20-20-20_rule): every 20 minutes, look at something 20 feet away for 20 seconds.

## Features

- **GTK4 popup window** with a live countdown and an audio beep
- **Background daemon** (`twenty-twenty-twenty-popup daemon`) using tokio for async scheduling
- **Single-shot popup** (`twenty-twenty-twenty-popup popup`) for manual testing
- **Lock-file guard** prevents multiple daemon instances from running
- **Systemd user service** for automatic startup on login

## Installation

### Prerequisites

- Rust with `cargo` (use `rustup` to install)
- GTK4 development libraries (e.g. `libgtk-4-dev` on Debian/Ubuntu, `gtk4-devel` on Fedora)

### Build & Install

```sh
cargo build --release
cp target/release/twenty-twenty-twenty-popup ~/.cargo/bin/
```

### Systemd autostart

```sh
mkdir -p ~/.config/systemd/user/
cp systemd/20-20-20-popup.service ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now 20-20-20-popup.service
```

## Usage

```text
A lightweight 20-20-20 eye-care reminder for Linux.

Usage: twenty-twenty-twenty-popup [COMMAND]

Commands:
  daemon  Run the background reminder daemon
  popup   Show a single popup immediately and exit

Run `twenty-twenty-twenty-popup --help` for more details.
```

The default subcommand is `daemon`. If no subcommand is given, the daemon starts automatically.

## Configuration

The work interval (default 20 minutes) and rest interval (default 20 seconds) are hard-coded in `src/config.rs`. Validation ensures both intervals are non-zero and rest does not exceed work.

## Project Structure

```
src/
├── main.rs    CLI entrypoint with clap argument parsing
├── lib.rs     Module declarations
├── config.rs  AppConfig with validation
├── daemon.rs  Background daemon with lock-file guard
├── error.rs   Error types
├── popup.rs   GTK4 popup window with countdown
└── timer.rs   ReminderTimer state machine
tests/         Integration and unit tests
systemd/       Systemd user service unit file
assets/        Bundled audio files
```

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-Apache-2.0) at your option.
