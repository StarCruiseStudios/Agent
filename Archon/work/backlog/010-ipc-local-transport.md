# 010: Local IPC transport

| Field | Value |
|---|---|
| Milestone | 1 |
| Crates | `archon-ipc` |
| Requirements | RUN-4, USD-2 (the channel split) |
| Depends on | 001, 002 |
| Created | 2026-12-10 |
| Started | |
| Completed | |

## Task

Build the local channels between the service and its clients: named pipes on Windows and Unix domain sockets on Linux and macOS, open only to the user's own account, with message framing and typed messages.

## Implementation details

Read the "Local IPC" section of `../ideas/dream/005-design/runtime.md` and the "Desktop app" and "Where user input comes from" sections of `user-surface.md`.

- **Two channels.** The service channel, used by the CLI and the hook command, and the desktop app's own channel. User input is accepted only on the desktop app's channel (USD-2). The messages for user input arrive in milestone 5, but the split exists now.
- **Access.** Only the user's account can open either channel. On Windows, set the pipe's security so no other account can connect. On Linux and macOS, put the socket in a directory only the user can read and set the socket's permissions to match.
- **No network.** The service listens on no network port.
- **Messages.** A closed enum per channel, parsed into typed values at the edge (17.1). Only the messages milestone 1 needs are defined here: those for `archon start`, `archon stop`, and `archon status` in task 018. Every new message is a question for the user (AGENTS.md).
- Client and server sides both live in this crate, behind `cfg` per platform.

## Open questions

- The paths of the pipes and sockets are not in the design. Propose them.

## Acceptance criteria

- [ ] RUN-4, first criterion: on each platform, a test shows that a client running as the user connects and that the channel's security allows no other account. Say which platforms were not tested.
- [ ] RUN-4, second criterion: a test shows that the server opens no network listener.
- [ ] A message sent on either channel arrives intact, including empty and large messages, and a malformed message is refused without stopping the server.
- [ ] A user-input message sent on the service channel is refused. Test it with a placeholder message kind that only the desktop app's channel accepts.

## Progress

Not started.

## Handoff

Not started.
