//! The position sequence of a namespace (STO-7).

use rusqlite::{Connection, OptionalExtension};

use crate::{Position, Timestamp};

/// The position and recorded time of the last committed write.
pub(super) fn last(connection: &Connection) -> rusqlite::Result<(Position, Option<Timestamp>)> {
    let last = connection
        .query_row(
            "SELECT position, recorded FROM revision ORDER BY position DESC LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    Ok(
        last.map_or((Position::START, None), |(position, recorded)| {
            (
                Position::new(position),
                Some(Timestamp::from_unix_micros(recorded)),
            )
        }),
    )
}
