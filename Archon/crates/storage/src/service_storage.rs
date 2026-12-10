use std::path::PathBuf;
use std::sync::Arc;

use crate::access_rules::owned_namespace;
use crate::data_directory::DataDirectory;
use crate::namespace_handle::{NamespaceLocation, WriteHandle};
use crate::read_access::open_reader;
use crate::{
    Clock, Component, Namespace, NamespaceReader, NamespaceWriter, ReadAccess, StorageError,
    WriteAccess,
};

/// The storage interface as the service process opens it, with write handles.
///
/// No other process may open one (RUN-1).
///
/// ```
/// use std::sync::Arc;
///
/// use archon_storage::{Component, Namespace, ServiceStorage, SystemClock, WriteAccess};
///
/// let storage = ServiceStorage::open(std::env::temp_dir(), Arc::new(SystemClock)).unwrap();
/// assert!(storage.writer(Component::Collect, Namespace::Collect).is_ok());
/// ```
pub struct ServiceStorage {
    data_directory: DataDirectory,
    clock: Arc<dyn Clock>,
}

impl ServiceStorage {
    /// Opens the data directory at `data_directory`, taking the recorded time
    /// of every write from `clock`. Creates nothing until something is written.
    ///
    /// Fails with [`StorageError::RelativeDataDirectory`] when the path is not
    /// absolute.
    pub fn open(data_directory: PathBuf, clock: Arc<dyn Clock>) -> Result<Self, StorageError> {
        let data_directory = DataDirectory::new(data_directory)?;
        Ok(Self {
            data_directory,
            clock,
        })
    }
}

impl ReadAccess for ServiceStorage {
    fn reader(
        &self,
        component: Component,
        namespace: Namespace,
    ) -> Result<Box<dyn NamespaceReader>, StorageError> {
        open_reader(&self.data_directory, component, namespace)
    }
}

impl WriteAccess for ServiceStorage {
    fn writer(
        &self,
        component: Component,
        namespace: Namespace,
    ) -> Result<Box<dyn NamespaceWriter>, StorageError> {
        if owned_namespace(component) != Some(namespace) {
            return Err(StorageError::WriteDenied {
                component,
                namespace,
            });
        }
        let location = NamespaceLocation::new(&self.data_directory, namespace);
        Ok(Box::new(WriteHandle::new(
            location,
            Arc::clone(&self.clock),
        )))
    }
}

#[cfg(test)]
mod tests;
