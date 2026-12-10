use std::future::Future;
use std::pin::Pin;

use crate::StorageError;

/// The pending result of a storage operation.
///
/// Dropping it abandons the wait, not the operation: one already started runs
/// to its end, and a write group still commits whole or not at all.
pub type StorageFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, StorageError>> + Send + 'a>>;
