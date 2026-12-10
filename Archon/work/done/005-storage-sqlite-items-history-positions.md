# 005: Storage items, relations, history, and positions in SQLite

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-storage` |
| Requirements | STO-3 (first criterion), STO-5, STO-7, STO-10 |
| Depends on | 004 |
| Created | 2026-12-10 |
| Started | 2026-12-10 |
| Completed | 2026-12-10 |

## Task

Put the SQLite engine behind the interface for the namespaces it keeps, and write the contract test suite that every engine for items must pass.

## Implementation details

Read the "Capabilities", "Engines behind the interface", and "Atomic writes and positions in Lance" sections of `../ideas/dream/005-design/storage.md`.

- SQLite keeps the items of the Collect, Approve, Exposure, Measurement, and runtime namespaces, and the position sequence of every namespace, including those kept in Lance.
- **Items.** Typed entries with fields, and an ID that is never reused. An item kind may declare an identity key. Inserting an item whose key is present returns the existing item and adds nothing.
- **Relations.** Typed links between two or more items, with fields. A relation may refer to an item in a namespace beneath its own.
- **History.** Every write is an insert. A revision is a new row with the time it was recorded. A read returns the current state, or the state as of an earlier recorded time. An item can carry the period in which it held, kept apart from the time it was recorded. Never run an `UPDATE` or `DELETE` on an item or relation row.
- **Positions.** Every write to a namespace has a position in one increasing sequence for that namespace, and a reader asks for every write after a position it holds.
- **Atomic writes.** A group of writes to one namespace becomes visible all at once or not at all.
- Recorded times come from an injected clock (12.5).
- Write the shared contract suite (7.7) so task 007 runs it against Lance unchanged.
- **Choices made while building** (inside `archon-storage`, or where no requirement settles them):
  - The handle traits are async and return `StorageFuture`, so the Lance engine can implement them without blocking. A write group is a value, `WriteGroup`, submitted in one call.
  - An identity key is a list of text parts, unique among the items of one kind in one namespace.
  - An item's or relation's ID is the position of its first revision.
  - A group's writes share one recorded time, which is never earlier than that of the write before, so a clock that goes back cannot change an earlier state.
  - A revision replaces fields and period whole. A relation's kind and members never change.
  - A relation may link items of its own namespace, which must exist, or of a namespace beneath it, which are not checked for existence.
  - `ServiceStorage::open` takes the `Clock`.

## Open questions

- None beyond those of 002 and 004.

## Acceptance criteria

- [x] STO-3, first criterion: inserting an item whose identity key is present returns the existing item and leaves the namespace unchanged, for every item kind that declares a key.
- [x] STO-5, first criterion: a test over every write operation shows that no row is updated in place or deleted.
- [x] STO-5, second criterion: a read as of every earlier recorded time in a sequence of revisions returns the state that held at that time, including before the first write.
- [x] STO-7: every write has a position in one increasing sequence per namespace, and reading from a position returns every write after it and none at or before it, tested at the start, in the middle, and at the last position.
- [x] STO-10: a group that fails at each of its writes leaves the namespace as it was, and no read sees part of a group.
- [x] The contract suite runs against the SQLite engine for every namespace SQLite keeps.

## Progress

- 2026-12-10: Started. Read the design and the storage crate.
- 2026-12-10: Built the item, relation, history, position, and write group types, the async handle contracts, and the SQLite engine in `crates/storage/src/sqlite/`. Wrote the contract suite in `crates/storage/src/contract/`. Enabled `rusqlite`'s `fallible_uint` feature. A test found that concurrent first writes to a new database failed with "database is locked" while switching to write-ahead logging, which SQLite does not retry itself, so the engine now does. All six criteria checked. `cargo fmt`, `clippy`, and `test` pass on Windows. Linux and macOS were not tested.

## Handoff

For tasks 006 to 008:

- Task 007 adds `Link` and `Analyze` to `ENGINE_NAMESPACES` in `src/contract/fixture.rs` and dispatches them in `NamespaceLocation` in `src/namespace_handle.rs`, which today returns `EngineUnavailable` for them. It then removes that error variant and the test that expects it.
- Task 007 also keeps the position sequence of Link's and Analyze's namespaces in SQLite, with the commit rule in the design. Nothing does that yet.
- Task 008 drops a namespace's contents. IDs and positions come from the `revision` table, and the SQLite tables refuse `DELETE`, so a drop must remove the database file or its tables and must keep IDs and positions from being reused.
