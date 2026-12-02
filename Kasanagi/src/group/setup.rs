// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use openmls::prelude::{
    MlsGroup, MlsGroupCreateConfig, MlsGroupJoinConfig, MlsMessageBodyIn, OpenMlsRand,
    PURE_CIPHERTEXT_WIRE_FORMAT_POLICY, StagedWelcome,
};
use openmls_traits::OpenMlsProvider;
use rusqlite::{Connection, OptionalExtension, params};

use crate::identity::ProjectPublicKey;
use crate::project_store::{PageRef, ProjectStore, StoreError};

use super::storage::{group_owner, require_owner};
use super::{
    DeviceSigner, GROUP_BYTES, GroupError, GroupOwner, GroupRef, PRIVATE_MESSAGE_PADDING,
    check_reader, cipher_suite, credential, decode, matches_leaf, open_provider, save_provider,
};

impl ProjectStore {
    pub fn prepared_group_for_page(&self, page: PageRef) -> Result<Option<GroupRef>, GroupError> {
        if self.is_cache_only() {
            return Err(StoreError::AuthorityRequired.into());
        }
        self.check_setup_page(Some(page))?;
        let db = self.cache_connection()?;
        if !has_preparation_table(db)? {
            return Ok(None);
        }
        let id: Option<[u8; GROUP_BYTES]> = db
            .query_row(
                "SELECT group_id FROM group_preparation WHERE page_id=?1",
                [page.page_id().0.to_be_bytes()],
                |row| row.get(0),
            )
            .optional()?;
        Ok(id.map(|id| GroupRef {
            project: self.project(),
            id,
        }))
    }

    pub fn owns_reader_group(&self, route: GroupRef) -> Result<bool, GroupError> {
        self.check_group_project(route)?;
        Ok(group_owner(self.cache_connection()?, route)? == self.device())
    }

    fn check_setup_page(&self, page: Option<PageRef>) -> Result<(), GroupError> {
        if let Some(page) = page {
            self.page_readers(page)?;
        }
        Ok(())
    }

    pub fn create_reader_group(&mut self) -> Result<GroupOwner, GroupError> {
        self.create_reader_group_inner(None)
    }

    pub fn create_page_reader_group(&mut self, page: PageRef) -> Result<GroupOwner, GroupError> {
        self.create_reader_group_inner(Some(page))
    }

    fn create_reader_group_inner(
        &mut self,
        page: Option<PageRef>,
    ) -> Result<GroupOwner, GroupError> {
        self.check_local_group_member()?;
        self.check_setup_page(page)?;
        let project = self.project();
        let (tx, _, device) = self.capability_transaction()?;
        let provider = open_provider(&tx)?;
        let route = GroupRef {
            project,
            id: provider
                .rand()
                .random_array()
                .map_err(|_| GroupError::Mls)?,
        };
        let group = MlsGroup::new_with_group_id(
            &provider,
            &DeviceSigner(device),
            &MlsGroupCreateConfig::builder()
                .ciphersuite(cipher_suite()?)
                .padding_size(PRIVATE_MESSAGE_PADDING)
                .wire_format_policy(PURE_CIPHERTEXT_WIRE_FORMAT_POLICY)
                .use_ratchet_tree_extension(true)
                .build(),
            route.mls_id(),
            credential(device.public_key()),
        )
        .map_err(|_| GroupError::Mls)?;
        tx.execute(
            "INSERT INTO reader_group VALUES (?1, ?2)",
            params![route.id, device.public_key().as_bytes()],
        )?;
        remember_preparation(&tx, page, route)?;
        save_provider(&tx, &provider)?;
        tx.commit()?;
        Ok(GroupOwner {
            group: route,
            epoch: group.epoch().as_u64(),
        })
    }

    pub fn accept_reader_welcome(
        &mut self,
        owner: ProjectPublicKey,
        inbound: &[u8],
    ) -> Result<GroupRef, GroupError> {
        self.accept_reader_welcome_inner(owner, inbound, None)
    }

    pub fn accept_reader_welcome_for_page(
        &mut self,
        page: PageRef,
        owner: ProjectPublicKey,
        inbound: &[u8],
    ) -> Result<GroupRef, GroupError> {
        self.accept_reader_welcome_inner(owner, inbound, Some(page))
    }

    fn accept_reader_welcome_inner(
        &mut self,
        owner: ProjectPublicKey,
        inbound: &[u8],
        page: Option<PageRef>,
    ) -> Result<GroupRef, GroupError> {
        self.check_local_group_member()?;
        self.check_setup_page(page)?;
        if !self.authority().is_verified_member(owner) {
            return Err(GroupError::UnverifiedMember);
        }
        if owner == self.device() {
            return Err(GroupError::WrongOwner);
        }
        let project = self.project();
        let MlsMessageBodyIn::Welcome(welcome) = decode(inbound)?.extract() else {
            return Err(GroupError::InvalidWire);
        };
        let (tx, _, device) = self.capability_transaction()?;
        let provider = open_provider(&tx)?;
        let config = MlsGroupJoinConfig::builder()
            .padding_size(PRIVATE_MESSAGE_PADDING)
            .wire_format_policy(PURE_CIPHERTEXT_WIRE_FORMAT_POLICY)
            .build();
        let staged = StagedWelcome::build_from_welcome(&provider, &config, welcome)
            .map_err(|_| GroupError::InvalidWire)?
            .replace_old_group()
            .build()
            .map_err(|_| GroupError::InvalidWire)?;
        if !matches_leaf(
            staged
                .welcome_sender()
                .map_err(|_| GroupError::InvalidWire)?,
            owner,
        ) || !staged
            .own_leaf_node()
            .is_some_and(|leaf| matches_leaf(leaf, device.public_key()))
        {
            return Err(GroupError::WrongOwner);
        }
        let context = staged.group_context();
        let id = context
            .group_id()
            .as_slice()
            .try_into()
            .map_err(|_| GroupError::InvalidWire)?;
        let route = GroupRef { id, project };
        let previous =
            MlsGroup::load(provider.storage(), &route.mls_id()).map_err(|_| GroupError::Mls)?;
        if let Some(mut previous) = previous {
            require_owner(&tx, route, owner.as_bytes())?;
            if previous.is_active() {
                check_reader(&previous, device)?;
            }
            if context.epoch() <= previous.epoch() {
                return Err(GroupError::InvalidWire);
            }
            previous
                .delete(provider.storage())
                .map_err(|_| GroupError::Mls)?;
        } else {
            tx.execute(
                "INSERT INTO reader_group VALUES (?1, ?2)",
                params![id, owner.as_bytes()],
            )?;
        }
        staged.into_group(&provider).map_err(|_| GroupError::Mls)?;
        remember_preparation(&tx, page, route)?;
        save_provider(&tx, &provider)?;
        tx.commit()?;
        Ok(route)
    }
}

pub(super) fn has_preparation_table(db: &Connection) -> Result<bool, GroupError> {
    Ok(db.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type='table' AND name='group_preparation')",
        [],
        |row| row.get(0),
    )?)
}

fn remember_preparation(
    db: &Connection,
    page: Option<PageRef>,
    route: GroupRef,
) -> Result<(), GroupError> {
    if let Some(page) = page {
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS group_preparation(
                page_id BLOB PRIMARY KEY, group_id BLOB NOT NULL);",
        )?;
        db.execute(
            "INSERT INTO group_preparation VALUES (?1, ?2)
             ON CONFLICT(page_id) DO UPDATE SET group_id=excluded.group_id",
            params![page.page_id().0.to_be_bytes(), route.id],
        )?;
    }
    Ok(())
}
