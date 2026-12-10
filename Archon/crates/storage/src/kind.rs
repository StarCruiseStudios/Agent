use std::fmt;

use crate::StorageError;

/// The type of an item or relation, chosen by the step that owns it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Kind(String);

impl Kind {
    /// Fails with [`StorageError::EmptyKind`] when `name` is empty.
    pub fn new(name: impl Into<String>) -> Result<Self, StorageError> {
        let name = name.into();
        if name.is_empty() {
            Err(StorageError::EmptyKind)
        } else {
            Ok(Self(name))
        }
    }

    /// The name of the kind.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
