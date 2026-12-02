// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use rusqlite::{Connection, OptionalExtension, params};

use super::{ProjectStore, StoreError};
use crate::identity::ProjectPublicKey;
use crate::publication::PublicationError;

const CREATE_NOTES: &str = "CREATE TABLE IF NOT EXISTS local_identity_notes (
    member BLOB PRIMARY KEY CHECK(length(member) = 32),
    note TEXT NOT NULL
) STRICT";

impl ProjectStore {
    pub fn identity_note(&self, member: ProjectPublicKey) -> Result<Option<String>, StoreError> {
        self.check_local_member()?;
        self.check_project(member.project())?;
        if !has_notes_table(&self.conn)? {
            return Ok(None);
        }
        Ok(self
            .conn
            .query_row(
                "SELECT note FROM local_identity_notes WHERE member = ?1",
                [member.as_bytes()],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn set_identity_note(
        &mut self,
        member: ProjectPublicKey,
        note: Option<&str>,
    ) -> Result<(), StoreError> {
        let previous = self.identity_note(member)?;
        if !self.authority.is_verified_member(member) && previous.is_none() {
            return Err(PublicationError::UnverifiedMember.into());
        }
        if previous.as_deref() == note {
            return Ok(());
        }
        let db = self.conn.transaction()?;
        match note {
            Some(note) => {
                db.execute_batch(CREATE_NOTES)?;
                db.execute(
                    "INSERT INTO local_identity_notes VALUES (?1, ?2)
                     ON CONFLICT(member) DO UPDATE SET note = excluded.note",
                    params![member.as_bytes(), note],
                )?;
            }
            None => {
                db.execute(
                    "DELETE FROM local_identity_notes WHERE member = ?1",
                    [member.as_bytes()],
                )?;
            }
        }
        Ok(db.commit()?)
    }
}

pub(super) fn has_notes_table(db: &Connection) -> Result<bool, StoreError> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema
         WHERE type = 'table' AND name = 'local_identity_notes')",
        [],
        |row| row.get(0),
    )?)
}
