# Tasks: 20-20-20 Pop-up Reminder

**Input**: Design documents from `/specs/001-20-20-20-popup/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/popup-interface.md, quickstart.md

**Tests**: Test tasks are included because the constitution requires Test-First for core behavior and the plan targets `cargo test` plus headless GUI contract tests.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

Single Rust project: `src/`, `tests/`, `systemd/`, `assets/` at repository root.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [ ] T001 Create project directory structure: `src/`, `tests/unit/`, `systemd/`, `assets/`
- [ ] T002 Initialize Cargo project with `Cargo.toml` (binary + popup binary targets)
- [ ] T003 [P] Add dependency manifest entries in `Cargo.toml`: `gtk4`, `tokio`
- [ ] T004 [P] Configure `clippy` and `rustfmt` rules in `Cargo.toml` / `.rustfmt.toml`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [ ] T005 Create `src/error.rs` with an `Error` enum covering timer, GUI, and lock-file errors
- [ ] T006 Create `src/config.rs` with interval constants (20 minutes work, 20 seconds rest)
- [ ] T007 Create `src/timer.rs` module skeleton and `TimerState` enum
- [ ] T008 Implement `tests/unit/timer_tests.rs` covering 20-minute interval and 20-second countdown (tests must FAIL before implementation)
- [ ] T009 Implement timer scheduling logic in `src/timer.rs` so tests pass

**Checkpoint**: Foundation ready — timer logic is correct and tested; user story implementation can now begin.

---

## Phase 3: User Story 1 - Automatic Reminder Every 20 Minutes (Priority: P1) 🎯 MVP

**Goal**: The daemon opens a small pop-up window automatically every 20 minutes and closes it after 20 seconds.

**Independent Test**: Start the service and observe a pop-up open by itself within a 20-minute window and close after 20 seconds.

### Tests for User Story 1

- [ ] T010 [P] [US1] Add integration test in `tests/unit/daemon_tests.rs` verifying the daemon triggers a popup event after the work interval

### Implementation for User Story 1

- [ ] T011 [US1] Implement `src/daemon.rs` scheduling loop using `tokio::time::interval`
- [ ] T012 [US1] Add CLI subcommand parsing in `src/main.rs` for `daemon` mode
- [ ] T013 [US1] Implement single-instance lock in `src/daemon.rs` (exit code 2 if already running)
- [ ] T014 [P] [US1] Implement `src/popup.rs` GTK4 window skeleton
- [ ] T015 [US1] Wire daemon to open popup window when work interval expires
- [ ] T016 [US1] Ensure popup closes automatically after `rest_duration` expires

**Checkpoint**: At this point, User Story 1 should be fully functional and testable independently.

---

## Phase 4: User Story 2 - Clear 20-Second Countdown Display (Priority: P1)

**Goal**: The pop-up shows a visible countdown from 20 to 0 seconds while it is open.

**Independent Test**: Open a reminder pop-up and verify the timer counts down from 20 to 0 before the window closes.

### Tests for User Story 2

- [ ] T017 [P] [US2] Add UI contract test in `tests/unit/countdown_tests.rs` verifying the countdown value decreases by one each second

### Implementation for User Story 2

- [ ] T018 [P] [US2] Add `gtk4::Label` to `src/popup.rs` for the countdown display
- [ ] T019 [US2] Drive the label from a `glib::timeout_add_seconds` or `tokio` channel each second
- [ ] T020 [US2] Ensure countdown starts at 20 seconds when the window opens
- [ ] T021 [US2] Ensure window closes exactly when `seconds_remaining` reaches 0

**Checkpoint**: At this point, User Stories 1 AND 2 should both work independently.

---

## Phase 5: User Story 3 - Background Service Operation (Priority: P2)

**Goal**: The reminder starts automatically with the user session and continues running without a terminal.

**Independent Test**: Enable the systemd user unit, log in, close all windows, and confirm reminders appear every 20 minutes.

### Tests for User Story 3

- [ ] T022 [P] [US3] Add contract test in `tests/unit/signal_tests.rs` verifying SIGTERM closes any open popup and exits cleanly

### Implementation for User Story 3

- [ ] T023 [US3] Create `systemd/20-20-20-popup.service` user unit with `WantedBy=default.target`
- [ ] T024 [US3] Implement `SIGTERM`/`SIGINT` graceful shutdown in `src/main.rs`
- [ ] T025 [US3] Handle display-server unavailability in `src/popup.rs` by logging and skipping the reminder
- [ ] T026 [US3] Update `quickstart.md` with install/enable commands
- [ ] T027 [US3] Add optional `assets/20-20-20-popup.desktop` autostart file

**Checkpoint**: All user stories should now be independently functional.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [ ] T028 [P] Update `README.md` with project purpose, build, and install instructions
- [ ] T029 [P] Verify all success criteria in `spec.md` are measurable and add any missing metrics to tests
- [ ] T030 Run `cargo test && cargo clippy` and fix warnings
- [ ] T031 [P] Validate `quickstart.md` by following its build and run steps
- [ ] T032 Update `AGENTS.md` if technology choices changed during implementation

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion — BLOCKS all user stories
- **User Stories (Phase 3–5)**: All depend on Foundational phase completion
  - User stories can then proceed in parallel (if staffed)
  - Or sequentially in priority order (P1 → P2)
- **Polish (Phase 6)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational — No dependencies on other stories
- **User Story 2 (P1)**: Can start after Foundational — Depends on popup window existing from US1, but countdown can be developed and tested independently by mocking the window state
- **User Story 3 (P2)**: Can start after Foundational — Wraps the daemon in service infrastructure; independent of US2

### Within Each User Story

- Tests (if included) MUST be written and FAIL before implementation
- Models/state before services
- Core logic before UI wiring
- Story complete before moving to next priority

### Parallel Opportunities

- All Setup tasks marked [P] can run in parallel
- T005/T006/T007 in Foundational can run in parallel before T008/T009
- T014 (popup skeleton) and T017 (countdown test) can run in parallel with daemon work
- T023 (systemd unit) and T024 (signal handling) can run in parallel
- Documentation tasks in Polish can run in parallel

---

## Parallel Example: User Story 1

```bash
# Launch all US1 implementation tasks that can run in parallel:
# - T011 daemon scheduling loop
# - T012 CLI daemon subcommand
# - T013 single-instance lock
# - T014 popup window skeleton
# Then wire them together in T015 and T016.
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (timer logic tested)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: Test User Story 1 independently
5. Deploy/demo if ready

### Incremental Delivery

1. Complete Setup + Foundational → Foundation ready
2. Add User Story 1 → Test independently → Deploy/Demo (MVP!)
3. Add User Story 2 → Test independently → Deploy/Demo
4. Add User Story 3 → Test independently → Deploy/Demo
5. Each story adds value without breaking previous stories

### Parallel Team Strategy

With multiple developers:

1. Team completes Setup + Foundational together
2. Once Foundational is done:
   - Developer A: User Story 1 (daemon + popup open/close)
   - Developer B: User Story 2 (countdown display)
   - Developer C: User Story 3 (systemd service + signals)
3. Stories complete and integrate independently

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable and testable
- Verify tests fail before implementing
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
- Avoid: vague tasks, same file conflicts, cross-story dependencies that break independence
