//! What only the SQLite engine shows: its rows, files, and failures.

use std::sync::Arc;

use rusqlite::Connection;
use rusqlite::types::Value as Stored;

use super::schema::{TABLES, VERSION};
use crate::write_group::Write;
use crate::{
    AsOf, Component, Fields, IdentityKey, ItemId, Kind, Member, Namespace, Position, ReadAccess,
    ReadOnlyStorage, ServiceStorage, StorageError, SystemClock, Value, WriteAccess, WriteGroup,
};

fn storage(directory: &tempfile::TempDir) -> ServiceStorage {
    ServiceStorage::open(directory.path().to_path_buf(), Arc::new(SystemClock))
        .expect("absolute path")
}

fn collect_database(directory: &tempfile::TempDir) -> Connection {
    Connection::open(directory.path().join("collect").join("items.sqlite")).unwrap()
}

/// Every row of every table, with the table's name.
fn all_rows(connection: &Connection) -> Vec<(&'static str, Vec<Stored>)> {
    let mut rows = Vec::new();
    for table in TABLES {
        let mut statement = connection
            .prepare(&format!("SELECT * FROM {table}"))
            .unwrap();
        let columns = statement.column_count();
        let found = statement
            .query_map([], |row| {
                (0..columns).map(|column| row.get(column)).collect()
            })
            .unwrap();
        rows.extend(found.map(|row| (table, row.unwrap())));
    }
    rows
}

/// Names each kind of write, so a new one cannot be added without this file
/// being changed to cover it.
fn write_name(write: &Write) -> &'static str {
    match write {
        Write::InsertItem { .. } => "insert item",
        Write::ReviseItem { .. } => "revise item",
        Write::InsertRelation { .. } => "insert relation",
        Write::ReviseRelation { .. } => "revise relation",
    }
}

const WRITE_KINDS: usize = 4;

fn thing() -> Kind {
    Kind::new("thing").unwrap()
}

fn fields(number: i64) -> Fields {
    Fields::new().with("number", Value::Integer(number))
}

fn keyed() -> Option<IdentityKey> {
    Some(IdentityKey::new(["k"]).unwrap())
}

#[tokio::test]
async fn sto_5_no_write_operation_updates_or_deletes_a_row() {
    // Given
    let directory = tempfile::tempdir().unwrap();
    let writer = storage(&directory)
        .writer(Component::Collect, Namespace::Collect)
        .unwrap();
    let mut group = WriteGroup::new();
    let item = group.insert_item(thing(), keyed(), fields(1), None);
    let relation = group.insert_relation(thing(), vec![Member::Inserted(item); 2], fields(1));
    let outcome = writer.write(group).await.unwrap();
    let item_id = outcome.item(item).unwrap().id;
    let relation_id = outcome.relation(relation).unwrap();

    let mut operations = vec![WriteGroup::new(); 5];
    operations[0].insert_item(thing(), None, fields(2), None);
    operations[1].insert_item(thing(), keyed(), fields(3), None);
    operations[2].revise_item(item_id, fields(4), None);
    let other = operations[3].insert_item(thing(), None, fields(5), None);
    operations[3].insert_relation(thing(), vec![Member::Inserted(other); 2], fields(5));
    operations[4].revise_relation(relation_id, fields(6));
    let mut covered: Vec<&str> = operations
        .iter()
        .flat_map(|group| group.writes.iter().map(write_name))
        .collect();
    covered.sort_unstable();
    covered.dedup();
    assert_eq!(covered.len(), WRITE_KINDS);

    let connection = collect_database(&directory);
    for operation in operations {
        let before = all_rows(&connection);

        // When
        writer.write(operation.clone()).await.unwrap();

        // Then
        let after = all_rows(&connection);
        for row in &before {
            assert!(after.contains(row), "{operation:?} changed {row:?}");
        }
    }
}

#[tokio::test]
async fn sto_5_every_table_refuses_an_update_and_a_delete() {
    // Given
    let directory = tempfile::tempdir().unwrap();
    let writer = storage(&directory)
        .writer(Component::Collect, Namespace::Collect)
        .unwrap();
    let mut group = WriteGroup::new();
    let item = group.insert_item(thing(), keyed(), fields(1), None);
    group.insert_relation(thing(), vec![Member::Inserted(item); 2], fields(1));
    writer.write(group).await.unwrap();
    let connection = collect_database(&directory);
    let before = all_rows(&connection);

    for table in TABLES {
        let column: String = connection
            .query_row(
                "SELECT name FROM pragma_table_info(?1) LIMIT 1",
                [table],
                |row| row.get(0),
            )
            .unwrap();
        for statement in [
            format!("UPDATE {table} SET {column} = {column}"),
            format!("DELETE FROM {table}"),
        ] {
            // When
            let result = connection.execute(&statement, []);

            // Then
            assert!(result.is_err(), "{statement}");
        }
    }
    assert_eq!(all_rows(&connection), before);
}

#[tokio::test]
async fn sto_10_an_engine_failure_at_any_write_leaves_the_namespace_as_it_was() {
    for failing_at in 1..=3 {
        // Given
        let directory = tempfile::tempdir().unwrap();
        let writer = storage(&directory)
            .writer(Component::Collect, Namespace::Collect)
            .unwrap();
        writer.write(WriteGroup::new()).await.unwrap();
        collect_database(&directory)
            .execute_batch(&format!(
                "CREATE TRIGGER fail BEFORE INSERT ON revision WHEN new.position = {failing_at}
                 BEGIN SELECT RAISE(ABORT, 'disk failed'); END;"
            ))
            .unwrap();
        let mut group = WriteGroup::new();
        for number in 0..3 {
            group.insert_item(thing(), None, fields(number), None);
        }

        // When
        let result = writer.write(group).await;

        // Then
        assert!(matches!(result, Err(StorageError::Engine { .. })));
        assert_eq!(writer.changes_after(Position::START).await.unwrap(), []);
    }
}

#[tokio::test]
async fn a_read_only_process_sees_what_the_service_committed() {
    // Given
    let directory = tempfile::tempdir().unwrap();
    let writer = storage(&directory)
        .writer(Component::Collect, Namespace::Collect)
        .unwrap();
    let mut group = WriteGroup::new();
    let item = group.insert_item(thing(), None, fields(1), None);
    let written = writer.write(group).await.unwrap().item(item).cloned();

    // When
    let reader = ReadOnlyStorage::open(directory.path().to_path_buf())
        .unwrap()
        .reader(Component::Link, Namespace::Collect)
        .unwrap();
    let read = reader.items(thing(), AsOf::Current).await.unwrap();

    // Then
    assert_eq!(read, written.into_iter().collect::<Vec<_>>());
}

#[tokio::test]
async fn reading_a_namespace_never_written_finds_it_empty_and_creates_nothing() {
    // Given
    let directory = tempfile::tempdir().unwrap();
    let reader = storage(&directory)
        .reader(Component::Link, Namespace::Collect)
        .unwrap();

    // When
    let item = reader.item(ItemId::new(1), AsOf::Current).await.unwrap();
    let changes = reader.changes_after(Position::START).await.unwrap();

    // Then
    assert_eq!((item, changes), (None, Vec::new()));
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 0);
}

#[tokio::test]
async fn a_database_whose_schema_is_not_yet_created_reads_as_empty() {
    // Given
    let directory = tempfile::tempdir().unwrap();
    std::fs::create_dir(directory.path().join("collect")).unwrap();
    collect_database(&directory)
        .execute_batch("VACUUM")
        .unwrap();
    let reader = storage(&directory)
        .reader(Component::Link, Namespace::Collect)
        .unwrap();

    // When
    let changes = reader.changes_after(Position::START).await.unwrap();

    // Then
    assert_eq!(changes, []);
}

#[tokio::test]
async fn an_unknown_schema_version_is_refused_by_reads_and_writes() {
    // Given
    let directory = tempfile::tempdir().unwrap();
    let writer = storage(&directory)
        .writer(Component::Collect, Namespace::Collect)
        .unwrap();
    writer.write(WriteGroup::new()).await.unwrap();
    collect_database(&directory)
        .pragma_update(None, "user_version", VERSION + 1)
        .unwrap();
    let expected = StorageError::UnsupportedSchema {
        namespace: Namespace::Collect,
        version: VERSION + 1,
    };

    // When
    let read = writer.changes_after(Position::START).await;
    let written = writer.write(WriteGroup::new()).await;

    // Then
    assert_eq!(read.err().as_ref(), Some(&expected));
    assert_eq!(written.err(), Some(expected));
}

#[tokio::test]
async fn a_file_system_failure_is_an_engine_error() {
    // Given
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("collect"), "not a directory").unwrap();
    let writer = storage(&directory)
        .writer(Component::Collect, Namespace::Collect)
        .unwrap();

    // When
    let result = writer.write(WriteGroup::new()).await;

    // Then
    assert!(matches!(result, Err(StorageError::Engine { .. })));
}

#[tokio::test]
async fn a_namespace_no_engine_keeps_yet_refuses_reads_and_writes() {
    for (component, namespace) in [
        (Component::Link, Namespace::Link),
        (Component::Analyze, Namespace::Analyze),
    ] {
        // Given
        let directory = tempfile::tempdir().unwrap();
        let writer = storage(&directory).writer(component, namespace).unwrap();
        let expected = StorageError::EngineUnavailable { namespace };

        // When
        let read = writer.changes_after(Position::START).await;
        let written = writer.write(WriteGroup::new()).await;

        // Then
        assert_eq!(read.err().as_ref(), Some(&expected));
        assert_eq!(written.err(), Some(expected));
    }
}
