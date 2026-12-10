//! Carries out a write group in one transaction.

use rusqlite::types::ToSql;
use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, params};

use super::{SqliteNamespace, read, sequence};
use crate::access_rules::may_refer_to;
use crate::write_group::{Member, Write};
use crate::{
    AsOf, Clock, Fields, IdentityKey, Item, ItemId, ItemRef, Kind, Period, RelationId,
    StorageError, Timestamp, Value, WriteGroup, WriteOutcome,
};

impl SqliteNamespace {
    pub(crate) fn write(
        &self,
        group: &WriteGroup,
        clock: &dyn Clock,
    ) -> Result<WriteOutcome, StorageError> {
        let mut connection = self.open_for_write()?;
        // Dropping the transaction on any failure below rolls the group back.
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| self.failure(error))?;
        let (last, last_recorded) =
            sequence::last(&transaction).map_err(|error| self.failure(error))?;
        let now = clock.now();
        let mut writer = GroupWriter {
            engine: self,
            transaction: &transaction,
            position: last.get(),
            recorded: last_recorded.map_or(now, |last| now.max(last)),
            outcome: WriteOutcome {
                items: Vec::new(),
                relations: Vec::new(),
            },
        };
        for write in &group.writes {
            writer.apply(write)?;
        }
        let outcome = writer.outcome;
        transaction.commit().map_err(|error| self.failure(error))?;
        Ok(outcome)
    }
}

struct GroupWriter<'a> {
    engine: &'a SqliteNamespace,
    transaction: &'a Transaction<'a>,
    position: u64,
    recorded: Timestamp,
    outcome: WriteOutcome,
}

/// The columns of one `revision` row besides its position and time.
struct Row<'a> {
    entry: &'static str,
    /// `None` for a first state, whose ID is its position.
    id: Option<u64>,
    kind: &'a str,
    held: Option<Period>,
    fields: &'a Fields,
}

impl GroupWriter<'_> {
    fn apply(&mut self, write: &Write) -> Result<(), StorageError> {
        match write {
            Write::InsertItem {
                kind,
                key,
                fields,
                held,
            } => self.insert_item(kind, key.as_ref(), fields, *held),
            Write::ReviseItem { id, fields, held } => self.revise_item(*id, fields, *held),
            Write::InsertRelation {
                kind,
                members,
                fields,
            } => self.insert_relation(kind, members, fields),
            Write::ReviseRelation { id, fields } => self.revise_relation(*id, fields),
        }
    }

    fn insert_item(
        &mut self,
        kind: &Kind,
        key: Option<&IdentityKey>,
        fields: &Fields,
        held: Option<Period>,
    ) -> Result<(), StorageError> {
        if let Some(key) = key
            && let Some(id) = self.item_with_key(kind, key)?
        {
            let existing = self.stored_item(id)?;
            self.outcome.items.push(existing);
            return Ok(());
        }
        let id = ItemId::new(self.append(Row {
            entry: "item",
            id: None,
            kind: kind.as_str(),
            held,
            fields,
        })?);
        if let Some(key) = key {
            self.execute(
                "INSERT INTO identity (kind, key, id) VALUES (?1, ?2, ?3)",
                params![kind.as_str(), key.encoded(), id.get()],
            )?;
        }
        self.outcome.items.push(Item {
            id,
            kind: kind.clone(),
            fields: fields.clone(),
            held,
            recorded: self.recorded,
        });
        Ok(())
    }

    fn revise_item(
        &mut self,
        id: ItemId,
        fields: &Fields,
        held: Option<Period>,
    ) -> Result<(), StorageError> {
        let current = self.stored_item(id)?;
        self.append(Row {
            entry: "item",
            id: Some(id.get()),
            kind: current.kind.as_str(),
            held,
            fields,
        })?;
        Ok(())
    }

    fn insert_relation(
        &mut self,
        kind: &Kind,
        members: &[Member],
        fields: &Fields,
    ) -> Result<(), StorageError> {
        if members.len() < 2 {
            return Err(StorageError::TooFewMembers);
        }
        let members = members
            .iter()
            .map(|member| self.resolve(*member))
            .collect::<Result<Vec<_>, _>>()?;
        let id = self.append(Row {
            entry: "relation",
            id: None,
            kind: kind.as_str(),
            held: None,
            fields,
        })?;
        for (ordinal, member) in members.iter().enumerate() {
            self.execute(
                "INSERT INTO member (relation, ordinal, namespace, item) VALUES (?1, ?2, ?3, ?4)",
                params![
                    id,
                    ordinal,
                    member.namespace.directory_name(),
                    member.id.get()
                ],
            )?;
        }
        self.outcome.relations.push(RelationId::new(id));
        Ok(())
    }

    fn revise_relation(&mut self, id: RelationId, fields: &Fields) -> Result<(), StorageError> {
        let current = read::relation(self.transaction, id, AsOf::Current)
            .map_err(|error| self.engine.failure(error))?
            .ok_or(StorageError::UnknownRelation { id })?;
        self.append(Row {
            entry: "relation",
            id: Some(id.get()),
            kind: current.kind.as_str(),
            held: None,
            fields,
        })?;
        Ok(())
    }

    fn resolve(&self, member: Member) -> Result<ItemRef, StorageError> {
        let own = self.engine.namespace;
        match member {
            Member::Inserted(handle) => self
                .outcome
                .items
                .get(handle.0)
                .map(|item| ItemRef {
                    namespace: own,
                    id: item.id,
                })
                .ok_or(StorageError::UnknownHandle),
            Member::Stored(item) if item.namespace == own => {
                self.stored_item(item.id)?;
                Ok(item)
            }
            Member::Stored(item) if may_refer_to(own, item.namespace) => Ok(item),
            Member::Stored(item) => Err(StorageError::MemberNotBeneath {
                namespace: own,
                member: item.namespace,
            }),
        }
    }

    fn item_with_key(
        &self,
        kind: &Kind,
        key: &IdentityKey,
    ) -> Result<Option<ItemId>, StorageError> {
        self.transaction
            .query_row(
                "SELECT id FROM identity WHERE kind = ?1 AND key = ?2",
                params![kind.as_str(), key.encoded()],
                |row| row.get(0).map(ItemId::new),
            )
            .optional()
            .map_err(|error| self.engine.failure(error))
    }

    fn stored_item(&self, id: ItemId) -> Result<Item, StorageError> {
        read::item(self.transaction, id, AsOf::Current)
            .map_err(|error| self.engine.failure(error))?
            .ok_or(StorageError::UnknownItem { id })
    }

    /// Takes the next position and inserts the row and its fields there.
    fn append(&mut self, row: Row<'_>) -> Result<u64, StorageError> {
        self.position += 1;
        self.execute(
            "INSERT INTO revision (position, recorded, entry, id, kind, held_from, held_until)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                self.position,
                self.recorded.unix_micros(),
                row.entry,
                row.id.unwrap_or(self.position),
                row.kind,
                row.held.map(|held| held.from().unix_micros()),
                row.held
                    .and_then(|held| held.until())
                    .map(Timestamp::unix_micros),
            ],
        )?;
        for (name, value) in row.fields.iter() {
            let (type_name, stored): (&str, &dyn ToSql) = match value {
                Value::Bool(value) => ("bool", value),
                Value::Integer(value) => ("integer", value),
                Value::Real(value) if value.is_nan() => return Err(StorageError::NotANumber),
                Value::Real(value) => ("real", value),
                Value::Text(value) => ("text", value),
                Value::Bytes(value) => ("bytes", value),
            };
            self.execute(
                "INSERT INTO field (position, name, type, value) VALUES (?1, ?2, ?3, ?4)",
                params![self.position, name, type_name, stored],
            )?;
        }
        Ok(self.position)
    }

    fn execute(&self, sql: &str, parameters: &[&dyn ToSql]) -> Result<(), StorageError> {
        self.transaction
            .prepare_cached(sql)
            .and_then(|mut statement| statement.execute(parameters))
            .map_err(|error| self.engine.failure(error))?;
        Ok(())
    }
}
