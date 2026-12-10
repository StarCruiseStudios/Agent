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
//!
//! A process enters the interface through one of two types. The service opens a
//! [`ServiceStorage`], which gives write and read handles. Every other process
//! opens a [`ReadOnlyStorage`], which has no way to give a write handle (RUN-1).

mod access_rules;
mod as_of;
mod change;
mod clock;
mod component;
#[cfg(test)]
mod contract;
mod data_directory;
mod identity_key;
mod item;
mod kind;
mod namespace;
mod namespace_handle;
mod period;
mod position;
mod read_access;
mod read_only_storage;
mod relation;
mod service_storage;
mod sqlite;
mod storage_error;
mod storage_future;
mod timestamp;
mod value;
mod write_access;
mod write_group;
mod write_outcome;

pub use as_of::AsOf;
pub use change::{Change, Revision};
pub use clock::{Clock, SystemClock};
pub use component::Component;
pub use identity_key::IdentityKey;
pub use item::{Item, ItemId, ItemRef};
pub use kind::Kind;
pub use namespace::Namespace;
pub use namespace_handle::{NamespaceReader, NamespaceWriter};
pub use period::Period;
pub use position::Position;
pub use read_access::ReadAccess;
pub use read_only_storage::ReadOnlyStorage;
pub use relation::{Relation, RelationId};
pub use service_storage::ServiceStorage;
pub use storage_error::StorageError;
pub use storage_future::StorageFuture;
pub use timestamp::Timestamp;
pub use value::{Fields, Value};
pub use write_access::WriteAccess;
pub use write_group::{ItemHandle, Member, RelationHandle, WriteGroup};
pub use write_outcome::WriteOutcome;
