# 011: Runtime job runner

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-runtime` |
| Requirements | RUN-1 (second criterion), RUN-2 (second criterion) |
| Depends on | 005, 009 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Build the job runner that starts each component's work, keeps one writer per namespace, and resumes every job from its last position after a restart.

## Implementation details

Read the "Job runner" section of `../ideas/dream/005-design/runtime.md`, and INC-1 in `../ideas/dream/004-requirements/incremental.md`.

- A component registers its jobs. Each job has one trigger: **change beneath** (a namespace the component can read has writes after the job's last position), **schedule** (a time or interval from the configuration), or **request** (a request from the queue in task 012, or a command from the user through the CLI or the desktop app).
- A job that writes a namespace runs alone in that namespace. Jobs that only read run alongside any other job.
- The position each job last read is the component's own knowledge, kept in its own namespace, and it survives a restart.
- Every job is a task with an owner that can cancel and await it (12.4), and cancellation passes through (12.3). Time comes from an injected clock and scheduler (12.5).
- The runner holds no knowledge of any step. Test it with jobs defined in the tests.

## Open questions

- None beyond those of 001 and 002.

## Acceptance criteria

- [ ] RUN-1, second criterion: with many writing jobs registered on one namespace and triggered together, a test shows that at most one runs at any time, while reading jobs run alongside them.
- [ ] RUN-2, second criterion: after a restart at each point in a job's work, the job resumes from its last committed position, and no write beneath it is skipped or taken in twice.
- [ ] Each kind of trigger starts its job, and only its job, tested on its own.
- [ ] Stopping the runner cancels and awaits every running job.

## Progress

Not started.

## Handoff

Not started.
