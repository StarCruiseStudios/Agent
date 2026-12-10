//! Local IPC between the Archon service and its clients.
//!
//! The service is the server. The CLI, the hook commands, and the desktop app
//! are clients. Transports are named pipes on Windows and Unix domain sockets
//! on Linux and macOS, open only to the user's own account, and the service
//! listens on no network port (RUN-4). The desktop app has a channel of its
//! own, and it is the only channel on which the service accepts user input
//! (USD-2).
//!
//! This crate is split from `archon-runtime` because it has a client side and
//! a server side, and clients do not need the job runner.
//!
//! Design: `ideas/dream/005-design/runtime.md` (local IPC) and
//! `ideas/dream/005-design/user-surface.md` (the desktop app's channel).
//! Delivered in milestone 1.
