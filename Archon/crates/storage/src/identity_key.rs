use crate::StorageError;

/// What makes an item the same as one already stored (STO-3).
///
/// Two keys are equal when they have the same parts in the same order. A key
/// is unique among the items of one kind in one namespace.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IdentityKey(Vec<String>);

impl IdentityKey {
    /// Fails with [`StorageError::EmptyIdentityKey`] when there is no part.
    pub fn new(parts: impl IntoIterator<Item = impl Into<String>>) -> Result<Self, StorageError> {
        let parts: Vec<String> = parts.into_iter().map(Into::into).collect();
        if parts.is_empty() {
            Err(StorageError::EmptyIdentityKey)
        } else {
            Ok(Self(parts))
        }
    }

    /// One text per distinct key: each part prefixed with its byte length, so
    /// no part can be mistaken for a boundary.
    pub(crate) fn encoded(&self) -> String {
        self.0
            .iter()
            .map(|part| format!("{}:{part}", part.len()))
            .collect()
    }
}
