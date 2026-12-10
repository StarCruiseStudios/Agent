use std::fmt;

/// One way a workspace member breaks the dependency rules.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Violation {
    /// An `archon-*` dependency the table does not mark.
    UnmarkedEdge { from: String, to: String },
    /// A storage engine library declared outside `archon-storage`.
    EngineOutsideStorage { member: String, dependency: String },
    /// A network or process crate declared outside `archon-model-access`.
    NetworkOutsideModelAccess { member: String, dependency: String },
    /// A chain of dependencies from `archon-collect` to model access.
    CollectReachesModelAccess { path: Vec<String> },
}

impl fmt::Display for Violation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnmarkedEdge { from, to } => write!(
                formatter,
                "{from} depends on {to}, which docs/architecture.md does not mark"
            ),
            Self::EngineOutsideStorage { member, dependency } => write!(
                formatter,
                "{member} depends on the engine {dependency}; only archon-storage may (STO-9)"
            ),
            Self::NetworkOutsideModelAccess { member, dependency } => write!(
                formatter,
                "{member} depends on {dependency}; only archon-model-access may (MDA-1)"
            ),
            Self::CollectReachesModelAccess { path } => write!(
                formatter,
                "archon-collect reaches model access through {} (COL-6)",
                path.join(" -> ")
            ),
        }
    }
}
