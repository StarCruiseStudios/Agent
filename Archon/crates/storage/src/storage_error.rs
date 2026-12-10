use std::path::PathBuf;

use crate::{Component, Namespace};

/// A failure of the storage interface that a caller can act on.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum StorageError {
    /// The data directory was not given as an absolute path, so what it names
    /// would depend on the process's working directory.
    #[error("the data directory must be an absolute path, not {path:?}")]
    RelativeDataDirectory {
        /// The path that was given.
        path: PathBuf,
    },
    /// The component does not own the namespace it asked to write.
    #[error("{component} may not write the {namespace} namespace")]
    WriteDenied {
        /// The component that asked.
        component: Component,
        /// The namespace it asked for.
        namespace: Namespace,
    },
    /// The namespace is not beneath the component that asked to read it.
    #[error("{component} may not read the {namespace} namespace")]
    ReadDenied {
        /// The component that asked.
        component: Component,
        /// The namespace it asked for.
        namespace: Namespace,
    },
}
