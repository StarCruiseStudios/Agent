use crate::Timestamp;

/// Which state of the history a read returns (STO-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AsOf {
    /// The state after every committed write.
    Current,
    /// The state after every write recorded at or before this time.
    Time(Timestamp),
}
