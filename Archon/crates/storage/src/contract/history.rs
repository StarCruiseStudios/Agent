//! Revisions and reads of earlier states (STO-5), and what an item holds.

use super::fixture::{ENGINE_NAMESPACES, Fixture, insert, kind, named};
use crate::{
    AsOf, Fields, ItemId, ItemRef, Member, NamespaceWriter, Period, Timestamp, Value, WriteGroup,
};

fn at(micros: i64) -> AsOf {
    AsOf::Time(Timestamp::from_unix_micros(micros))
}

async fn revise(writer: &dyn NamespaceWriter, id: ItemId, name: &str) {
    let mut group = WriteGroup::new();
    group.revise_item(id, named(name), None);
    writer.write(group).await.unwrap();
}

#[tokio::test]
async fn sto_5_a_read_as_of_any_earlier_time_returns_the_state_that_held_then() {
    for namespace in ENGINE_NAMESPACES {
        // Given
        let fixture = Fixture::new();
        let writer = fixture.writer(namespace);
        fixture.set_time(100);
        let id = insert(writer.as_ref(), "first").await.id;
        fixture.set_time(200);
        revise(writer.as_ref(), id, "second").await;
        fixture.set_time(300);
        revise(writer.as_ref(), id, "third").await;

        for (time, expected) in [
            (at(i64::MIN), None),
            (at(99), None),
            (at(100), Some(("first", 100))),
            (at(199), Some(("first", 100))),
            (at(200), Some(("second", 200))),
            (at(299), Some(("second", 200))),
            (at(300), Some(("third", 300))),
            (at(i64::MAX), Some(("third", 300))),
            (AsOf::Current, Some(("third", 300))),
        ] {
            // When
            let item = writer.item(id, time).await.unwrap();
            let listed = writer.items(kind("thing"), time).await.unwrap();

            // Then
            let state = item
                .as_ref()
                .map(|item| (item.fields.clone(), item.recorded.unix_micros()));
            let expected = expected.map(|(name, recorded)| (named(name), recorded));
            assert_eq!(state, expected, "{namespace} {time:?}");
            assert_eq!(listed, item.into_iter().collect::<Vec<_>>());
        }
    }
}

#[tokio::test]
async fn sto_5_a_relation_read_as_of_an_earlier_time_returns_the_state_that_held_then() {
    for namespace in ENGINE_NAMESPACES {
        // Given
        let fixture = Fixture::new();
        let writer = fixture.writer(namespace);
        fixture.set_time(100);
        let ends = [
            insert(writer.as_ref(), "a").await.id,
            insert(writer.as_ref(), "b").await.id,
        ];
        let member = ItemRef {
            namespace,
            id: ends[0],
        };
        fixture.set_time(200);
        let mut group = WriteGroup::new();
        let members = ends.map(|id| Member::Stored(ItemRef { namespace, id }));
        let handle = group.insert_relation(kind("link"), members.to_vec(), named("first"));
        let id = writer.write(group).await.unwrap().relation(handle).unwrap();
        fixture.set_time(300);
        let mut group = WriteGroup::new();
        group.revise_relation(id, named("second"));
        writer.write(group).await.unwrap();

        for (time, expected) in [
            (at(199), None),
            (at(200), Some("first")),
            (at(299), Some("first")),
            (at(300), Some("second")),
            (AsOf::Current, Some("second")),
        ] {
            // When
            let relation = writer.relation(id, time).await.unwrap();
            let linked = writer.relations_of(member, time).await.unwrap();

            // Then
            let fields = relation.as_ref().map(|relation| relation.fields.clone());
            assert_eq!(fields, expected.map(named), "{namespace} {time:?}");
            assert_eq!(linked, relation.into_iter().collect::<Vec<_>>());
        }
    }
}

#[tokio::test]
async fn sto_5_a_clock_that_goes_back_does_not_change_an_earlier_state() {
    for namespace in ENGINE_NAMESPACES {
        // Given
        let fixture = Fixture::new();
        let writer = fixture.writer(namespace);
        fixture.set_time(500);
        let id = insert(writer.as_ref(), "first").await.id;

        // When
        fixture.set_time(100);
        revise(writer.as_ref(), id, "second").await;

        // Then
        assert_eq!(writer.item(id, at(499)).await.unwrap(), None);
        let revised = writer.item(id, at(500)).await.unwrap().unwrap();
        assert_eq!(revised.fields, named("second"));
        assert_eq!(revised.recorded, Timestamp::from_unix_micros(500));
    }
}

#[tokio::test]
async fn every_value_and_period_is_read_back_as_written() {
    let every_value = Fields::new()
        .with("no", Value::Bool(false))
        .with("yes", Value::Bool(true))
        .with("least", Value::Integer(i64::MIN))
        .with("most", Value::Integer(i64::MAX))
        .with("real", Value::Real(0.1 + 0.2))
        .with("whole real", Value::Real(2.0))
        .with("infinite", Value::Real(f64::NEG_INFINITY))
        .with("empty text", Value::Text(String::new()))
        .with("numeric text", Value::Text("007".to_owned()))
        .with("empty bytes", Value::Bytes(Vec::new()))
        .with("bytes", Value::Bytes(vec![0, 255]));
    let moment = Timestamp::from_unix_micros(5);
    let periods = [
        None,
        Some(Period::new(moment, None).unwrap()),
        Some(Period::new(moment, Some(moment)).unwrap()),
    ];
    for namespace in ENGINE_NAMESPACES {
        for held in periods {
            for fields in [Fields::new(), every_value.clone()] {
                // Given
                let fixture = Fixture::new();
                let writer = fixture.writer(namespace);
                let mut group = WriteGroup::new();
                let handle = group.insert_item(kind("thing"), None, fields.clone(), held);

                // When
                let written = writer.write(group).await.unwrap().item(handle).cloned();
                let id = written.as_ref().unwrap().id;
                let read = writer.item(id, AsOf::Current).await.unwrap();

                // Then
                assert_eq!(read, written);
                let read = read.unwrap();
                assert_eq!((read.fields, read.held), (fields, held));
            }
        }
    }
}
