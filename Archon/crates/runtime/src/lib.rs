//! The runtime host that the Archon service runs on.
//!
//! It holds the job runner that starts each component's work (on a change
//! beneath, a schedule, or a request), the request queue that carries requests
//! to a component from the components above it, the configuration file, and
//! the start and stop behavior of the service. It holds no knowledge of any
//! step. Only the service process holds write handles (RUN-1).
//!
//! Local IPC between processes lives in `archon-ipc`.
//!
//! Design: `ideas/dream/005-design/runtime.md`, requirements RUN-1 to RUN-5.
//! Delivered in milestone 1.
