# 003: Check crate dependencies automatically

| Field | Value |
|---|---|
| Milestone | None (tooling) |
| Crates | A new test-only crate |
| Requirements | None directly. It guards STO-9, MDA-1, and principle 19. |
| Depends on | 002 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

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

## Open questions

- Where the check lives, and whether it is a test crate or an `xtask` command.

## Acceptance criteria

- [ ] The check passes on the current workspace.
- [ ] Table-driven tests on built graphs show it reports every kind of violation: an unmarked `archon-*` edge for every pair the table leaves unmarked, an engine crate reached from a crate other than `archon-storage`, a model or network crate reached from a crate other than `archon-model-access`, and `archon-collect` reaching `archon-model-access`.
- [ ] A test shows the check reports nothing on a graph that keeps every rule.
- [ ] `docs/architecture.md` and AGENTS.md say that the check enforces the table.

## Progress

Not started.

## Handoff

Not started.
