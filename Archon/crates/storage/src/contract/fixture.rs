//! A data directory with a settable clock, and the writes the cases share.

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use tempfile::TempDir;

use crate::clock::MockClock;
use crate::{
    Change, Component, Fields, IdentityKey, Item, Kind, Namespace, NamespaceWriter, Position,
    ServiceStorage, Timestamp, Value, WriteAccess, WriteGroup,
};

/// The namespaces whose engine the suite runs against.
pub(crate) const ENGINE_NAMESPACES: [Namespace; 5] = [
    Namespace::Collect,
    Namespace::Approve,
    Namespace::Exposure,
    Namespace::Measurement,
    Namespace::RuntimeHost,
];

pub(crate) struct Fixture {
    // Held so the directory lasts as long as the storage in it.
    _directory: TempDir,
    storage: ServiceStorage,
    time: Arc<AtomicI64>,
}

impl Fixture {
    pub(crate) fn new() -> Self {
        let directory = tempfile::tempdir().expect("temporary directory");
        let time = Arc::new(AtomicI64::new(1_000));
        let mut clock = MockClock::new();
        let read = Arc::clone(&time);
        clock
            .expect_now()
            .returning(move || Timestamp::from_unix_micros(read.load(Ordering::SeqCst)));
        let storage = ServiceStorage::open(directory.path().to_path_buf(), Arc::new(clock))
            .expect("absolute path");
        Self {
            _directory: directory,
            storage,
            time,
        }
    }

    pub(crate) fn set_time(&self, micros: i64) {
        self.time.store(micros, Ordering::SeqCst);
    }

    pub(crate) fn writer(&self, namespace: Namespace) -> Box<dyn NamespaceWriter> {
        let owner = match namespace {
            Namespace::Collect => Component::Collect,
            Namespace::Link => Component::Link,
            Namespace::Analyze => Component::Analyze,
            Namespace::Approve => Component::Approve,
            Namespace::Exposure => Component::Exposure,
            Namespace::Measurement => Component::Measurement,
            Namespace::RuntimeHost => Component::RuntimeHost,
        };
        self.storage.writer(owner, namespace).expect("the owner")
    }
}

pub(crate) fn kind(name: &str) -> Kind {
    Kind::new(name).expect("a name")
}

pub(crate) fn key(parts: &[&str]) -> IdentityKey {
    IdentityKey::new(parts.iter().copied()).expect("a part")
}

pub(crate) fn named(name: &str) -> Fields {
    Fields::new().with("name", Value::Text(name.to_owned()))
}

/// Inserts one item with no key in a group of its own.
pub(crate) async fn insert(writer: &dyn NamespaceWriter, name: &str) -> Item {
    let mut group = WriteGroup::new();
    let handle = group.insert_item(kind("thing"), None, named(name), None);
    let outcome = writer.write(group).await.expect("a valid group");
    outcome.item(handle).expect("this group's handle").clone()
}

pub(crate) async fn all_changes(writer: &dyn NamespaceWriter) -> Vec<Change> {
    writer
        .changes_after(Position::START)
        .await
        .expect("readable")
}
