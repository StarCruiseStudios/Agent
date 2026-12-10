//! Reads of current and earlier states, and of changes.

use rusqlite::types::{FromSql, Type, ValueRef};
use rusqlite::{Connection, Params, Row, params};

use super::SqliteNamespace;
use crate::{
    AsOf, Change, Fields, Item, ItemId, ItemRef, Kind, Namespace, Period, Position, Relation,
    RelationId, Revision, StorageError, Timestamp, Value,
};

const COLUMNS: &str = "position, recorded, entry, id, kind, held_from, held_until";

/// Keeps the newest row of each entry recorded at or before `?1`.
const LATEST: &str = "recorded <= ?1 AND position = (SELECT MAX(later.position)
    FROM revision AS later
    WHERE later.entry = revision.entry AND later.id = revision.id AND later.recorded <= ?1)";

impl SqliteNamespace {
    pub(crate) fn item(&self, id: ItemId, at: AsOf) -> Result<Option<Item>, StorageError> {
        self.read(|connection| item(connection, id, at))
    }

    pub(crate) fn items(&self, kind: &Kind, at: AsOf) -> Result<Vec<Item>, StorageError> {
        self.read(|connection| {
            let sql = format!(
                "SELECT {COLUMNS} FROM revision
                 WHERE entry = 'item' AND kind = ?2 AND {LATEST} ORDER BY id"
            );
            let parameters = params![bound(at), kind.as_str()];
            rows(connection, &sql, parameters, |row| {
                item_from(connection, row)
            })
        })
    }

    pub(crate) fn relation(
        &self,
        id: RelationId,
        at: AsOf,
    ) -> Result<Option<Relation>, StorageError> {
        self.read(|connection| relation(connection, id, at))
    }

    pub(crate) fn relations_of(
        &self,
        member: ItemRef,
        at: AsOf,
    ) -> Result<Vec<Relation>, StorageError> {
        self.read(|connection| {
            let sql = format!(
                "SELECT {COLUMNS} FROM revision
                 WHERE entry = 'relation' AND {LATEST}
                 AND id IN (SELECT relation FROM member WHERE namespace = ?2 AND item = ?3)
                 ORDER BY id"
            );
            let parameters = params![
                bound(at),
                member.namespace.directory_name(),
                member.id.get()
            ];
            rows(connection, &sql, parameters, |row| {
                relation_from(connection, row)
            })
        })
    }

    pub(crate) fn changes_after(&self, position: Position) -> Result<Vec<Change>, StorageError> {
        self.read(|connection| {
            let sql =
                format!("SELECT {COLUMNS} FROM revision WHERE position > ?1 ORDER BY position");
            // No stored position exceeds `i64::MAX`, SQLite's largest integer.
            let after = i64::try_from(position.get()).unwrap_or(i64::MAX);
            rows(connection, &sql, params![after], |row| {
                let entry: String = row.get("entry")?;
                Ok(Change {
                    position: Position::new(row.get("position")?),
                    revision: if entry == "item" {
                        Revision::Item(item_from(connection, row)?)
                    } else {
                        Revision::Relation(relation_from(connection, row)?)
                    },
                })
            })
        })
    }
}

pub(super) fn item(
    connection: &Connection,
    id: ItemId,
    at: AsOf,
) -> rusqlite::Result<Option<Item>> {
    let sql =
        format!("SELECT {COLUMNS} FROM revision WHERE entry = 'item' AND id = ?2 AND {LATEST}");
    let found = rows(connection, &sql, params![bound(at), id.get()], |row| {
        item_from(connection, row)
    })?;
    Ok(found.into_iter().next())
}

pub(super) fn relation(
    connection: &Connection,
    id: RelationId,
    at: AsOf,
) -> rusqlite::Result<Option<Relation>> {
    let sql =
        format!("SELECT {COLUMNS} FROM revision WHERE entry = 'relation' AND id = ?2 AND {LATEST}");
    let found = rows(connection, &sql, params![bound(at), id.get()], |row| {
        relation_from(connection, row)
    })?;
    Ok(found.into_iter().next())
}

/// The latest recorded time a read as of `at` includes.
fn bound(at: AsOf) -> i64 {
    match at {
        AsOf::Current => i64::MAX,
        AsOf::Time(time) => time.unix_micros(),
    }
}

fn rows<T>(
    connection: &Connection,
    sql: &str,
    parameters: impl Params,
    map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> rusqlite::Result<Vec<T>> {
    connection
        .prepare_cached(sql)?
        .query_map(parameters, map)?
        .collect()
}

fn item_from(connection: &Connection, row: &Row<'_>) -> rusqlite::Result<Item> {
    let from: Option<i64> = row.get("held_from")?;
    let until: Option<i64> = row.get("held_until")?;
    let held = from
        .map(|from| {
            Period::new(
                Timestamp::from_unix_micros(from),
                until.map(Timestamp::from_unix_micros),
            )
        })
        .transpose()
        .map_err(corrupt)?;
    Ok(Item {
        id: ItemId::new(row.get("id")?),
        kind: kind_from(row)?,
        fields: fields(connection, row.get("position")?)?,
        held,
        recorded: Timestamp::from_unix_micros(row.get("recorded")?),
    })
}

fn relation_from(connection: &Connection, row: &Row<'_>) -> rusqlite::Result<Relation> {
    let id: u64 = row.get("id")?;
    let members = rows(
        connection,
        "SELECT namespace, item FROM member WHERE relation = ?1 ORDER BY ordinal",
        params![id],
        |member| {
            let name: String = member.get("namespace")?;
            Ok(ItemRef {
                namespace: Namespace::from_directory_name(&name)
                    .ok_or_else(|| corrupt(format!("unknown namespace {name}")))?,
                id: ItemId::new(member.get("item")?),
            })
        },
    )?;
    Ok(Relation {
        id: RelationId::new(id),
        kind: kind_from(row)?,
        members,
        fields: fields(connection, row.get("position")?)?,
        recorded: Timestamp::from_unix_micros(row.get("recorded")?),
    })
}

fn kind_from(row: &Row<'_>) -> rusqlite::Result<Kind> {
    Kind::new(row.get::<_, String>("kind")?).map_err(corrupt)
}

fn fields(connection: &Connection, position: u64) -> rusqlite::Result<Fields> {
    let named = rows(
        connection,
        "SELECT name, type, value FROM field WHERE position = ?1",
        params![position],
        |row| {
            let name: String = row.get("name")?;
            let type_name: String = row.get("type")?;
            Ok((name, value(&type_name, row.get_ref("value")?)?))
        },
    )?;
    Ok(named
        .into_iter()
        .fold(Fields::new(), |fields, (name, value)| {
            fields.with(name, value)
        }))
}

fn value(type_name: &str, stored: ValueRef<'_>) -> rusqlite::Result<Value> {
    fn typed<T: FromSql>(stored: ValueRef<'_>) -> rusqlite::Result<T> {
        T::column_result(stored).map_err(corrupt)
    }

    match type_name {
        "bool" => typed(stored).map(Value::Bool),
        "integer" => typed(stored).map(Value::Integer),
        "real" => typed(stored).map(Value::Real),
        "text" => typed(stored).map(Value::Text),
        "bytes" => typed(stored).map(Value::Bytes),
        other => Err(corrupt(format!("unknown field type {other}"))),
    }
}

/// A stored row that does not have the form this crate writes.
fn corrupt(cause: impl std::fmt::Display) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, Type::Null, cause.to_string().into())
}
