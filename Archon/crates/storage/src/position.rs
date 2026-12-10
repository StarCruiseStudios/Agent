/// The place of one write in the sequence of its namespace (STO-7).
///
/// Every write has a greater position than the writes before it. Positions of
/// different namespaces are unrelated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position(u64);

impl Position {
    /// The position before the first write.
    pub const START: Self = Self(0);

    /// A position a reader held before, as [`Position::get`] gave it.
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    /// The number of this position, to be kept and given back to
    /// [`Position::new`].
    pub fn get(self) -> u64 {
        self.0
    }
}
