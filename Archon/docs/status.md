# Delivery status

This file tracks where the build stands against the milestones in `../ideas/dream/006-delivery/milestones.md`. The tasks that do the work are in [../work/](../work/README.md). Update it whenever a technical requirement starts passing or a milestone changes state. A milestone's state is one of **Not started**, **In progress**, or **Passed**, and it is **Passed** only when every criterion in it passes.

## Current milestone

**Milestone 1, the foundation.** The user judged on 2026-12-10 that the assumption milestone 0 tests holds. Tasks 002 to 018 in [../work/](../work/README.md) build milestone 1.

The workspace scaffold (crates, binaries, and the desktop app shell, with no behavior) was created on 2026-12-10. It passes no technical requirement.

## Milestones

| Milestone | Subject | State | Technical requirements | End-to-end check |
|---|---|---|---|---|
| 0 | The first experiment, by hand | Passed | | |
| 1 | Foundation: storage, runtime host, model access | In progress | STO-1, STO-2, STO-3 (1), STO-4, STO-5, STO-6 (3), STO-7 to STO-10, RUN-1, RUN-2 (2), RUN-3, RUN-4, MDA-1 to MDA-3, MDA-4 (1), MDA-5 (1) | Not passing |
| 2 | Collect, for Claude Code | Not started | CLD-1 to CLD-6, STO-3 (2), RUN-2 (1), RUN-5, MDA-5 (2) | Not passing |
| 3 | Link | Not started | LKD-1 to LKD-6, STO-6 (1) | Not passing |
| 4 | Analyze | Not started | AZD-1 to AZD-7, STO-6 (2), MDA-4 (2) | Not passing |
| 5 | Approve and the user surface | Not started | APD-1 to APD-5, USD-1 to USD-4 | Not passing |
| 6 | Exposure, for Claude Code | Not started | EXD-1 to EXD-6 | Not passing |
| 7 | Measurement, for Claude Code | Not started | MSD-1 to MSD-4 | Not passing |
| 8 | Codex and Cursor | Not started | CLD, EXD, and MSD for both platforms, and PLT-2 | Not passing |

A number in parentheses is a single acceptance criterion, counted in order under its requirement.

## Technical requirements passing

List each technical requirement here once every one of its acceptance criteria has a passing test, with the test that proves each criterion.

| Requirement | Tests, in `crates/storage` |
|---|---|
| STO-4 | Both criteria: `sto_4_each_component_gets_only_the_handles_the_access_table_allows` |

STO-3 (1), STO-5 (1 and 2), STO-7, and STO-10 have passing tests for the five namespaces that SQLite keeps. They are listed here once task 007 runs the same contract suite against Lance for Link and Analyze.

## Decisions recorded

Record here each decision the user makes about the implementation that the design does not hold, such as a chosen crate or the answer to an open point in [architecture.md](architecture.md), with its date.

- 2026-12-10: Milestone 0's assumption holds, in the user's judgment.
- 2026-12-10: An acceptance criterion that needs a later milestone's component moves to that milestone. This covers STO-3 (2), STO-6 (1) and (2), RUN-2 (1), RUN-5, MDA-4 (2), and MDA-5 (2). The change is made in `../ideas/dream/006-delivery/`.
- 2026-12-10: SQLite is bound by `rusqlite` with SQLite bundled.
- 2026-12-10: `lancedb` 0.40.0 with `lance-graph` pinned to a commit on its main branch, so both use Lance 13. The newest releases of the two use different Lance versions.
- 2026-12-10: DataFusion is added only when a task needs it directly, at the version Lance resolves to. A tokenizer is chosen with the embedding model in task 014.
- 2026-12-10: The ONNX Runtime is bound by `ort` 2.0.0-rc.15.
- 2026-12-10: The async runtime is `tokio`, with `tokio-util` for cancellation and task tracking.
- 2026-12-10: Content hashes use `blake3`, and archive files use `zstd`.
- 2026-12-10: Serialization uses `serde`, with `serde_json` for IPC. The configuration file is TOML, read with `toml`.
- 2026-12-10: Error enums use `thiserror`, and test doubles use `mockall`.
- 2026-12-10: Logging uses `tracing`, `tracing-subscriber`, and `tracing-appender`. Only each binary's `main` installs a subscriber.
- 2026-12-10: The command line is parsed with `clap`, tests use `tempfile` for temporary directories, and secret rules use `regex`.
- 2026-12-10: Named pipes are restricted through `interprocess`, since the workspace forbids `unsafe_code`.
- 2026-12-10: The data directory is found with `dirs` and defaults to `%LOCALAPPDATA%\Archon` on Windows, `$XDG_DATA_HOME/archon` (else `~/.local/share/archon`) on Linux, and `~/Library/Application Support/Archon` on macOS.
- 2026-12-10: `protoc` is a prerequisite that the developer installs.
- 2026-12-10: The minimum Rust version is 1.95, which a dependency of Lance needs.
- 2026-12-10: Approve reads Analyze and Collect, not Link. `../ideas/dream/005-design/storage.md` was updated to say so.
- 2026-12-10: Only the runtime host opens its own namespace. Other components, model access included, go through the runtime host.
