# Implementation Plan: 20-20-20 Pop-up Reminder

**Branch**: `001-20-20-20-popup` | **Date**: 2026-06-14 | **Spec**: [specs/001-20-20-20-popup/spec.md](specs/001-20-20-20-popup/spec.md)
**Input**: Feature specification from `/specs/001-20-20-20-popup/spec.md`

## Summary

Build a lightweight Rust Linux user service that triggers a small pop-up window every 20 minutes, shows a 20-second countdown, and closes automatically when the countdown reaches zero. The project is a single binary plus a systemd user unit for session auto-start.

## Technical Context

**Language/Version**: Rust (stable, latest edition supported by current `rustc`/Cargo)  
**Primary Dependencies**: GTK4 or egui for the pop-up window, zbus or notify-rust for session integration, tokio or async-std for async scheduling  
**Storage**: N/A — no persistent storage required for v1  
**Testing**: `cargo test` plus headless GUI contract tests if feasible  
**Target Platform**: Linux desktop (X11 and Wayland)  
**Project Type**: desktop-app / background-service  
**Performance Goals**: Pop-up opens within 5 seconds of the 20-minute interval; idle memory usage under 50 MB  
**Constraints**: Lightweight binary, minimal dependencies, no root privileges required, graceful degradation when display server unavailable  
**Scale/Scope**: Single-user desktop session; one active reminder timer per session

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Plan Alignment | Notes |
|-----------|----------------|-------|
| I. Rust by Default | ✅ Pass | Implementation is Rust. |
| II. No File Deletion Without Permission | ✅ Pass | No destructive operations planned; any cleanup scripts will prompt explicitly. |
| III. Lightweight and Minimal Dependencies | ⚠️ Watch | GTK4 is the largest dependency. Justified by native Linux integration; egui alternative retained for review. |
| IV. Test-First for Core Behavior | ✅ Pass | Timer/scheduler logic will be tested before GUI wiring. |
| V. Background Service Respecting User Session | ✅ Pass | Implemented as a user-level systemd service; no root required. |

## Project Structure

### Documentation (this feature)

```text
specs/001-20-20-20-popup/
├── plan.md              # This file (/speckit.plan command output)
├── research.md          # Phase 0 output (/speckit.plan command)
├── data-model.md        # Phase 1 output (/speckit.plan command)
├── quickstart.md        # Phase 1 output (/speckit.plan command)
├── contracts/           # Phase 1 output (/speckit.plan command)
└── tasks.md             # Phase 2 output (/speckit.tasks command - NOT created by /speckit.plan)
```

### Source Code (repository root)

```text
Cargo.toml
Cargo.lock
src/
├── main.rs              # Entry point; chooses daemon vs. one-shot popup
├── daemon.rs            # Background service scheduling loop
├── popup.rs             # Window creation and countdown UI
├── timer.rs             # 20-minute and 20-second timer logic
├── config.rs            # Optional configuration (interval overrides)
└── error.rs             # Error type and handling

tests/
└── unit/
    └── timer_tests.rs   # Timer/scheduler unit tests
assets/
└── 20-20-20-popup.desktop   # Optional desktop entry
systemd/
└── 20-20-20-popup.service   # User unit for session auto-start
```

**Structure Decision**: Single Rust binary project. The daemon, timer, and popup UI live in the same crate. A separate `popup` binary target or runtime flag will launch the window on demand. Tests focus on the timer logic because GUI testing is environment-dependent.

## Complexity Tracking

> No constitution violations requiring justification.
