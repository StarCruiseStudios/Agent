use crate::access_rules::readable_namespaces;
use crate::data_directory::DataDirectory;
use crate::namespace_handle::{NamespaceLocation, ReadHandle};
use crate::{Component, Namespace, NamespaceReader, StorageError};

/// Opens read handles.
pub trait ReadAccess {
    /// Gives `component` a read handle for `namespace`.
    ///
    /// Fails with [`StorageError::ReadDenied`] when the namespace is not beneath
    /// the component (STO-4). A component's own namespace is read through its
    /// write handle, so asking to read it here is denied too.
    fn reader(
        &self,
        component: Component,
        namespace: Namespace,
    ) -> Result<Box<dyn NamespaceReader>, StorageError>;
}

pub(crate) fn open_reader(
    data_directory: &DataDirectory,
    component: Component,
    namespace: Namespace,
) -> Result<Box<dyn NamespaceReader>, StorageError> {
    if !readable_namespaces(component).contains(&namespace) {
        return Err(StorageError::ReadDenied {
            component,
            namespace,
        });
    }
    let location = NamespaceLocation::new(data_directory, namespace);
    Ok(Box::new(ReadHandle::new(location)))
}
