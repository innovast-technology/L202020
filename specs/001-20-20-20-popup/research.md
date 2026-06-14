# Research Notes: 20-20-20 Pop-up Reminder

## Decisions

### GUI Toolkit: gtk4-rs

**Decision**: Use `gtk4-rs` for the pop-up window.

**Rationale**:
- Native Linux/GTK integration, works on both X11 and Wayland.
- Mature Rust bindings, good documentation, and broad desktop environment support.
- Provides a simple application window, labels, and timers without requiring a custom renderer.

**Alternatives considered**:
- `egui` + `eframe`: Smaller dependency footprint and easier custom styling, but requires more work for native notifications, session integration, and cross-compositor behavior.
- `notify-rust` (notification bubble instead of window): Very lightweight, but a notification does not provide a visible 20-second countdown inside the same surface and may be dismissed by the desktop environment before 20 seconds elapse.

### Async Runtime: tokio

**Decision**: Use `tokio` for the daemon scheduling loop.

**Rationale**:
- Standard async runtime in the Rust ecosystem.
- Makes it easy to combine an interval timer with graceful shutdown signals and optional future configuration reload.

**Alternatives considered**:
- `async-std`: Equivalent for this use case, but tokio has broader crate compatibility and more examples for GTK integration patterns.
- Plain `std::thread::sleep`: Simpler, but harder to test and extend; rejected in favor of testable async intervals.

### Session Auto-Start: systemd user unit

**Decision**: Ship a systemd user unit (`20-20-20-popup.service`) for session auto-start.

**Rationale**:
- User-level systemd units are the standard way to start background services on modern Linux desktops without root.
- `WantedBy=default.target` ensures the service starts with the graphical session.

**Alternatives considered**:
- Desktop entry `X-GNOME-Autostart`: Simpler but less uniform across distributions; systemd gives better logs and restart behavior.

### Timer Implementation

**Decision**: Timer logic is isolated in a small module driven by `tokio::time::interval` or `sleep`.

**Rationale**:
- Keeps scheduling deterministic and testable with virtual time in unit tests.
- The 20-minute work interval and 20-second rest interval are tracked separately.

## Open Questions Deferred to Implementation

- Whether to expose a D-Bus interface for manual trigger/skip.
- Whether to support a configuration file for interval overrides.
- How to behave when the system resumes from suspend mid-interval.
