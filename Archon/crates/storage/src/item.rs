use crate::{Fields, Kind, Namespace, Period, Timestamp};

/// The ID of an item, unique within its namespace and never reused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ItemId(u64);

impl ItemId {
    /// An ID read before, as [`ItemId::get`] gave it.
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    /// The number of this ID.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// An item of a named namespace, which may be beneath the one referring to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ItemRef {
    /// The namespace that holds the item.
    pub namespace: Namespace,
    /// The item's ID there.
    pub id: ItemId,
}

/// One state of an item.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// The item's ID.
    pub id: ItemId,
    /// The item's kind, which no revision changes.
    pub kind: Kind,
    /// The fields in this state.
    pub fields: Fields,
    /// The period in which it held, if it carries one.
    pub held: Option<Period>,
    /// When this state was recorded.
    pub recorded: Timestamp,
}
