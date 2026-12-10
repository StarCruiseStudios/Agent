# 001: Open milestone 1

| Field | Value |
|---|---|
| Milestone | 0 |
| Crates | None |
| Requirements | None |
| Depends on | None |
| Created | 2026-12-10 |
| Started | 2026-12-10 |
| Completed | 2026-12-10 |

## Task

Record the result of milestone 0 and settle, with the user, what milestone 1 has to pass, so that work on the foundation can begin. No code is written in this task.

## Implementation details

- Milestone 0 (`../ideas/dream/006-delivery/experiment.md`) is run by hand. The full build begins with milestone 1 only once the user judges that its assumption holds.
- Milestone 1 (`../ideas/dream/006-delivery/milestones.md`) lists STO-1 to STO-10, RUN-1 to RUN-5, and MDA-1 to MDA-5. Several of their acceptance criteria can only be checked once a later milestone's component exists:
  - STO-3, second criterion: collecting a session that has grown adds only its new events (Collect, milestone 2).
  - STO-6, first and second criteria: rebuilding Link's namespace from Collect's, and rebuilding Analyze's from Link's and Collect's (milestones 3 and 4).
  - RUN-2, first criterion: every session a platform still keeps is recorded by the catch-up scan (Collect, milestone 2).
  - RUN-5: a hook command run while the service is stopped (the hook command, milestone 2).
  - MDA-4, second criterion: every inference a model produced is stored with its call record (Analyze, milestone 4).
  - MDA-5, second criterion: the session record of a judgment call carries its working directory as a tag (Collect, milestone 2).
- Decided 2026-12-10: milestone 0 has been run and the user judges that its assumption holds.
- Decided 2026-12-10: each criterion listed above moves to the milestone that delivers the component it needs.
- Layer 006 is a Draft. A change to it is a design change, made only with the user's agreement and following `../ideas/dream/AGENTS.md`.

## Open questions

None.

## Acceptance criteria

- [x] `docs/status.md` records the user's judgment on milestone 0, with its date.
- [x] `docs/status.md` names milestone 1 as the current milestone, or this task records why it is not.
- [x] Each criterion listed above has an answer from the user, recorded in `docs/status.md`, and any change to layer 006 that the user agreed to has been made in `../ideas/dream/`.
- [x] Tasks 002 to 018 are updated to match the answers.

## Progress

- 2026-12-10: Started. Moved to `in-progress/` and asked the user both open questions.
- 2026-12-10: Recorded both answers. Updated `milestones.md` and `overview.md` in `../ideas/dream/006-delivery/`, `docs/status.md`, `AGENTS.md`, and tasks 005, 008, 011, 013, and 018. All criteria checked. Milestone 1 is current.

## Handoff

Nothing outstanding. Later milestones' tasks take the moved criteria as `milestones.md` lists them.
