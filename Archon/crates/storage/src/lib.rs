//! The storage interface that every Archon component reads and writes through.
//!
//! Each step owns one namespace. A component receives a write handle only for
//! its own namespace and read handles only for namespaces beneath it (STO-4).
//! The interface offers general capabilities (files, items, relations, history,
//! search, traversal and counts, changes since a position, atomic writes, and
//! rebuild) and holds no concept from layer 002. The engines that keep the data
//! (files on disk, SQLite, Lance, lance-graph) stay private to this crate, so no
//! other crate names or opens one (STO-9).
//!
//! Design: `ideas/dream/005-design/storage.md`, requirements STO-1 to STO-10.
//! Delivered in milestone 1.
