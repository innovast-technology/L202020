# Feature Specification: 20-20-20 Pop-up Reminder

**Feature Branch**: `001-20-20-20-popup`
**Created**: 2026-06-14
**Status**: Draft
**Input**: User description: "a lightweight linux application that should work as a service to run the 20-20-20 rule, it should show a small popup window every 20 min with a 20 sec count down timer and close at the end of the 20 sec."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Automatic Full-Screen Reminder Every 20 Minutes (Priority: P1)

A computer user who spends long hours looking at a screen wants the system to remind them, without any manual action, to look at something 20 feet away for 20 seconds every 20 minutes. A small pop-up window appears automatically at the configured interval and closes automatically after 20 seconds.

**Why this priority**: This is the core 20-20-20 rule automation and the only behavior required for the product to deliver value. Without automatic periodic reminders, the feature fails its primary purpose.

**Independent Test**: Start the service and observe that, within a 20-minute window, a pop-up window opens by itself and closes after 20 seconds without any user input.

**Acceptance Scenarios**:

1. **Given** the service is running, **when** 20 minutes have elapsed since the last reminder or since service start, **then** a small pop-up window opens automatically.
2. **Given** a reminder pop-up is visible, **when** 20 seconds elapse, **then** the pop-up closes automatically.

---

### User Story 2 - Clear 20-Second Countdown Display (Priority: P1)

When the reminder appears, the user can immediately see how much time remains before the window closes, so they know how long to rest their eyes.

**Why this priority**: The countdown is explicitly required in the description and directly supports the 20-second rest behavior. It must be readable and accurate.

**Independent Test**: Open a reminder pop-up and verify that a visible timer counts down from 20 to 0 seconds before the window closes.

**Acceptance Scenarios**:

1. **Given** a reminder pop-up is visible, **when** it first appears, **then** the displayed countdown starts at 20 seconds.
2. **Given** the countdown is visible, **when** one second passes, **then** the displayed value decreases by one second and remains accurate.

---

### User Story 3 - Background Service Operation (Priority: P2)

The reminder runs continuously in the background and does not require the user to keep a terminal or application window open. It starts automatically when the user session starts and resumes after idle periods.

**Why this priority**: A background service is implied by "work as a service" and is essential for a frictionless daily experience, but it can be delivered after the basic reminder behavior works.

**Independent Test**: Log in or start the service, close all visible application windows, and confirm that reminders still appear every 20 minutes.

**Acceptance Scenarios**:

1. **Given** the service is enabled, **when** the user logs in, **then** the service starts without requiring the user to open a terminal.
2. **Given** the service is running, **when** no user action is taken for an extended period, **then** reminders continue to appear every 20 minutes.

---

### Edge Cases

- What happens when the user locks the screen or switches to a different virtual console when a reminder is due?
- What happens if the display server is not available when the service starts?
- What happens if the system resumes from suspend during an active 20-second countdown?
- How does the system behave if the user manually closes the pop-up before 20 seconds elapse?
- What happens if multiple reminder instances attempt to launch at the same time?

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST run continuously as a background service while the user session is active.
- **FR-002**: The system MUST display a small pop-up window every 20 minutes, measured from the end of the previous 20-second rest or from service start.
- **FR-003**: The pop-up window MUST display a visible 20-second countdown timer that updates each second.
- **FR-004**: The pop-up window MUST close automatically when the 20-second countdown reaches zero.
- **FR-005**: The reminder MUST be visually noticeable but lightweight, so it does not disrupt other work.
- **FR-006**: The system MUST start automatically when the user session starts, without requiring manual invocation.

### Key Entities

- **Reminder Window**: The small pop-up displayed to the user. It contains a countdown timer and closes automatically after 20 seconds.
- **Service Daemon/Process**: The background component that schedules reminders and opens the reminder window at the configured interval.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Reminders appear within 5 seconds of every 20-minute interval.
- **SC-002**: The countdown displayed in the pop-up is accurate to within 1 second of real time.
- **SC-003**: The pop-up closes automatically within 1 second of the countdown reaching zero.
- **SC-004**: The service starts reliably at user session start in at least 95% of logins.
- **SC-005**: The reminder does not consume more than 100 MB of memory while idle.

## Assumptions

- The application targets a Linux desktop environment with a graphical session available.
- "Lightweight" implies minimal resource usage, no heavy dependencies, and a simple UI.
- The user wants the reminder to appear automatically and close automatically; no pause, snooze, or skip controls are required for the first version.
- The 20-20-20 interval timing is based on wall-clock time from the end of the previous reminder.
- If the graphical session is unavailable when a reminder is due, the system will queue or skip that reminder rather than crash; behavior on resume from suspend is deferred to a later iteration.
