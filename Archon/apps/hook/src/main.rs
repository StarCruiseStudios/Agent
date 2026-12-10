//! The hook command that agent platforms run at points in a session.
//!
//! When a session starts and when it ends, it takes a repository snapshot and
//! writes it to the snapshot spool, then tells the service that the session has
//! new events. When the service is not running it exits without error and
//! without affecting the agent's session (RUN-5).
//!
//! Design: `ideas/dream/005-design/collect.md` (platform hooks and repository
//! snapshots) and `ideas/dream/005-design/runtime.md`. Delivered in milestone 2.

fn main() {}
