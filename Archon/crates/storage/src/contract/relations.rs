//! Relations and which items they may link.

use super::fixture::{ENGINE_NAMESPACES, Fixture, all_changes, insert, kind, named};
use crate::{AsOf, ItemId, ItemRef, Member, Namespace, RelationId, StorageError, WriteGroup};

const NAMESPACES: [Namespace; 7] = [
    Namespace::Collect,
    Namespace::Link,
    Namespace::Analyze,
    Namespace::Approve,
    Namespace::Exposure,
    Namespace::Measurement,
    Namespace::RuntimeHost,
];

/// The namespaces beneath each one, as the design states them.
fn beneath(namespace: Namespace) -> &'static [Namespace] {
    use Namespace::{Analyze, Approve, Collect, Link, Measurement};

    match namespace {
        Collect | Namespace::RuntimeHost => &[],
        Link => &[Collect],
        Analyze => &[Link, Collect],
        Approve => &[Analyze, Collect],
        Namespace::Exposure => &[Approve, Analyze, Collect],
        Measurement => &[Approve, Analyze, Link, Collect],
    }
}

#[tokio::test]
async fn sto_4_a_relation_links_only_items_of_its_namespace_or_beneath() {
    for namespace in ENGINE_NAMESPACES {
        for other in NAMESPACES.into_iter().filter(|other| *other != namespace) {
            // Given
            let fixture = Fixture::new();
            let writer = fixture.writer(namespace);
            let own = insert(writer.as_ref(), "a").await.id;
            let foreign = ItemRef {
                namespace: other,
                id: ItemId::new(9),
            };

            // When
            let mut group = WriteGroup::new();
            let members = vec![
                Member::Stored(ItemRef { namespace, id: own }),
                Member::Stored(foreign),
            ];
            group.insert_relation(kind("link"), members, named("l"));
            let result = writer.write(group).await;

            // Then
            let linked = writer.relations_of(foreign, AsOf::Current).await.unwrap();
            if beneath(namespace).contains(&other) {
                assert!(result.is_ok(), "{namespace} to {other}");
                assert_eq!(linked[0].members[1], foreign);
            } else {
                let expected = StorageError::MemberNotBeneath {
                    namespace,
                    member: other,
                };
                assert_eq!(result, Err(expected));
                assert_eq!(linked, []);
            }
        }
    }
}

#[tokio::test]
async fn a_relation_keeps_its_members_in_order_and_is_found_from_each() {
    for namespace in ENGINE_NAMESPACES {
        // Given
        let fixture = Fixture::new();
        let writer = fixture.writer(namespace);
        let mut group = WriteGroup::new();
        let items = ["a", "b", "c"].map(|name| {
            Member::Inserted(group.insert_item(kind("thing"), None, named(name), None))
        });
        let wide = group.insert_relation(kind("link"), items.to_vec(), named("wide"));
        let back = group.insert_relation(kind("link"), vec![items[2], items[0]], named("back"));

        // When
        let outcome = writer.write(group).await.unwrap();

        // Then
        let stored = writer.items(kind("thing"), AsOf::Current).await.unwrap();
        let of = |index: usize| ItemRef {
            namespace,
            id: stored[index].id,
        };
        let [wide, back] = [wide, back].map(|handle| outcome.relation(handle).unwrap());
        for (member, expected) in [
            (of(0), vec![wide, back]),
            (of(1), vec![wide]),
            (of(2), vec![wide, back]),
        ] {
            let found = writer.relations_of(member, AsOf::Current).await.unwrap();
            let found: Vec<RelationId> = found.iter().map(|relation| relation.id).collect();
            assert_eq!(found, expected);
        }
        let back = writer.relation(back, AsOf::Current).await.unwrap().unwrap();
        assert_eq!(back.members, [of(2), of(0)]);
        assert_eq!(all_changes(writer.as_ref()).await.len(), 5);
    }
}
