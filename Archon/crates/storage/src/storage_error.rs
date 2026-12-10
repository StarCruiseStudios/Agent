use std::path::PathBuf;

use crate::{Component, ItemId, Namespace, RelationId};

/// A failure of the storage interface that a caller can act on.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum StorageError {
    /// The data directory was not given as an absolute path, so what it names
    /// would depend on the process's working directory.
    #[error("the data directory must be an absolute path, not {path:?}")]
    RelativeDataDirectory {
        /// The path that was given.
        path: PathBuf,
    },
    /// The component does not own the namespace it asked to write.
    #[error("{component} may not write the {namespace} namespace")]
    WriteDenied {
        /// The component that asked.
        component: Component,
        /// The namespace it asked for.
        namespace: Namespace,
    },
    /// The namespace is not beneath the component that asked to read it.
    #[error("{component} may not read the {namespace} namespace")]
    ReadDenied {
        /// The component that asked.
        component: Component,
        /// The namespace it asked for.
        namespace: Namespace,
    },
    /// No engine keeps this namespace's items yet.
    #[error("no engine keeps the {namespace} namespace yet")]
    EngineUnavailable {
        /// The namespace asked for.
        namespace: Namespace,
    },
    /// The engine or the file system failed.
    #[error("storing the {namespace} namespace failed: {message}")]
    Engine {
        /// The namespace being read or written.
        namespace: Namespace,
        /// What the engine reported.
        message: String,
    },
    /// The stored data has a form this version of Archon does not know.
    #[error("the {namespace} namespace has unknown schema version {version}")]
    UnsupportedSchema {
        /// The namespace opened.
        namespace: Namespace,
        /// The version found.
        version: i64,
    },
    /// A kind was given no name.
    #[error("a kind must have a name")]
    EmptyKind,
    /// An identity key was given no part.
    #[error("an identity key must have at least one part")]
    EmptyIdentityKey,
    /// A period was given an end before its start.
    #[error("a period may not end before it starts")]
    PeriodEndsBeforeStart,
    /// A field held a floating point value that is not a number.
    #[error("a field may not hold NaN")]
    NotANumber,
    /// The namespace holds no item with this ID.
    #[error("there is no item {}", id.get())]
    UnknownItem {
        /// The ID given.
        id: ItemId,
    },
    /// The namespace holds no relation with this ID.
    #[error("there is no relation {}", id.get())]
    UnknownRelation {
        /// The ID given.
        id: RelationId,
    },
    /// A relation was given fewer than two members.
    #[error("a relation links at least two items")]
    TooFewMembers,
    /// A member named an item handle that its write group did not give.
    #[error("the write group inserted no item for this handle")]
    UnknownHandle,
    /// A member belongs to a namespace that is not beneath the one written.
    #[error("a relation in {namespace} may not refer to an item in {member}")]
    MemberNotBeneath {
        /// The namespace written.
        namespace: Namespace,
        /// The namespace of the member.
        member: Namespace,
    },
}
