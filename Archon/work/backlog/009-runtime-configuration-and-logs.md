# 009: Runtime configuration and logs

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-runtime` |
| Requirements | DAT-1 (logs stay local), supports RUN-2 and MDA-2 |
| Depends on | 001, 002 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Read the configuration file from the Archon data directory into typed settings, and write the service's logs to the data directory.

## Implementation details

Read the "Configuration and logs" section of `../ideas/dream/005-design/runtime.md`, and the configuration that `model-access.md` and `collect.md` mention.

- The configuration file lives in the data directory. The design names these settings: each supported platform's session store location, the schedules of scheduled jobs, whether the service starts at logon, a model to use in place of a use's default, the limits on judgment calls and replays, and how many calls and replay runs run at once.
- Settings that belong to a later milestone's component, such as Collect's file patterns or Exposure's size caps, are added by that milestone's tasks, not here.
- Parse the file into typed values at the edge, and report each invalid value with its location (17.1). A missing file means defaults.
- Logs go to the data directory and never leave the machine. Never log a secret or session content (13.6).

## Open questions

- The file's format and the default for every setting are not in the design. The format is chosen in 002. Ask the user for each default.
- Logging approach: see "Not decided yet" in AGENTS.md, settled in 002.

## Acceptance criteria

- [ ] Every setting named above parses from the file, and a missing file gives the agreed defaults.
- [ ] Table-driven tests show that every kind of invalid value is reported with its location, and none is silently replaced by a default.
- [ ] Logs are written only under the data directory.

## Progress

Not started.

## Handoff

Not started.
