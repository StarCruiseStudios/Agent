use crate::{Component, Namespace, NamespaceWriter, ReadAccess, StorageError};

/// Opens write handles. Only the service process holds an implementation
/// (RUN-1).
pub trait WriteAccess: ReadAccess {
    /// Gives `component` a write handle for `namespace`.
    ///
    /// Fails with [`StorageError::WriteDenied`] when the component does not own
    /// the namespace (STO-4). This does not limit how many handles are open for
    /// one namespace. The job runner keeps one writing job at a time.
    fn writer(
        &self,
        component: Component,
        namespace: Namespace,
    ) -> Result<Box<dyn NamespaceWriter>, StorageError>;
}
