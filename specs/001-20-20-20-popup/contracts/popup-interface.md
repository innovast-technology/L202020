# Interface Contract: Pop-up Reminder

## User-Facing Interface

The application exposes two primary user-facing interfaces:

1. **Daemon mode**: Runs continuously in the background and opens the pop-up automatically.
   - Invocation: `20-20-20-popup` (no subcommand) or `20-20-20-popup daemon`
2. **Popup mode**: Opens a single 20-second pop-up immediately and exits.
   - Invocation: `20-20-20-popup popup`

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Success or normal shutdown |
| `1` | General error (display unavailable, invalid configuration) |
| `2` | Already running (daemon lock file present) |

## Signals

- `SIGTERM` / `SIGINT`: Graceful shutdown of the daemon. Any open pop-up closes immediately.

## Configuration (Optional for v1)

No external configuration is required. Future versions may read an optional TOML file with `work_minutes` and `rest_seconds` keys.
