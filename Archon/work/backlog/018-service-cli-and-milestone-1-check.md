# 018: Service, CLI, and the milestone 1 end-to-end check

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-service`, `archon-cli` |
| Requirements | RUN-1, RUN-2, RUN-4, RUN-5 as task 001 decided, and the milestone 1 end-to-end check |
| Depends on | 003, 008, 010, 012, 014, 015, 017 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Compose the foundation in the service, give the `archon` command its milestone 1 commands, and pass milestone 1.

## Implementation details

Read the "Processes", "Handles", and "Starting and stopping" sections of `../ideas/dream/005-design/runtime.md`, and milestone 1 in `../ideas/dream/006-delivery/milestones.md`.

- **Service.** The composition root. It opens every write handle, gives each component only the handles STO-4 allows, registers jobs, serves the IPC channels, and on start resumes every job from its last position before taking new work. Installing hooks and the catch-up scan of platform session stores arrive with Collect in milestone 2.
- **CLI.** `archon start`, `archon stop`, `archon status`, and `archon models uses`. `archon start` starts the service as its own process, and `archon stop` stops it. Nothing in the CLI sends user input.
- **Start at logon.** When the configuration asks for it, a per-user scheduled task on Windows, a systemd user unit on Linux, or a launchd agent on macOS.
- **End-to-end check.** The service starts and stops, a namespace is written and read through the interface with no network connection, and a registered model call is made and recorded through the gateway.
- When this task is done, update `docs/status.md` to mark milestone 1 passed only if every criterion of every technical requirement it lists passes, as task 001 decided.

## Open questions

- None beyond those of 001.

## Acceptance criteria

- [ ] `archon start` starts the service, `archon status` reports it running, and `archon stop` stops it, on each platform. Say which platforms were not tested.
- [ ] `archon models uses` lists every registered use with its reason.
- [ ] Turning on start at logon installs the per-user entry for the platform, and turning it off removes it.
- [ ] RUN-1, first criterion: no process other than the service holds a write handle, checked across every binary.
- [ ] The milestone 1 end-to-end check passes and is automated as a test, apart from any manual part recorded in Progress.
- [ ] Every criterion of STO-1 to STO-10, RUN-1 to RUN-5, and MDA-1 to MDA-5 passes, or is handled as task 001 decided, and `docs/status.md` says so.

## Progress

Not started.

## Handoff

Not started.
