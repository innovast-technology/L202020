# Data Model: 20-20-20 Pop-up Reminder

This feature has no persistent data store and only two runtime entities.

## Entities

### ReminderTimer

Represents the active scheduling state of the reminder service.

| Field | Type | Description |
|-------|------|-------------|
| `work_duration` | `Duration` | Time between reminders. Default: 20 minutes. |
| `rest_duration` | `Duration` | Time the pop-up stays open. Default: 20 seconds. |
| `state` | `TimerState` | Current state: `Idle`, `WaitingForNextReminder`, or `Resting`. |
| `next_reminder_at` | `Option<Instant>` | When the next pop-up is scheduled to open. |

### ReminderWindow

Represents the visible pop-up shown to the user.

| Field | Type | Description |
|-------|------|-------------|
| `seconds_remaining` | `u8` | Countdown value from 20 to 0. |
| `is_open` | `bool` | Whether the window is currently displayed. |

## State Transitions

```text
Service Start
    |
    v
WaitingForNextReminder (work_duration)
    |
    v
Resting (rest_duration) + ReminderWindow opens (seconds_remaining = 20)
    |
    v
ReminderWindow closes (seconds_remaining = 0)
    |
    v
WaitingForNextReminder
```

## Validation Rules

- `work_duration` must be greater than zero.
- `rest_duration` must be greater than zero and less than or equal to `work_duration`.
- `seconds_remaining` must never exceed `rest_duration` in seconds.
