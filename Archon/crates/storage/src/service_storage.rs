use std::path::PathBuf;

use crate::access_rules::owned_namespace;
use crate::data_directory::DataDirectory;
use crate::namespace_handle::{NamespaceLocation, WriteHandle};
use crate::read_access::open_reader;
use crate::{
    Component, Namespace, NamespaceReader, NamespaceWriter, ReadAccess, StorageError, WriteAccess,
};

/// The storage interface as the service process opens it, with write handles.
///
/// No other process may open one (RUN-1).
///
/// ```
/// use archon_storage::{Component, Namespace, ServiceStorage, WriteAccess};
///
/// let storage = ServiceStorage::open(std::env::temp_dir()).unwrap();
/// assert!(storage.writer(Component::Collect, Namespace::Collect).is_ok());
/// ```
#[derive(Debug)]
pub struct ServiceStorage {
    data_directory: DataDirectory,
}

impl ServiceStorage {
    /// Opens the data directory at `data_directory`.
    ///
    /// Fails with [`StorageError::RelativeDataDirectory`] when the path is not
    /// absolute.
    pub fn open(data_directory: PathBuf) -> Result<Self, StorageError> {
        let data_directory = DataDirectory::new(data_directory)?;
        Ok(Self { data_directory })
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
        Ok(Box::new(WriteHandle::new(location)))
    }
}

#[cfg(test)]
mod tests;
