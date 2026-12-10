use std::path::PathBuf;

use crate::data_directory::DataDirectory;
use crate::read_access::open_reader;
use crate::{Component, Namespace, NamespaceReader, ReadAccess, StorageError};

/// The storage interface as every process but the service opens it.
///
/// It cannot give a write handle (RUN-1):
///
/// ```compile_fail,E0599
/// use archon_storage::{Component, Namespace, ReadOnlyStorage, WriteAccess};
///
/// let storage = ReadOnlyStorage::open(std::env::temp_dir()).unwrap();
/// storage.writer(Component::Collect, Namespace::Collect);
/// ```
#[derive(Debug)]
pub struct ReadOnlyStorage {
    data_directory: DataDirectory,
}

impl ReadOnlyStorage {
    /// Opens the data directory at `data_directory`. Creates and changes
    /// nothing on disk.
    ///
    /// Fails with [`StorageError::RelativeDataDirectory`] when the path is not
    /// absolute.
    pub fn open(data_directory: PathBuf) -> Result<Self, StorageError> {
        let data_directory = DataDirectory::new(data_directory)?;
        Ok(Self { data_directory })
    }
}

impl ReadAccess for ReadOnlyStorage {
    fn reader(
        &self,
        component: Component,
        namespace: Namespace,
    ) -> Result<Box<dyn NamespaceReader>, StorageError> {
        open_reader(&self.data_directory, component, namespace)
    }
}
