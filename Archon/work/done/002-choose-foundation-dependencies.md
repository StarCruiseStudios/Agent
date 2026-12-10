# 002: Choose the foundation's third-party dependencies

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | Root `Cargo.toml` |
| Requirements | None |
| Depends on | 001 |
| Created | 2026-12-10 |
| Started | 2026-12-10 |
| Completed | 2026-12-10 |

## Task

Bring the user a proposal for every third-party crate milestone 1 needs, record the user's choices, and add them to `[workspace.dependencies]`. Every later milestone 1 task builds on these choices, and AGENTS.md forbids adding a dependency without the user's agreement.

## Implementation details

For each item, propose one crate with a short reason and at most one alternative, and check the current version and its minimum Rust version before proposing it.

| Need | Named by the design | Used by |
|---|---|---|
| SQLite binding | SQLite (`005-design/storage.md`) | 005 |
| LanceDB | Lance through the LanceDB library | 007 |
| lance-graph, and DataFusion if it needs it directly | lance-graph | 008 |
| ONNX Runtime binding | The ONNX Runtime (`005-design/model-access.md`) | 014 |
| Async runtime and cancellation | tokio | 008 to 018 |
| Content hash for sealed files | Not named | 006 |
| Compression for archive files | Not named | 006 |
| Serialization and the configuration file's format | Not named | 009, 010 |
| Error enums | Not named (`thiserror` is proposed in AGENTS.md) | All |
| Test doubles | Not named (`mockall` is proposed in AGENTS.md) | All |
| Logging | Not named (see "Not decided yet" in AGENTS.md) | All |
| Command line parsing for `archon` | Not named | 018 |
| Temporary directories in tests | Not named | All |
| Pattern matching for secret rules | Not named | 016 |
| Restricting a named pipe to the user's account on Windows | Not named | 010 |

`[workspace.package] rust-version` is 1.85. Raise it if a chosen crate needs more.

The user approved the proposal on 2026-12-10, with `lancedb` 0.40.0 and `lance-graph` main. The decisions are listed under "Decisions recorded" in `docs/status.md`.

## Open questions

None.

## Acceptance criteria

- [x] Every row above has a decision from the user, recorded with its date under "Decisions recorded" in `docs/status.md`.
- [x] Each chosen crate is listed once in `[workspace.dependencies]` with its version and features.
- [x] The "Not decided yet" section of AGENTS.md no longer lists anything that was decided here, and the proposed rules it settles are marked as confirmed.
- [x] The checks in AGENTS.md pass.

## Progress

- 2026-12-10: Task started. Checked versions on crates.io and brought the user a proposal.
- 2026-12-10: The user approved it. Added the crates to `Cargo.toml`, updated `AGENTS.md`, `README.md`, and `docs/status.md`, and set `rust-version` to 1.95 rather than the proposed 1.92, because `sysinfo` 0.39.6, which Lance brings in, needs it. All criteria checked: the dependencies resolve in a scratch crate to Lance 13.0.0, DataFusion 54.2.0, and Arrow 58.4.2, and fmt, clippy, and test pass on the workspace.

## Handoff

No crate uses the new dependencies yet, so none of them has been compiled here.

- Task 005 and later add each dependency to a member with `{ workspace = true }`, with any further features it needs.
- Task 007 needs `protoc` on `PATH` before Lance will build. It was not installed on this machine on 2026-12-10.
- Task 010 must confirm that `interprocess` can restrict a pipe to the user's account without `unsafe`.
- Task 014 chooses the tokenizer with the embedding model. `ort` downloads the ONNX Runtime at build time by default.
