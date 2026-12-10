# 012: Runtime request queue

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-runtime` |
| Requirements | RUN-3 |
| Depends on | 011 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Build the request queue that carries requests to a component from the components above it, kept in the runtime host's own namespace.

## Implementation details

Read the "Request queue" section of `../ideas/dream/005-design/runtime.md`, and COL-5 and SEP-4.

- Any component adds a request through the runtime host, never through a storage handle of its own.
- A request records what is asked and nothing about who asked.
- The component that handles a kind of request reads it from the queue, so it never reads the namespace of a step above it. A request job (task 011) starts when a request it handles arrives.
- The first kind of request the design names, Collect checking a record again, arrives in milestone 2. Test with kinds defined in the tests.

## Open questions

- None.

## Acceptance criteria

- [ ] RUN-3, first criterion: no stored request identifies the component that added it. The test adds the same request from every component and compares what is stored.
- [ ] RUN-3, second criterion: handling a request gives the same result whichever component added it.
- [ ] A request added while the service is stopping is still handled after the next start.

## Progress

Not started.

## Handoff

Not started.
