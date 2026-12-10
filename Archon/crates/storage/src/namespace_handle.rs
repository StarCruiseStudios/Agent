//! The read and write contracts of one namespace, and the handle behind them.

use std::sync::Arc;

use crate::data_directory::DataDirectory;
use crate::sqlite::SqliteNamespace;
use crate::{
    AsOf, Change, Clock, Item, ItemId, ItemRef, Kind, Namespace, Position, Relation, RelationId,
    StorageError, StorageFuture, WriteGroup, WriteOutcome,
};

/// Read access to one namespace.
///
/// A read sees only whole write groups. Reading a namespace never written finds
/// it empty and creates nothing. Every read fails with
/// [`StorageError::EngineUnavailable`] when no engine keeps the namespace yet,
/// and with [`StorageError::Engine`] or [`StorageError::UnsupportedSchema`] when
/// the stored data cannot be read. Safe to call from several threads.
pub trait NamespaceReader: Send + Sync {
    /// The namespace this handle reads.
    fn namespace(&self) -> Namespace;

    /// The item `id` in the state `at`, or `None` when it did not exist.
    fn item(&self, id: ItemId, at: AsOf) -> StorageFuture<'_, Option<Item>>;

    /// Every item of `kind` in the state `at`, ordered by ID.
    fn items(&self, kind: Kind, at: AsOf) -> StorageFuture<'_, Vec<Item>>;

    /// The relation `id` in the state `at`, or `None` when it did not exist.
    fn relation(&self, id: RelationId, at: AsOf) -> StorageFuture<'_, Option<Relation>>;

    /// Every relation of this namespace that links `member`, in the state
    /// `at`, ordered by ID.
    fn relations_of(&self, member: ItemRef, at: AsOf) -> StorageFuture<'_, Vec<Relation>>;

    /// Every write after `position`, in order of position (STO-7).
    fn changes_after(&self, position: Position) -> StorageFuture<'_, Vec<Change>>;
}

/// Write access to one namespace, which includes reading it.
pub trait NamespaceWriter: NamespaceReader {
    /// Carries out every write of `group`, or none of them (STO-10). One
    /// recorded time covers the whole group, and it is never earlier than that
    /// of a write before it, even if the clock goes back.
    ///
    /// Besides the failures of a read, fails with
    /// [`StorageError::UnknownItem`] or [`StorageError::UnknownRelation`] for a
    /// write or a link to something not stored,
    /// [`StorageError::UnknownHandle`] for a member handle of another group,
    /// [`StorageError::TooFewMembers`] for a relation of fewer than two items,
    /// [`StorageError::MemberNotBeneath`] for a member this namespace may not
    /// refer to, and [`StorageError::NotANumber`] for a NaN field. Whether a
    /// member in a namespace beneath exists is not checked.
    fn write(&self, group: WriteGroup) -> StorageFuture<'_, WriteOutcome>;
}

/// A read handle. It does not implement [`NamespaceWriter`].
pub(crate) struct ReadHandle {
    location: NamespaceLocation,
}

/// A write handle.
pub(crate) struct WriteHandle {
    location: NamespaceLocation,
    clock: Arc<dyn Clock>,
}

/// Where a handle's namespace is, which the engines attach to.
pub(crate) struct NamespaceLocation {
    data_directory: DataDirectory,
    namespace: Namespace,
}

impl NamespaceLocation {
    pub(crate) fn new(data_directory: &DataDirectory, namespace: Namespace) -> Self {
        Self {
            data_directory: data_directory.clone(),
            namespace,
        }
    }

    fn sqlite(&self) -> Result<SqliteNamespace, StorageError> {
        match self.namespace {
            Namespace::Collect
            | Namespace::Approve
            | Namespace::Exposure
            | Namespace::Measurement
            | Namespace::RuntimeHost => Ok(SqliteNamespace::new(
                self.namespace,
                &self.data_directory.namespace_directory(self.namespace),
            )),
            Namespace::Link | Namespace::Analyze => Err(StorageError::EngineUnavailable {
                namespace: self.namespace,
            }),
        }
    }

    /// Runs `operation` on the engine, off the async threads.
    fn run<T: Send + 'static>(
        &self,
        operation: impl FnOnce(SqliteNamespace) -> Result<T, StorageError> + Send + 'static,
    ) -> StorageFuture<'_, T> {
        Box::pin(async move {
            let engine = self.sqlite()?;
            match tokio::task::spawn_blocking(move || operation(engine)).await {
                Ok(result) => result,
                Err(failure) => match failure.try_into_panic() {
                    Ok(panic) => std::panic::resume_unwind(panic),
                    // The runtime is shutting down.
                    Err(cancelled) => Err(StorageError::Engine {
                        namespace: self.namespace,
                        message: cancelled.to_string(),
                    }),
                },
            }
        })
    }
}

impl ReadHandle {
    pub(crate) fn new(location: NamespaceLocation) -> Self {
        Self { location }
    }
}

impl WriteHandle {
    pub(crate) fn new(location: NamespaceLocation, clock: Arc<dyn Clock>) -> Self {
        Self { location, clock }
    }
}

macro_rules! impl_namespace_reader {
    ($handle:ty) => {
        impl NamespaceReader for $handle {
            fn namespace(&self) -> Namespace {
                self.location.namespace
            }

            fn item(&self, id: ItemId, at: AsOf) -> StorageFuture<'_, Option<Item>> {
                self.location.run(move |engine| engine.item(id, at))
            }

            fn items(&self, kind: Kind, at: AsOf) -> StorageFuture<'_, Vec<Item>> {
                self.location.run(move |engine| engine.items(&kind, at))
            }

            fn relation(&self, id: RelationId, at: AsOf) -> StorageFuture<'_, Option<Relation>> {
                self.location.run(move |engine| engine.relation(id, at))
            }

            fn relations_of(&self, member: ItemRef, at: AsOf) -> StorageFuture<'_, Vec<Relation>> {
                self.location
                    .run(move |engine| engine.relations_of(member, at))
            }

            fn changes_after(&self, position: Position) -> StorageFuture<'_, Vec<Change>> {
                self.location
                    .run(move |engine| engine.changes_after(position))
            }
        }
    };
}

impl_namespace_reader!(ReadHandle);
impl_namespace_reader!(WriteHandle);

impl NamespaceWriter for WriteHandle {
    fn write(&self, group: WriteGroup) -> StorageFuture<'_, WriteOutcome> {
        let clock = Arc::clone(&self.clock);
        self.location
            .run(move |engine| engine.write(&group, clock.as_ref()))
    }
}
