//! Positions and reads of what is new (STO-7).

use super::fixture::{ENGINE_NAMESPACES, Fixture, all_changes, insert, kind, named};
use crate::{Member, Position, Revision, WriteGroup};

#[tokio::test]
async fn sto_7_every_write_takes_the_next_position_of_its_namespace() {
    for namespace in ENGINE_NAMESPACES {
        // Given
        let fixture = Fixture::new();
        let writer = fixture.writer(namespace);
        let id = insert(writer.as_ref(), "a").await.id;

        // When
        let mut group = WriteGroup::new();
        let other = group.insert_item(kind("thing"), None, named("b"), None);
        group.revise_item(id, named("a2"), None);
        let members = vec![Member::Inserted(other); 2];
        let link = group.insert_relation(kind("link"), members, named("l"));
        let outcome = writer.write(group).await.unwrap();
        let mut group = WriteGroup::new();
        group.revise_relation(outcome.relation(link).unwrap(), named("l2"));
        writer.write(group).await.unwrap();

        // Then
        let changes = all_changes(writer.as_ref()).await;
        let positions: Vec<u64> = changes.iter().map(|change| change.position.get()).collect();
        assert_eq!(positions, [1, 2, 3, 4, 5], "{namespace}");
        let written: Vec<_> = changes
            .iter()
            .map(|change| match &change.revision {
                Revision::Item(item) => item.fields.clone(),
                Revision::Relation(relation) => relation.fields.clone(),
            })
            .collect();
        assert_eq!(written, ["a", "b", "a2", "l", "l2"].map(named));
    }
}

#[tokio::test]
async fn sto_7_reading_from_a_position_returns_only_the_writes_after_it() {
    for namespace in ENGINE_NAMESPACES {
        // Given
        let fixture = Fixture::new();
        let writer = fixture.writer(namespace);
        for name in ["a", "b", "c", "d"] {
            insert(writer.as_ref(), name).await;
        }
        let changes = all_changes(writer.as_ref()).await;

        for (position, skipped) in [
            (0, 0),
            (1, 1),
            (2, 2),
            (3, 3),
            (4, 4),
            (5, 4),
            (u64::MAX, 4),
        ] {
            // When
            let after = writer.changes_after(Position::new(position)).await.unwrap();

            // Then
            assert_eq!(after, changes[skipped..], "{namespace} from {position}");
        }
    }
}

#[tokio::test]
async fn sto_7_each_namespace_has_its_own_sequence() {
    // Given
    let fixture = Fixture::new();
    for namespace in ENGINE_NAMESPACES {
        let writer = fixture.writer(namespace);
        assert_eq!(all_changes(writer.as_ref()).await, []);

        // When
        insert(writer.as_ref(), "a").await;

        // Then
        let changes = all_changes(writer.as_ref()).await;
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].position, Position::new(1));
    }
}
