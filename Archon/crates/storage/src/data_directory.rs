use std::path::PathBuf;

use crate::{Namespace, StorageError};

/// The Archon data directory, under which every namespace lives (STO-8).
#[derive(Clone, Debug)]
pub(crate) struct DataDirectory {
    root: PathBuf,
}

impl DataDirectory {
    /// Fails with [`StorageError::RelativeDataDirectory`] when `root` is not
    /// absolute. Touches no file.
    pub(crate) fn new(root: PathBuf) -> Result<Self, StorageError> {
        if root.is_absolute() {
            Ok(Self { root })
        } else {
            Err(StorageError::RelativeDataDirectory { path: root })
        }
    }

    /// The directory that holds everything `namespace` keeps.
    pub(crate) fn namespace_directory(&self, namespace: Namespace) -> PathBuf {
        self.root.join(namespace.directory_name())
    }
}
