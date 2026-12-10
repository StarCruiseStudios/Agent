//! The read and write contracts of one namespace, and the handle behind them.

use std::path::PathBuf;

use crate::Namespace;
use crate::data_directory::DataDirectory;

/// Read access to one namespace.
pub trait NamespaceReader: Send + Sync {
    /// The namespace this handle reads.
    fn namespace(&self) -> Namespace;
}

/// Write access to one namespace, which includes reading it.
pub trait NamespaceWriter: NamespaceReader {}

/// A read handle. It does not implement [`NamespaceWriter`].
pub(crate) struct ReadHandle {
    location: NamespaceLocation,
}

/// A write handle.
pub(crate) struct WriteHandle {
    location: NamespaceLocation,
}

/// Where a handle's namespace is, which the engines attach to.
pub(crate) struct NamespaceLocation {
    namespace: Namespace,
    #[expect(dead_code, reason = "the engines of tasks 005 to 007 read it")]
    directory: PathBuf,
}

impl NamespaceLocation {
    pub(crate) fn new(data_directory: &DataDirectory, namespace: Namespace) -> Self {
        Self {
            namespace,
            directory: data_directory.namespace_directory(namespace),
        }
    }
}

impl ReadHandle {
    pub(crate) fn new(location: NamespaceLocation) -> Self {
        Self { location }
    }
}

impl WriteHandle {
    pub(crate) fn new(location: NamespaceLocation) -> Self {
        Self { location }
    }
}

impl NamespaceReader for ReadHandle {
    fn namespace(&self) -> Namespace {
        self.location.namespace
    }
}

impl NamespaceReader for WriteHandle {
    fn namespace(&self) -> Namespace {
        self.location.namespace
    }
}

impl NamespaceWriter for WriteHandle {}
