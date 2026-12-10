# 005: Storage items, relations, history, and positions in SQLite

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-storage` |
| Requirements | STO-3 (first criterion), STO-5, STO-7, STO-10 |
| Depends on | 004 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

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

## Open questions

- None beyond those of 002 and 004.

## Acceptance criteria

- [ ] STO-3, first criterion: inserting an item whose identity key is present returns the existing item and leaves the namespace unchanged, for every item kind that declares a key.
- [ ] STO-5, first criterion: a test over every write operation shows that no row is updated in place or deleted.
- [ ] STO-5, second criterion: a read as of every earlier recorded time in a sequence of revisions returns the state that held at that time, including before the first write.
- [ ] STO-7: every write has a position in one increasing sequence per namespace, and reading from a position returns every write after it and none at or before it, tested at the start, in the middle, and at the last position.
- [ ] STO-10: a group that fails at each of its writes leaves the namespace as it was, and no read sees part of a group.
- [ ] The contract suite runs against the SQLite engine for every namespace SQLite keeps.

## Progress

Not started.

## Handoff

Not started.
