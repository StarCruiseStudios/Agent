use crate::{Item, Position, Relation};

/// One write to a namespace.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    /// The write's place in the namespace's sequence.
    pub position: Position,
    /// The state the write recorded.
    pub revision: Revision,
}

/// What a write recorded: a new item or relation, or a new state of one.
#[derive(Clone, Debug, PartialEq)]
pub enum Revision {
    /// A state of an item.
    Item(Item),
    /// A state of a relation.
    Relation(Relation),
}
