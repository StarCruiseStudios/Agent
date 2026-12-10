# 003: Check crate dependencies automatically

| Field | Value |
|---|---|
| Milestone | None (tooling) |
| Crates | A new test-only crate |
| Requirements | None directly. It guards STO-9, MDA-1, and principle 19. |
| Depends on | 002 |
| Created | 2026-12-10 |
| Started | 2026-12-10 |
| Completed | 2026-12-10 |

## Task

Add a test, run by `cargo test --workspace`, that fails when a crate breaks the dependency rules in `docs/architecture.md`. Cargo rejects cycles but accepts an edge that points up or sideways, so today the rules rest on agents reading the table.

## Implementation details

- Read the dependency graph from `cargo metadata --format-version 1`, and check it against the table in `docs/architecture.md#crate-dependencies`, encoded once in the test.
- Check three kinds of rule:
  - **Allowed edges.** Every `archon-*` dependency of every workspace member is marked in the table.
  - **Engine libraries.** Only `archon-storage` depends, directly or transitively through a workspace crate, on the storage engine crates chosen in 002 (STO-9).
  - **Model and network access.** `archon-collect` never depends on `archon-model-access` (COL-6), and only `archon-model-access` depends on a crate that starts processes for model calls or opens network connections (MDA-1). The list of such crates is kept next to the table.
- Keep the checking logic a pure function from a dependency graph to a list of violations, so it can be tested with built graphs.
- Place it in a test-only workspace member such as `tools/architecture-check` with `publish = false`. Adding a member and its location is visible outside one crate, so confirm the location with the user.
- Decided by the user on 2026-12-10: the check is a test-only crate at `tools/architecture-check`, not an `xtask` command.
- Chosen within the crate: only declared dependencies are read (`--no-deps`), of every kind and target. A crate that reaches an engine through another workspace member is covered because that member is reported. The engine and network crate lists are in `src/rules.rs`, beside the encoded table.

## Open questions

None.

## Acceptance criteria

- [x] The check passes on the current workspace.
- [x] Table-driven tests on built graphs show it reports every kind of violation: an unmarked `archon-*` edge for every pair the table leaves unmarked, an engine crate reached from a crate other than `archon-storage`, a model or network crate reached from a crate other than `archon-model-access`, and `archon-collect` reaching `archon-model-access`.
- [x] A test shows the check reports nothing on a graph that keeps every rule.
- [x] `docs/architecture.md` and AGENTS.md say that the check enforces the table.

## Progress

- 2026-12-10: Added `tools/architecture-check` to the workspace, with the rules, the check, and 8 tests, and documented it in `docs/architecture.md`, `AGENTS.md`, and `README.md`. All acceptance criteria checked. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` passed on Windows; Linux and macOS were not run.

## Handoff

When a task adds a crate that opens network connections, starts processes, or is a storage engine, add it to the lists in `tools/architecture-check/src/rules.rs`. A change to the table in `docs/architecture.md` needs the same change there.
