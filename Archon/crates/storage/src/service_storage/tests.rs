//! Access and data directory tests over every component and namespace.

use std::path::PathBuf;
use std::sync::Arc;

use super::ServiceStorage;
use crate::data_directory::DataDirectory;
use crate::{
    Component, Namespace, ReadAccess, ReadOnlyStorage, StorageError, SystemClock, WriteAccess,
};
use crate::{IdentityKey, Kind, Period, Timestamp};

const NAMESPACES: [Namespace; 7] = [
    Namespace::Collect,
    Namespace::Link,
    Namespace::Analyze,
    Namespace::Approve,
    Namespace::Exposure,
    Namespace::Measurement,
    Namespace::RuntimeHost,
];

/// Each component with the namespace it owns and the namespaces it reads, as
/// the design states them.
fn access_table() -> [(Component, Option<Namespace>, Vec<Namespace>); 8] {
    use Namespace as N;

    [
        (Component::Collect, Some(N::Collect), vec![]),
        (Component::Link, Some(N::Link), vec![N::Collect]),
        (
            Component::Analyze,
            Some(N::Analyze),
            vec![N::Link, N::Collect],
        ),
        (
            Component::Approve,
            Some(N::Approve),
            vec![N::Analyze, N::Collect],
        ),
        (
            Component::Exposure,
            Some(N::Exposure),
            vec![N::Approve, N::Analyze, N::Collect],
        ),
        (
            Component::Measurement,
            Some(N::Measurement),
            vec![N::Approve, N::Analyze, N::Link, N::Collect],
        ),
        (Component::RuntimeHost, Some(N::RuntimeHost), vec![]),
        (
            Component::UserSurface,
            None,
            vec![N::Approve, N::Analyze, N::Measurement, N::Link, N::Collect],
        ),
    ]
}

fn data_directory() -> PathBuf {
    std::env::temp_dir().join("archon-data")
}

#[test]
fn sto_4_each_component_gets_only_the_handles_the_access_table_allows() {
    // Given
    let storage =
        ServiceStorage::open(data_directory(), Arc::new(SystemClock)).expect("absolute path");

    for (component, owned, readable) in access_table() {
        for namespace in NAMESPACES {
            // When
            let writer = storage.writer(component, namespace);
            let reader = storage.reader(component, namespace);

            // Then
            if owned == Some(namespace) {
                assert_eq!(
                    writer.map(|handle| handle.namespace()).ok(),
                    Some(namespace)
                );
            } else {
                assert_eq!(
                    writer.err(),
                    Some(StorageError::WriteDenied {
                        component,
                        namespace
                    })
                );
            }
            if readable.contains(&namespace) {
                assert_eq!(
                    reader.map(|handle| handle.namespace()).ok(),
                    Some(namespace)
                );
            } else {
                assert_eq!(
                    reader.err(),
                    Some(StorageError::ReadDenied {
                        component,
                        namespace
                    })
                );
            }
        }
    }
}

/// That no write handle can be asked for is proved by the `compile_fail`
/// example on `ReadOnlyStorage`. This covers what the entry point does give.
#[test]
fn run_1_the_read_only_entry_point_gives_the_same_read_handles_and_denials() {
    // Given
    let storage = ReadOnlyStorage::open(data_directory()).expect("absolute path");

    for (component, _, readable) in access_table() {
        for namespace in NAMESPACES {
            // When
            let reader = storage.reader(component, namespace);

            // Then
            assert_eq!(reader.is_ok(), readable.contains(&namespace));
        }
    }
}

#[test]
fn sto_8_every_namespace_directory_is_its_own_directory_inside_the_data_directory() {
    // Given
    let root = data_directory();
    let directory = DataDirectory::new(root.clone()).expect("absolute path");

    // When
    let directories = NAMESPACES.map(|namespace| directory.namespace_directory(namespace));

    // Then
    for (index, path) in directories.iter().enumerate() {
        assert_eq!(path.parent(), Some(root.as_path()));
        assert!(!directories[..index].contains(path));
    }
}

#[test]
fn sto_8_a_data_directory_that_is_not_absolute_is_refused() {
    for path in ["", ".", "data", "../data"] {
        // Given
        let path = PathBuf::from(path);
        let expected = Some(StorageError::RelativeDataDirectory { path: path.clone() });

        // When
        let service = ServiceStorage::open(path.clone(), Arc::new(SystemClock));
        let read_only = ReadOnlyStorage::open(path);

        // Then
        assert_eq!(service.err(), expected);
        assert_eq!(read_only.err(), expected);
    }
}

#[test]
fn an_empty_kind_an_empty_identity_key_and_a_backward_period_are_refused() {
    // Given
    let earlier = Timestamp::from_unix_micros(1);
    let later = Timestamp::from_unix_micros(2);

    // When
    let kind = Kind::new("");
    let key = IdentityKey::new(Vec::<String>::new());
    let period = Period::new(later, Some(earlier));

    // Then
    assert_eq!(kind.err(), Some(StorageError::EmptyKind));
    assert_eq!(key.err(), Some(StorageError::EmptyIdentityKey));
    assert_eq!(period.err(), Some(StorageError::PeriodEndsBeforeStart));
}
