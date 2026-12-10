use crate::{Fields, ItemRef, Kind, Timestamp};

/// The ID of a relation, unique within its namespace and never reused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelationId(u64);

impl RelationId {
    /// An ID read before, as [`RelationId::get`] gave it.
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    /// The number of this ID.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// One state of a typed link between two or more items.
#[derive(Clone, Debug, PartialEq)]
pub struct Relation {
    /// The relation's ID.
    pub id: RelationId,
    /// The relation's kind, which no revision changes.
    pub kind: Kind,
    /// The items linked, in the order given, which no revision changes.
    pub members: Vec<ItemRef>,
    /// The fields in this state.
    pub fields: Fields,
    /// When this state was recorded.
    pub recorded: Timestamp,
}
