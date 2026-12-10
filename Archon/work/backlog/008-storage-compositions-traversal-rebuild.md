# 008: Storage compositions, traversal, and rebuild

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-storage` |
| Requirements | STO-6, STO-9 |
| Depends on | 006, 007 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Let a step describe a read as a composition of operations that the interface carries out on whichever engines hold the data, including compositions that span engines. Add traversal and counts through lance-graph, and the rebuild capability.

## Implementation details

Read the "Operations", "Capabilities", and "Copies and rebuilding" sections of `../ideas/dream/005-design/storage.md`.

- **Operations.** Find items by field or identity key, follow relations, rank by similarity or text match, filter, and count. A step never writes a query in an engine's language (STO-9).
- **Traversal and counts.** Following relations across any number of hops, through every namespace the handle can read, and counting and grouping. lance-graph reads Lance tables as graph nodes and relationships. Compositions that reach SQLite namespaces are combined by the interface, such as following relations from Analyze's items to Collect's record items.
- **Rebuild.** Dropping a namespace's contents, and rebuilding its search indexes with a different embedding model.
- A composition can only reach namespaces the handle may read (STO-4).

## Open questions

- STO-6's first and second criteria need Link and Analyze. Task 001 settles how milestone 1 treats them.

## Acceptance criteria

- [ ] Every operation, alone and composed, returns the expected result on both engines.
- [ ] A traversal of zero, one, and several hops across Lance and SQLite namespaces returns the expected items.
- [ ] A composition that names a namespace the handle may not read is refused.
- [ ] STO-9: no public type or function of `archon-storage` exposes an engine, and moving a namespace's items to the other engine in a test changes no caller code.
- [ ] Rebuild drops a namespace's contents, and rebuilding its search indexes with another model labels every embedding with the new model.
- [ ] STO-6, first and second criteria: handled as task 001 decided.

## Progress

Not started.

## Handoff

Not started.
