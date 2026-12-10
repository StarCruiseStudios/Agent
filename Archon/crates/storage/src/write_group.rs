use crate::{Fields, IdentityKey, ItemId, ItemRef, Kind, Period, RelationId};

/// Writes to one namespace that become visible all at once or not at all
/// (STO-10). Writes are carried out in the order they were added.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WriteGroup {
    pub(crate) writes: Vec<Write>,
    items: usize,
    relations: usize,
}

/// Names an item inserted by the group that gave it. It means nothing in
/// another group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemHandle(pub(crate) usize);

/// Names a relation inserted by the group that gave it. It means nothing in
/// another group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelationHandle(pub(crate) usize);

/// An item a new relation links.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Member {
    /// An item inserted earlier in the same group.
    Inserted(ItemHandle),
    /// A stored item, of the written namespace or of one beneath it.
    Stored(ItemRef),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Write {
    InsertItem {
        kind: Kind,
        key: Option<IdentityKey>,
        fields: Fields,
        held: Option<Period>,
    },
    ReviseItem {
        id: ItemId,
        fields: Fields,
        held: Option<Period>,
    },
    InsertRelation {
        kind: Kind,
        members: Vec<Member>,
        fields: Fields,
    },
    ReviseRelation {
        id: RelationId,
        fields: Fields,
    },
}

impl WriteGroup {
    /// A group with no write.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an item. When `key` is present among the items of `kind`, the
    /// write adds nothing and its handle names the existing item (STO-3).
    pub fn insert_item(
        &mut self,
        kind: Kind,
        key: Option<IdentityKey>,
        fields: Fields,
        held: Option<Period>,
    ) -> ItemHandle {
        self.writes.push(Write::InsertItem {
            kind,
            key,
            fields,
            held,
        });
        self.items += 1;
        ItemHandle(self.items - 1)
    }

    /// Records a new state of an item. `fields` and `held` replace the earlier
    /// ones whole, and the earlier state stays readable (STO-5).
    pub fn revise_item(&mut self, id: ItemId, fields: Fields, held: Option<Period>) {
        self.writes.push(Write::ReviseItem { id, fields, held });
    }

    /// Adds a relation among two or more items.
    pub fn insert_relation(
        &mut self,
        kind: Kind,
        members: Vec<Member>,
        fields: Fields,
    ) -> RelationHandle {
        self.writes.push(Write::InsertRelation {
            kind,
            members,
            fields,
        });
        self.relations += 1;
        RelationHandle(self.relations - 1)
    }

    /// Records a new state of a relation. `fields` replace the earlier ones
    /// whole.
    pub fn revise_relation(&mut self, id: RelationId, fields: Fields) {
        self.writes.push(Write::ReviseRelation { id, fields });
    }
}
