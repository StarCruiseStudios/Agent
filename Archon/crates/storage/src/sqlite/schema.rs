//! The tables of a namespace database.

use std::time::{Duration, Instant};

use rusqlite::{Connection, ErrorCode, TransactionBehavior};

use super::BUSY_TIMEOUT;

/// The schema version this crate reads and writes. A change to the tables
/// raises it and adds a migration.
pub(super) const VERSION: i64 = 1;

/// Every table, each of which only ever takes inserts (STO-5).
pub(super) const TABLES: [&str; 4] = ["revision", "field", "identity", "member"];

const CREATE: &str = "
CREATE TABLE revision (
    position INTEGER PRIMARY KEY,
    recorded INTEGER NOT NULL,
    entry TEXT NOT NULL CHECK (entry IN ('item', 'relation')),
    id INTEGER NOT NULL,
    kind TEXT NOT NULL,
    held_from INTEGER,
    held_until INTEGER
);
CREATE INDEX revision_by_id ON revision (entry, id, position);
CREATE INDEX revision_by_kind ON revision (entry, kind, id);
CREATE TABLE field (
    position INTEGER NOT NULL,
    name TEXT NOT NULL,
    type TEXT NOT NULL,
    value ANY NOT NULL,
    PRIMARY KEY (position, name)
) STRICT;
CREATE TABLE identity (
    kind TEXT NOT NULL,
    key TEXT NOT NULL,
    id INTEGER NOT NULL,
    PRIMARY KEY (kind, key)
);
CREATE TABLE member (
    relation INTEGER NOT NULL,
    ordinal INTEGER NOT NULL,
    namespace TEXT NOT NULL,
    item INTEGER NOT NULL,
    PRIMARY KEY (relation, ordinal)
);
CREATE INDEX member_by_item ON member (namespace, item);
";

pub(super) fn version(connection: &Connection) -> rusqlite::Result<i64> {
    connection.query_row("PRAGMA user_version", [], |row| row.get(0))
}

/// Lets readers go on while a write commits. SQLite does not wait on the busy
/// timeout for this change, so a new database that several writers open at once
/// is retried here.
fn use_write_ahead_log(connection: &Connection) -> rusqlite::Result<()> {
    let started = Instant::now();
    loop {
        match connection.pragma_update(None, "journal_mode", "WAL") {
            Err(error)
                if error.sqlite_error_code() == Some(ErrorCode::DatabaseBusy)
                    && started.elapsed() < BUSY_TIMEOUT =>
            {
                std::thread::sleep(Duration::from_millis(5));
            }
            result => return result,
        }
    }
}

/// Configures a write connection and creates the schema in a new database. The
/// inner error is the version of a schema this crate does not know.
pub(super) fn prepare(connection: &mut Connection) -> rusqlite::Result<Result<(), i64>> {
    connection.busy_timeout(BUSY_TIMEOUT)?;
    use_write_ahead_log(connection)?;
    connection.pragma_update(None, "synchronous", "FULL")?;
    match version(connection)? {
        0 => {}
        VERSION => return Ok(Ok(())),
        other => return Ok(Err(other)),
    }
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // Another writer may have created the schema while this one waited.
    if version(&transaction)? == 0 {
        transaction.execute_batch(CREATE)?;
        for table in TABLES {
            for operation in ["UPDATE", "DELETE"] {
                transaction.execute_batch(&format!(
                    "CREATE TRIGGER {table}_refuses_{operation} BEFORE {operation} ON {table}
                     BEGIN SELECT RAISE(ABORT, 'rows are never changed'); END;"
                ))?;
            }
        }
        transaction.pragma_update(None, "user_version", VERSION)?;
    }
    transaction.commit()?;
    Ok(Ok(()))
}
