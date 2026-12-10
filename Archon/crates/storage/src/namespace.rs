use std::fmt;

/// A separately owned part of Archon's data.
///
/// Each step owns one, as do Exposure, Measurement, and the runtime host. Only
/// the owner is ever given a write handle to it (STO-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Namespace {
    /// Records and their facts.
    Collect,
    /// Associations between records.
    Link,
    /// Claims, findings, questions, and proposals.
    Analyze,
    /// Decisions, outputs, and versions.
    Approve,
    /// What the exposure job wrote, where, and from which version.
    Exposure,
    /// Measurements, runs, and metric values.
    Measurement,
    /// The request queue and model usage, which belong to no step.
    RuntimeHost,
}

impl Namespace {
    /// The namespace whose [`Namespace::directory_name`] is `name`.
    pub(crate) fn from_directory_name(name: &str) -> Option<Self> {
        [
            Self::Collect,
            Self::Link,
            Self::Analyze,
            Self::Approve,
            Self::Exposure,
            Self::Measurement,
            Self::RuntimeHost,
        ]
        .into_iter()
        .find(|namespace| namespace.directory_name() == name)
    }

    pub(crate) fn directory_name(self) -> &'static str {
        match self {
            Self::Collect => "collect",
            Self::Link => "link",
            Self::Analyze => "analyze",
            Self::Approve => "approve",
            Self::Exposure => "exposure",
            Self::Measurement => "measurement",
            Self::RuntimeHost => "runtime-host",
        }
    }
}

impl fmt::Display for Namespace {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.directory_name())
    }
}
