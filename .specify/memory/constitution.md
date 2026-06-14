<!--
Sync Impact Report
- Version change: 0.0.0 → 0.1.0
- Added sections: Core Principles (all five), Additional Constraints, Development Workflow, Governance
- Removed sections: none
- Modified principles: none (initial fill)
- Templates requiring updates:
  - .specify/templates/plan-template.md ✅ no constitution-specific agent references to update
  - .specify/templates/spec-template.md ✅ no outdated references found
  - .specify/templates/tasks-template.md ✅ no outdated references found
  - .specify/templates/agent-file-template.md ✅ no outdated references found
  - .specify/templates/checklist-template.md ✅ no outdated references found
- Follow-up TODOs:
  - TODO(RATIFICATION_DATE): original adoption date is unknown; set to project creation date when known
-->

# 20-20-20 Pop-up Reminder Constitution

## Core Principles

### I. Rust by Default

All production code for this project is written in Rust. Rust is the primary language for the daemon, the GUI pop-up, tests, and build tooling unless a different language is explicitly justified and documented.

Rationale: Rust gives memory safety without a garbage collector, produces small native binaries, and is a natural fit for a lightweight Linux background service and GUI utility. A single language keeps the toolchain, dependency tree, and mental model simple.

### II. No File Deletion Without Explicit Permission

No tool, script, or automated process may delete, truncate, or otherwise destroy user files, source files, build artifacts, or configuration files without first receiving explicit permission from the user. "Explicit permission" means an affirmative response to a direct, unambiguous prompt that names what will be deleted and why, or a user-initiated command whose sole purpose is deletion.

Rationale: Accidental data loss is catastrophic and irreversible. This rule applies to AI agents, build scripts, cleanup helpers, test harnesses, and extension hooks. The only safe delete is one the user clearly requested.

### III. Lightweight and Minimal Dependencies

The application must stay lightweight. Binary size, memory use, startup time, and dependency count are all budgeted. Prefer the standard library and small, well-maintained crates. Avoid heavy UI frameworks or runtime environments that pull in large transitive dependencies.

Rationale: The feature is described as a "lightweight linux application" and a background service. Every extra dependency increases compile time, attack surface, installation size, and long-term maintenance burden.

### IV. Test-First for Core Behavior

Core timer and scheduling behavior is developed test-first. Tests for the 20-minute interval, the 20-second countdown, and the auto-close behavior are written before or alongside the implementation. GUI shell tests may follow the core logic, but the timer correctness is non-negotiable.

Rationale: Timer drift and missed reminders are hard to notice in manual testing. Automated tests make the time-based contract explicit and protect against regressions in scheduling logic.

### V. Background Service That Respects the User Session

The reminder runs as a user-level background service and integrates cleanly with the desktop session. It starts on session login, does not require root privileges for normal operation, and degrades gracefully when the display server is unavailable.

Rationale: A user-level service is the right scope for an eye-care reminder. Requiring root or system-wide installation would make the tool heavier and riskier than necessary.

## Additional Constraints

- Target platform: Linux desktop environments with X11 or Wayland support.
- Build system: Cargo and standard Rust tooling.
- Packaging: Provide a simple systemd user-unit for auto-start, but keep manual launch as an option.
- Licensing: Code is open source; document the chosen license in the repository root.

## Development Workflow

- Each feature is specified under `specs/` before implementation.
- Changes are made on feature branches named with the configured numbering scheme.
- All code is reviewed against this constitution before merge.
- Tests run via `cargo test` and must pass before a feature is considered complete.
- Documentation (README, quickstart, and in-code docs) is updated with each meaningful change.

## Governance

This constitution is the highest authority for project decisions. It supersedes individual preferences, dependencies, and tooling defaults.

- Amendments require an updated constitution file, a version bump, and a short rationale.
- Versioning follows semantic versioning: MAJOR for breaking governance changes, MINOR for new principles or sections, PATCH for wording and typo fixes.
- Compliance is checked during planning and code review.
- Any exception must be documented in the implementation plan with the reason the simpler alternative was rejected.

**Version**: 0.1.0 | **Ratified**: TODO(RATIFICATION_DATE) | **Last Amended**: 2026-06-14
