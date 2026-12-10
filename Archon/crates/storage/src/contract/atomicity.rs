//! Atomic write groups (STO-10) and the writes a group can fail at.

use super::fixture::{ENGINE_NAMESPACES, Fixture, all_changes, insert, key, kind, named};
use crate::{
    AsOf, Fields, ItemId, ItemRef, Member, Namespace, RelationId, StorageError, Value, WriteGroup,
};

const MISSING: u64 = 999;

type FailingWrite = fn(&mut WriteGroup, Namespace);

/// A namespace that nothing here is above.
fn not_beneath(namespace: Namespace) -> Namespace {
    if namespace == Namespace::RuntimeHost {
        Namespace::Collect
    } else {
        Namespace::RuntimeHost
    }
}

fn link_stored(group: &mut WriteGroup, namespace: Namespace, ids: &[u64]) {
    let members = ids
        .iter()
        .map(|id| {
            Member::Stored(ItemRef {
                namespace,
                id: ItemId::new(*id),
            })
        })
        .collect();
    group.insert_relation(kind("link"), members, named("x"));
}

/// Every way one write fails, with the failure it gives.
fn failures(namespace: Namespace) -> Vec<(FailingWrite, StorageError)> {
    let missing_item = StorageError::UnknownItem {
        id: ItemId::new(MISSING),
    };
    vec![
        (
            |group, _| group.revise_item(ItemId::new(MISSING), named("x"), None),
            missing_item,
        ),
        (
            |group, _| group.revise_relation(RelationId::new(MISSING), named("x")),
            StorageError::UnknownRelation {
                id: RelationId::new(MISSING),
            },
        ),
        (
            |group, namespace| link_stored(group, namespace, &[]),
            StorageError::TooFewMembers,
        ),
        (
            |group, namespace| link_stored(group, namespace, &[1]),
            StorageError::TooFewMembers,
        ),
        (
            |group, namespace| link_stored(group, namespace, &[MISSING, MISSING]),
            StorageError::UnknownItem {
                id: ItemId::new(MISSING),
            },
        ),
        (
            |group, _| {
                let mut other = WriteGroup::new();
                let handles =
                    [0; 10].map(|_| other.insert_item(kind("thing"), None, named("x"), None));
                let members = vec![Member::Inserted(handles[9]); 2];
                group.insert_relation(kind("link"), members, named("x"));
            },
            StorageError::UnknownHandle,
        ),
        (
            |group, _| {
                let fields = Fields::new()
                    .with("a", Value::Integer(1))
                    .with("b", Value::Real(f64::NAN));
                group.insert_item(kind("thing"), Some(key(&["nan"])), fields, None);
            },
            StorageError::NotANumber,
        ),
        (
            |group, namespace| link_stored(group, not_beneath(namespace), &[1, 1]),
            StorageError::MemberNotBeneath {
                namespace,
                member: not_beneath(namespace),
            },
        ),
    ]
}

const VALID_WRITES: usize = 4;

/// The valid write number `index` of a group that holds every kind of write.
fn valid_write(group: &mut WriteGroup, index: usize, item: ItemId, relation: RelationId) {
    match index {
        0 => {
            group.insert_item(kind("thing"), Some(key(&["new"])), named("new"), None);
        }
        1 => group.revise_item(item, named("revised"), None),
        2 => {
            let handle = group.insert_item(kind("thing"), None, named("m"), None);
            let members = vec![Member::Inserted(handle); 2];
            group.insert_relation(kind("link"), members, named("new link"));
        }
        _ => group.revise_relation(relation, named("revised link")),
    }
}

#[tokio::test]
async fn sto_10_a_group_that_fails_at_any_of_its_writes_leaves_the_namespace_as_it_was() {
    for namespace in ENGINE_NAMESPACES {
        for (failing_write, expected) in failures(namespace) {
            for failing_at in 0..=VALID_WRITES {
                // Given
                let fixture = Fixture::new();
                let writer = fixture.writer(namespace);
                let item = insert(writer.as_ref(), "a").await.id;
                let mut group = WriteGroup::new();
                let member = Member::Stored(ItemRef {
                    namespace,
                    id: item,
                });
                let link = group.insert_relation(kind("link"), vec![member; 2], named("l"));
                let relation = writer.write(group).await.unwrap().relation(link).unwrap();
                let before = all_changes(writer.as_ref()).await;

                // When
                let mut group = WriteGroup::new();
                for index in 0..failing_at {
                    valid_write(&mut group, index, item, relation);
                }
                failing_write(&mut group, namespace);
                for index in failing_at..VALID_WRITES {
                    valid_write(&mut group, index, item, relation);
                }
                let result = writer.write(group).await;

                // Then
                assert_eq!(result.err().as_ref(), Some(&expected), "{namespace}");
                assert_eq!(all_changes(writer.as_ref()).await, before);
                let mut group = WriteGroup::new();
                valid_write(&mut group, 0, item, relation);
                writer.write(group).await.unwrap();
                let after = all_changes(writer.as_ref()).await;
                assert_eq!(after.len(), before.len() + 1, "no identity key was left");
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn sto_10_no_read_sees_part_of_a_group() {
    const GROUPS: usize = 20;
    const SIZE: usize = 50;
    for namespace in ENGINE_NAMESPACES {
        // Given
        let fixture = Fixture::new();
        let writer = fixture.writer(namespace);
        let reader = fixture.writer(namespace);
        let writing = tokio::spawn(async move {
            for _ in 0..GROUPS {
                let mut group = WriteGroup::new();
                for _ in 0..SIZE {
                    group.insert_item(kind("thing"), None, named("x"), None);
                }
                writer.write(group).await.unwrap();
            }
        });

        // When
        let mut seen = Vec::new();
        while !writing.is_finished() {
            let items = reader.items(kind("thing"), AsOf::Current).await.unwrap();
            seen.push(items.len());
            seen.push(all_changes(reader.as_ref()).await.len());
        }
        writing.await.unwrap();

        // Then
        assert!(
            seen.iter().all(|count| count % SIZE == 0),
            "{namespace}: {seen:?}"
        );
        assert_eq!(all_changes(reader.as_ref()).await.len(), GROUPS * SIZE);
    }
}

#[tokio::test]
async fn an_empty_group_writes_nothing() {
    for namespace in ENGINE_NAMESPACES {
        // Given
        let fixture = Fixture::new();
        let writer = fixture.writer(namespace);

        // When
        writer.write(WriteGroup::new()).await.unwrap();

        // Then
        assert_eq!(all_changes(writer.as_ref()).await, []);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn writers_of_one_new_namespace_at_once_all_commit() {
    for namespace in ENGINE_NAMESPACES {
        // Given
        let fixture = Fixture::new();
        let mut writing = tokio::task::JoinSet::new();

        // When
        for _ in 0..8 {
            let writer = fixture.writer(namespace);
            writing.spawn(async move {
                insert(writer.as_ref(), "x").await;
            });
        }
        while let Some(result) = writing.join_next().await {
            result.unwrap();
        }

        // Then
        let changes = all_changes(fixture.writer(namespace).as_ref()).await;
        let positions: Vec<u64> = changes.iter().map(|change| change.position.get()).collect();
        assert_eq!(positions, (1..=8).collect::<Vec<u64>>());
    }
}
