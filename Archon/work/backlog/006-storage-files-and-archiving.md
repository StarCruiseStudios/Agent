# 006: Storage files, sealing, and archiving

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-storage` |
| Requirements | STO-1, STO-2 |
| Depends on | 004 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Build the file capability: files that are written once or only grow at their end, sealing with a content hash, and archiving sealed files into compressed archive files without any change a step can see.

## Implementation details

Read the "Capabilities" and "Files" sections of `../ideas/dream/005-design/storage.md`.

- A file is written once, or grows only by appending to its end. A file that has stopped growing is sealed with a content hash.
- Record files are written uncompressed and named by the ID of the item that refers to them.
- Archiving moves sealed files into compressed archive files and records the new location inside the interface. The location is the interface's bookkeeping and is not part of any item. An original is removed only after its archived copy matches the sealed hash.
- Reading through the interface returns the same bytes whether the file is archived or not.
- The hash and compression crates come from 002.

## Open questions

- What starts archiving (a schedule, a size, or a request) is not in the design. It is a job trigger, so ask before choosing.

## Acceptance criteria

- [ ] STO-1: the bytes of every sealed file match its content hash after sealing, after archiving, and after reading it back from the archive.
- [ ] STO-1: a file that is not sealed can only grow at its end, and no operation writes over earlier bytes. Test every write operation the interface offers.
- [ ] STO-2: reading an archived file returns the same bytes as before it was archived, for an empty file, a one-byte file, and a file larger than any internal buffer.
- [ ] STO-2: archiving changes no item and no relation.
- [ ] STO-2: an original is not removed when its archived copy does not match the sealed hash, tested by corrupting the copy.

## Progress

Not started.

## Handoff

Not started.
