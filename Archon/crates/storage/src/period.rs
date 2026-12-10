use crate::{StorageError, Timestamp};

/// The time in which something held, kept apart from when it was recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Period {
    from: Timestamp,
    until: Option<Timestamp>,
}

impl Period {
    /// A period starting at `from`. `until` is `None` while it still holds.
    ///
    /// Fails with [`StorageError::PeriodEndsBeforeStart`] when `until` is
    /// earlier than `from`.
    pub fn new(from: Timestamp, until: Option<Timestamp>) -> Result<Self, StorageError> {
        if until.is_some_and(|until| until < from) {
            Err(StorageError::PeriodEndsBeforeStart)
        } else {
            Ok(Self { from, until })
        }
    }

    /// When it started to hold.
    pub fn from(self) -> Timestamp {
        self.from
    }

    /// When it stopped holding, or `None` while it still holds.
    pub fn until(self) -> Option<Timestamp> {
        self.until
    }
}
