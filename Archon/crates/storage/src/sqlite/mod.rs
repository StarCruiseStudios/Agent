//! The SQLite engine: items, relations, history, and positions of one namespace.

mod read;
mod schema;
mod sequence;
mod write;

use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, Transaction, TransactionBehavior};

use crate::{Namespace, StorageError};

const BUSY_TIMEOUT: Duration = Duration::from_secs(10);

/// One namespace's SQLite database. Every operation opens its own connection.
pub(crate) struct SqliteNamespace {
    namespace: Namespace,
    path: PathBuf,
}

impl SqliteNamespace {
    pub(crate) fn new(namespace: Namespace, directory: &Path) -> Self {
        Self {
            namespace,
            path: directory.join("items.sqlite"),
        }
    }

    fn failure(&self, cause: impl std::fmt::Display) -> StorageError {
        StorageError::Engine {
            namespace: self.namespace,
            message: cause.to_string(),
        }
    }

    fn unsupported(&self, version: i64) -> StorageError {
        StorageError::UnsupportedSchema {
            namespace: self.namespace,
            version,
        }
    }

    /// Opens the database for writing, creating it and its schema if absent.
    fn open_for_write(&self) -> Result<Connection, StorageError> {
        if let Some(directory) = self.path.parent() {
            std::fs::create_dir_all(directory).map_err(|error| self.failure(error))?;
        }
        let mut connection = Connection::open(&self.path).map_err(|error| self.failure(error))?;
        schema::prepare(&mut connection)
            .map_err(|error| self.failure(error))?
            .map_err(|version| self.unsupported(version))?;
        Ok(connection)
    }

    /// Runs `query` in one read transaction, which sees a single committed
    /// state. A namespace never written gives the default.
    fn read<T: Default>(
        &self,
        query: impl FnOnce(&Transaction<'_>) -> rusqlite::Result<T>,
    ) -> Result<T, StorageError> {
        if !self
            .path
            .try_exists()
            .map_err(|error| self.failure(error))?
        {
            return Ok(T::default());
        }
        let mut connection =
            Connection::open_with_flags(&self.path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(|error| self.failure(error))?;
        connection
            .busy_timeout(BUSY_TIMEOUT)
            .map_err(|error| self.failure(error))?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(|error| self.failure(error))?;
        match schema::version(&transaction).map_err(|error| self.failure(error))? {
            0 => Ok(T::default()),
            schema::VERSION => query(&transaction).map_err(|error| self.failure(error)),
            version => Err(self.unsupported(version)),
        }
    }
}

#[cfg(test)]
mod tests;
