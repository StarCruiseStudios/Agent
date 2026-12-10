use crate::{Item, ItemHandle, RelationHandle, RelationId};

/// What a committed [`WriteGroup`](crate::WriteGroup) wrote.
#[derive(Clone, Debug, PartialEq)]
pub struct WriteOutcome {
    pub(crate) items: Vec<Item>,
    pub(crate) relations: Vec<RelationId>,
}

impl WriteOutcome {
    /// The item behind `handle`: the one inserted, or the one already holding
    /// its identity key. `None` when this group gave no such handle.
    pub fn item(&self, handle: ItemHandle) -> Option<&Item> {
        self.items.get(handle.0)
    }

    /// The ID of the relation behind `handle`, or `None` when this group gave
    /// no such handle.
    pub fn relation(&self, handle: RelationHandle) -> Option<RelationId> {
        self.relations.get(handle.0).copied()
    }
}
