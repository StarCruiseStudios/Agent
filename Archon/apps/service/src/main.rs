//! The Archon service, the one long-running process.
//!
//! It is the composition root: it opens every namespace's write handle, hands
//! each component only the handles it may hold, registers every component's
//! jobs with the job runner, and serves clients over local IPC. On start it
//! installs missing platform hooks and catches up on sessions it has not
//! recorded before it takes new work (RUN-2).
//!
//! Design: `ideas/dream/005-design/runtime.md`. Delivered in milestone 1, and
//! each later milestone wires its component in here.

fn main() {}
