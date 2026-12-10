use std::fmt;

/// A part of Archon that opens namespaces, which decides the handles it may get.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Component {
    /// The Collect step.
    Collect,
    /// The Link step.
    Link,
    /// The Analyze step.
    Analyze,
    /// The Approve step.
    Approve,
    /// Exposure.
    Exposure,
    /// Measurement.
    Measurement,
    /// The runtime host.
    RuntimeHost,
    /// The desktop app, which owns no namespace.
    UserSurface,
}

impl fmt::Display for Component {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Collect => "Collect",
            Self::Link => "Link",
            Self::Analyze => "Analyze",
            Self::Approve => "Approve",
            Self::Exposure => "Exposure",
            Self::Measurement => "Measurement",
            Self::RuntimeHost => "the runtime host",
            Self::UserSurface => "the user surface",
        })
    }
}
