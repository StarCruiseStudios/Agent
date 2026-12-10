# 007: Storage items and search in Lance

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-storage` |
| Requirements | STO-5, STO-6 (third criterion), STO-7, STO-10 |
| Depends on | 005 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Put Lance, through the LanceDB library, behind the interface for the Link and Analyze namespaces, with search, and make writes across several Lance tables atomic through positions held in SQLite.

## Implementation details

Read the "Engines behind the interface", "Atomic writes and positions in Lance", and "History in Lance" sections of `../ideas/dream/005-design/storage.md`.

- Lance keeps the items and relations of the Link and Analyze namespaces as Lance tables, with their embeddings.
- Lance commits each table on its own. The interface gives each write its position in the namespace's sequence, held in SQLite, and commits that position only after every table in the group has taken its writes. A read sees only writes at or before the last committed position.
- Lance's own version history is not Archon's history. Every revision is a row, so compaction and version cleanup can run without losing a revision.
- **Search.** Similarity search over embeddings, each labeled with the model that produced it. Full-text search over item fields and file content. A search can combine the two and be narrowed by item fields or by relations.
- Run task 005's contract suite against Lance.

## Open questions

- None beyond those of 002.

## Acceptance criteria

- [ ] The contract suite from 005 passes against the Lance engine for the Link and Analyze namespaces.
- [ ] STO-5, third criterion: after compaction and version cleanup of every Lance table, every revision can still be read.
- [ ] STO-10: a group that fails after some of its tables have committed is not visible to any read, and the namespace reads as it was before the group.
- [ ] STO-7 holds for the Lance namespaces through positions held in SQLite.
- [ ] STO-6, third criterion: every stored embedding names the model that produced it, and storing one without a model is refused.
- [ ] Similarity search, full-text search, a combined search, and each kind of narrowing return the expected items, each tested on its own.

## Progress

Not started.

## Handoff

Not started.
