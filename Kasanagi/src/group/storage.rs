// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;

use openmls::prelude::MlsGroup;
pub(super) use openmls_libcrux_crypto::Provider;
use openmls_traits::OpenMlsProvider;
use rusqlite::{Connection, OptionalExtension};

use super::{GroupError, GroupRef};
use crate::identity::{ProjectId, ProjectPublicKey};

#[derive(Clone, Copy)]
pub(super) struct GroupState<'state> {
    pub route: GroupRef,
    pub group: &'state MlsGroup,
}

pub(super) fn open_provider(connection: &Connection) -> Result<Provider, GroupError> {
    let provider = Provider::new().map_err(|_| GroupError::Mls)?;
    let mut rows = connection.prepare("SELECT key, value FROM mls_storage ORDER BY key")?;
    let storage = rows
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    *provider
        .storage()
        .values
        .write()
        .map_err(|_| GroupError::Mls)? = storage;
    Ok(provider)
}

pub(super) fn save_provider(
    connection: &Connection,
    provider: &Provider,
) -> Result<(), GroupError> {
    if connection.is_autocommit() {
        return Err(GroupError::Mls);
    }
    let values = provider
        .storage()
        .values
        .read()
        .map_err(|_| GroupError::Mls)?;
    let mut ordered: Vec<_> = values.iter().collect();
    ordered.sort_unstable_by_key(|(key, _)| *key);
    connection.execute("DELETE FROM mls_storage", [])?;
    let mut insert = connection.prepare("INSERT INTO mls_storage (key, value) VALUES (?1, ?2)")?;
    for (key, value) in ordered {
        insert.execute(rusqlite::params![key, value])?;
    }
    Ok(())
}

pub(crate) fn initialize(connection: &mut Connection) -> Result<(), rusqlite::Error> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS mls_storage(key BLOB PRIMARY KEY, value BLOB NOT NULL);
         CREATE TABLE IF NOT EXISTS reader_group(id BLOB PRIMARY KEY, owner BLOB NOT NULL);
         CREATE TABLE IF NOT EXISTS group_enrollment(package BLOB PRIMARY KEY);
         CREATE TABLE IF NOT EXISTS group_pages(page_id BLOB PRIMARY KEY, group_id BLOB NOT NULL);
         CREATE TABLE IF NOT EXISTS group_control(
            group_id BLOB NOT NULL, epoch BLOB NOT NULL, bytes BLOB NOT NULL, PRIMARY KEY(group_id, epoch));
         CREATE TABLE IF NOT EXISTS group_applied_control(
            group_id BLOB NOT NULL, message BLOB NOT NULL, PRIMARY KEY(group_id, message));
         CREATE TABLE IF NOT EXISTS group_outbox(
            group_id BLOB NOT NULL, request BLOB PRIMARY KEY, epoch BLOB NOT NULL, policy BLOB NOT NULL,
            bytes BLOB NOT NULL, delivered INTEGER NOT NULL DEFAULT 0);
         CREATE TABLE IF NOT EXISTS group_inbox_pages(
            page BLOB NOT NULL, group_id BLOB NOT NULL, author BLOB NOT NULL, request BLOB NOT NULL,
            PRIMARY KEY (group_id, author, request));
         CREATE INDEX IF NOT EXISTS inbox_by_local_page ON group_inbox_pages(page, group_id);
         CREATE TABLE IF NOT EXISTS group_inbox(
            group_id BLOB NOT NULL, author BLOB NOT NULL, request BLOB NOT NULL, bytes BLOB NOT NULL,
            body BLOB NOT NULL, PRIMARY KEY(author, request));",
    )
}

pub(super) fn save_control(
    db: &Connection,
    route: GroupRef,
    epoch: u64,
    bytes: &[u8],
) -> Result<(), GroupError> {
    db.execute(
        "INSERT INTO group_control VALUES (?1, ?2, ?3)",
        rusqlite::params![route.id, epoch.to_be_bytes(), bytes],
    )?;
    Ok(())
}

pub(super) fn read_control(
    db: &Connection,
    route: GroupRef,
    epoch: u64,
) -> Result<Option<Vec<u8>>, GroupError> {
    Ok(db
        .query_row(
            "SELECT bytes FROM group_control WHERE group_id=?1 AND epoch=?2",
            rusqlite::params![route.id, epoch.to_be_bytes()],
            |row| row.get(0),
        )
        .optional()?)
}

pub(super) fn load_group(provider: &Provider, route: GroupRef) -> Result<MlsGroup, GroupError> {
    MlsGroup::load(provider.storage(), &route.mls_id())
        .map_err(|_| GroupError::Mls)?
        .ok_or(GroupError::MissingGroup)
}

pub(super) fn group_members(
    group: &MlsGroup,
    project: ProjectId,
) -> Result<BTreeSet<ProjectPublicKey>, GroupError> {
    group
        .members()
        .map(|reader| {
            let public_key: [u8; 32] = reader
                .signature_key
                .try_into()
                .map_err(|_| GroupError::UnverifiedMember)?;
            if reader.credential.serialized_content() != public_key {
                return Err(GroupError::UnverifiedMember);
            }
            Ok(ProjectPublicKey::from_stored_bytes(project, public_key))
        })
        .collect()
}

pub(super) fn require_owner(
    db: &Connection,
    group: GroupRef,
    key: &[u8],
) -> Result<(), GroupError> {
    if group_owner(db, group)?.as_bytes() != key {
        return Err(GroupError::WrongOwner);
    }
    Ok(())
}

pub(super) fn group_owner(
    db: &Connection,
    group: GroupRef,
) -> Result<ProjectPublicKey, GroupError> {
    let owner: Option<[u8; 32]> = db
        .query_row(
            "SELECT owner FROM reader_group WHERE id=?1",
            [group.id],
            |row| row.get(0),
        )
        .optional()?;
    owner
        .map(|key| ProjectPublicKey::from_stored_bytes(group.project, key))
        .ok_or(GroupError::WrongOwner)
}
