# 017: Model call limits and concurrency

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-model-access` |
| Requirements | Supports MOD and MDA-2 |
| Depends on | 012, 013 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Enforce the configured limits on judgment calls and replays, and the limits on how many run at once, keeping usage in the runtime host's namespace.

## Implementation details

Read the "Limits" section of `../ideas/dream/005-design/model-access.md`.

- Limits cover the number of calls and the usage providers report, each over a period such as an hour or a day, for every use and for all uses together.
- Replays have limits of their own, apart from those on judgment calls.
- The configuration also sets how many judgment calls and how many replay runs run at once.
- A job whose next call would pass a limit waits until the period allows it. It does not fail.
- Usage against each limit is kept in the runtime host's namespace, so it survives a restart.
- Time comes from an injected clock, so tests move time forward without waiting.

## Open questions

- None beyond the defaults asked in 009.

## Acceptance criteria

- [ ] A call that would pass any one limit, per use or across all uses, waits until its period allows it, tested for calls and for reported usage.
- [ ] Replay limits and judgment limits are counted apart.
- [ ] No more calls run at once than the configured number, tested with many calls started together.
- [ ] Usage is still counted against its limit after a restart.
- [ ] A waiting call is cancelled cleanly.

## Progress

Not started.

## Handoff

Not started.
