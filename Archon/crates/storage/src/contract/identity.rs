//! Identity keys (STO-3).

use super::fixture::{ENGINE_NAMESPACES, Fixture, all_changes, key, kind, named};
use crate::{AsOf, WriteGroup};

const KEYED_KINDS: [&str; 3] = ["record", "event", "decision"];

#[tokio::test]
async fn sto_3_inserting_a_present_identity_key_adds_nothing() {
    for namespace in ENGINE_NAMESPACES {
        for name in KEYED_KINDS {
            // Given
            let fixture = Fixture::new();
            let writer = fixture.writer(namespace);
            let mut group = WriteGroup::new();
            let first = group.insert_item(kind(name), Some(key(&["a", "b"])), named("one"), None);
            let first = writer.write(group).await.unwrap().item(first).cloned();
            let before = all_changes(writer.as_ref()).await;
            fixture.set_time(2_000);

            // When
            let mut group = WriteGroup::new();
            let again = group.insert_item(kind(name), Some(key(&["a", "b"])), named("two"), None);
            let outcome = writer.write(group).await.unwrap();

            // Then
            assert_eq!(outcome.item(again).cloned(), first, "{namespace} {name}");
            assert_eq!(all_changes(writer.as_ref()).await, before);
            let stored = writer.items(kind(name), AsOf::Current).await.unwrap();
            assert_eq!(stored.len(), 1);
        }
    }
}

#[tokio::test]
async fn sto_3_a_key_repeated_within_one_group_inserts_one_item() {
    for namespace in ENGINE_NAMESPACES {
        // Given
        let fixture = Fixture::new();
        let writer = fixture.writer(namespace);
        let mut group = WriteGroup::new();

        // When
        let first = group.insert_item(kind("record"), Some(key(&["a"])), named("one"), None);
        let second = group.insert_item(kind("record"), Some(key(&["a"])), named("two"), None);
        let outcome = writer.write(group).await.unwrap();

        // Then
        assert_eq!(outcome.item(first), outcome.item(second));
        assert_eq!(all_changes(writer.as_ref()).await.len(), 1);
    }
}

#[tokio::test]
async fn sto_3_the_existing_item_is_returned_in_its_current_state() {
    for namespace in ENGINE_NAMESPACES {
        // Given
        let fixture = Fixture::new();
        let writer = fixture.writer(namespace);
        let mut group = WriteGroup::new();
        let handle = group.insert_item(kind("record"), Some(key(&["a"])), named("one"), None);
        let id = writer.write(group).await.unwrap().item(handle).unwrap().id;
        let mut group = WriteGroup::new();
        group.revise_item(id, named("revised"), None);
        writer.write(group).await.unwrap();

        // When
        let mut group = WriteGroup::new();
        let again = group.insert_item(kind("record"), Some(key(&["a"])), named("one"), None);
        let outcome = writer.write(group).await.unwrap();

        // Then
        assert_eq!(outcome.item(again).unwrap().fields, named("revised"));
    }
}

#[tokio::test]
async fn sto_3_different_keys_kinds_and_absent_keys_each_insert_an_item() {
    for namespace in ENGINE_NAMESPACES {
        // Given
        let fixture = Fixture::new();
        let writer = fixture.writer(namespace);
        let mut group = WriteGroup::new();

        // When
        for (name, identity) in [
            ("record", Some(key(&["ab", "c"]))),
            ("record", Some(key(&["a", "bc"]))),
            ("record", Some(key(&["abc"]))),
            ("event", Some(key(&["abc"]))),
            ("record", None),
            ("record", None),
        ] {
            group.insert_item(kind(name), identity, named("same"), None);
        }
        writer.write(group).await.unwrap();

        // Then
        assert_eq!(all_changes(writer.as_ref()).await.len(), 6);
    }
}
