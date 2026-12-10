# 004: Storage namespaces, handles, and the data directory

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-storage` |
| Requirements | STO-4, STO-8 |
| Depends on | 001, 002 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Build the public shape of the storage interface: the namespaces, the components that own them, the rule for which handles each component may open, and the data directory that holds every namespace. Later storage tasks put engines behind this shape.

## Implementation details

Read `../ideas/dream/005-design/storage.md` in full, and SEP-1 to SEP-4 in `../ideas/dream/004-requirements/separation.md`.

- **Namespaces.** One each for Collect, Link, Analyze, and Approve, one for Exposure, one for Measurement, and one for the runtime host's request queue and model usage. Model them as a closed enum.
- **Handles.** A write handle is given only for the caller's own namespace. A read handle is given only for namespaces beneath the caller. The design states these reads:

  | Component | Reads |
  |---|---|
  | Link | Collect |
  | Analyze | Link, Collect |
  | Approve | Analyze, Collect |
  | Exposure | Approve, Analyze, Collect |
  | Measurement | Approve, Analyze, Link, Collect |
  | User surface (desktop app) | Approve, Analyze, Measurement, Link, Collect, with no write handle |

- **Read-only processes.** The CLI, the hook command, the MCP server, and the desktop app open storage so that it can never return a write handle (RUN-1). Make this a separate entry point from the service's, so the type system rules a write handle out.
- **Read and write contracts.** Keep separate traits for reading and writing (8.3), and keep every engine type out of them (STO-9, 11.5).
- **Data directory.** The root is passed in, never found through a global. Each namespace gets one subdirectory. Nothing reaches the network.
- The capabilities themselves (items, files, search, and the rest) arrive in tasks 005 to 008. This task defines only what those need in order to attach to a handle.

## Open questions

- `storage.md` says a read handle is given for "any step beneath" the caller, which would let Approve read Link. The design's component table says Approve builds on Analyze and Collect only. Ask which rule the interface enforces before writing the access table.
- Can the runtime host's namespace be read by any component, for example by model access to keep usage against limits?

## Acceptance criteria

- [ ] STO-4: a table-driven test over every pair of component and namespace shows that a write handle is given only for the component's own namespace.
- [ ] STO-4: the same test shows that no handle of either kind is given for a namespace above the component, and a read handle is given for each namespace the access table allows.
- [ ] RUN-1 (in part): a test shows that storage opened from the read-only entry point gives no write handle for any namespace.
- [ ] STO-8: a test shows that every namespace's directory is inside the given data directory.
- [ ] No public signature of `archon-storage` contains an engine type.

## Progress

Not started.

## Handoff

Not started.
