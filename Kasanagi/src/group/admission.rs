// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use rusqlite::{Connection, OptionalExtension, params};

use crate::identity::ProjectPublicKey;
use crate::project_store::ProjectStore;

use super::storage::{group_members, load_group, open_provider, require_owner};
use super::{GroupError, GroupRef, ReaderChange, check_reader};

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS group_admission (
    group_id BLOB PRIMARY KEY NOT NULL CHECK(length(group_id)=16),
    member BLOB NOT NULL CHECK(length(member)=32),
    epoch BLOB NOT NULL CHECK(length(epoch)=8),
    welcome BLOB NOT NULL
) STRICT;";

impl ProjectStore {
    pub fn recover_group_admission(
        &mut self,
        route: GroupRef,
        member: ProjectPublicKey,
    ) -> Result<Option<ReaderChange>, GroupError> {
        self.check_group_project(route)?;
        self.check_local_group_member()?;
        if member.project() != route.project {
            return Err(GroupError::WrongProject);
        }
        let (tx, authority, device) = self.capability_transaction()?;
        require_owner(&tx, route, device.public_key().as_bytes())?;
        tx.require_anchored()?;
        if !authority.is_verified_member(member) {
            return Err(GroupError::UnverifiedMember);
        }
        let provider = open_provider(&tx)?;
        let group = load_group(&provider, route)?;
        check_reader(&group, device)?;
        if !group_members(&group, route.project)?.contains(&member) || !has_table(&tx)? {
            return Ok(None);
        }
        read(&tx, (route, member, group.epoch().as_u64()))
    }
}

pub(super) fn save(
    db: &Connection,
    (route, member, epoch): (GroupRef, ProjectPublicKey, u64),
    welcome: &[u8],
) -> Result<(), GroupError> {
    db.execute_batch(SCHEMA)?;
    db.execute(
        "INSERT INTO group_admission VALUES (?1,?2,?3,?4)
         ON CONFLICT(group_id) DO UPDATE SET member=excluded.member,epoch=excluded.epoch,welcome=excluded.welcome",
        params![route.id, member.as_bytes(), epoch.to_be_bytes(), welcome],
    )?;
    Ok(())
}

pub(super) fn forget(db: &Connection, route: GroupRef) -> Result<(), GroupError> {
    if has_table(db)? {
        db.execute("DELETE FROM group_admission WHERE group_id=?1", [route.id])?;
    }
    Ok(())
}

fn read(
    db: &Connection,
    (route, member, epoch): (GroupRef, ProjectPublicKey, u64),
) -> Result<Option<ReaderChange>, GroupError> {
    Ok(db.query_row(
        "SELECT admission.welcome, control.bytes FROM group_admission admission
         JOIN group_control control ON control.group_id=admission.group_id AND control.epoch=admission.epoch
         WHERE admission.group_id=?1 AND admission.member=?2 AND admission.epoch=?3",
        params![route.id, member.as_bytes(), epoch.to_be_bytes()],
        |row| Ok(ReaderChange { welcome: row.get(0)?, commit: row.get(1)? }),
    ).optional()?)
}

fn has_table(db: &Connection) -> Result<bool, GroupError> {
    Ok(db.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type='table' AND name='group_admission')",
        [],
        |row| row.get(0),
    )?)
}
