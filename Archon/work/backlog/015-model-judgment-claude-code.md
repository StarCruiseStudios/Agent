# 015: Judgment through the Claude Code command line

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-model-access` |
| Requirements | MDA-5 (first criterion) |
| Depends on | 013, 016 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Add the judgment provider for Claude Code: run its command line tool in non-interactive mode, in the gateway's own working directory, with every tool that changes files or runs commands turned off, and check each reply against a defined shape.

## Implementation details

Read the "Judgment through platform command line tools" section of `../ideas/dream/005-design/model-access.md`.

- The call runs in a working directory of its own inside the data directory, never in one of the user's projects.
- Every tool that changes files or runs commands is off, so the call reads only what the gateway gives it.
- The call asks for a reply in a defined shape. A reply that does not match is retried a set number of times and then recorded as a failed call.
- Input passes through secret removal (task 016) before it is sent.
- A call through the tool is an agent session, which Collect records from milestone 2 on. The working directory is how Archon's own calls are told apart from the user's work.
- Codex arrives with milestone 8. Keep the provider trait free of anything specific to Claude Code.
- Tests run against a stand-in executable that behaves like the tool, so no test needs a subscription. One manual check against the real tool is recorded in Progress.

## Open questions

- The number of retries is not in the design. Ask.

## Acceptance criteria

- [ ] MDA-5, first criterion: every judgment call runs in the gateway's own working directory, checked by the stand-in.
- [ ] The tool is started with every file-changing and command-running tool turned off, checked by the stand-in.
- [ ] A reply that matches its shape is returned, one that does not is retried the set number of times, and then a failed call is recorded.
- [ ] The tool's exit with an error, a hang that is cancelled, and a missing tool each return a typed failure.
- [ ] A manual call against the real Claude Code tool succeeded, recorded in Progress with the tool's version.

## Progress

Not started.

## Handoff

Not started.
