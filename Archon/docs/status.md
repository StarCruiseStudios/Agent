# Delivery status

This file tracks where the build stands against the milestones in `../ideas/dream/006-delivery/milestones.md`. The tasks that do the work are in [../work/](../work/README.md). Update it whenever a technical requirement starts passing or a milestone changes state. A milestone's state is one of **Not started**, **In progress**, or **Passed**, and it is **Passed** only when every criterion in it passes.

## Current milestone

**Milestone 0, the first experiment.** Its result has not been recorded here. Milestone 1 begins only once the user judges that the assumption holds. Task 001 in [../work/](../work/README.md) records that judgment and settles what milestone 1 has to pass, and tasks 002 to 018 build milestone 1.

The workspace scaffold (crates, binaries, and the desktop app shell, with no behavior) was created on 2026-12-10. It passes no technical requirement.

## Milestones

| Milestone | Subject | State | Technical requirements | End-to-end check |
|---|---|---|---|---|
| 0 | The first experiment, by hand | Not recorded | | |
| 1 | Foundation: storage, runtime host, model access | Not started | STO-1 to STO-10, RUN-1 to RUN-5, MDA-1 to MDA-5 | Not passing |
| 2 | Collect, for Claude Code | Not started | CLD-1 to CLD-6 | Not passing |
| 3 | Link | Not started | LKD-1 to LKD-6 | Not passing |
| 4 | Analyze | Not started | AZD-1 to AZD-7 | Not passing |
| 5 | Approve and the user surface | Not started | APD-1 to APD-5, USD-1 to USD-4 | Not passing |
| 6 | Exposure, for Claude Code | Not started | EXD-1 to EXD-6 | Not passing |
| 7 | Measurement, for Claude Code | Not started | MSD-1 to MSD-4 | Not passing |
| 8 | Codex and Cursor | Not started | CLD, EXD, and MSD for both platforms, and PLT-2 | Not passing |

## Technical requirements passing

List each technical requirement here once every one of its acceptance criteria has a passing test, with the test that proves each criterion.

None yet.

## Decisions recorded

Record here each decision the user makes about the implementation that the design does not hold, such as a chosen crate or the answer to an open point in [architecture.md](architecture.md), with its date.

None yet.
