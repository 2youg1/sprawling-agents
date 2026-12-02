// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use openmls_traits::{OpenMlsProvider, random::OpenMlsRand};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::identity::{ProjectId, ProjectPublicKey};
use crate::project_store::{PageRef, ProjectStore};
use crate::publication::PublicationTime;

use super::storage::{group_members, open_provider};
use super::{
    CheckpointChallenge, CheckpointProof, GROUP_BYTES, GroupError, GroupFreshness, GroupRef,
    MAX_WIRE_BYTES, check_reader, check_wire_size, load_group,
};

const CARD_VERSION: u8 = 1;
const MAX_CARD_BYTES: usize = 4 * MAX_WIRE_BYTES + 256;
const MAX_CHECKPOINT_CARD_BYTES: usize = 1024;
const CHECKPOINT_LIFETIME_SECONDS: u64 = 180;
const ROUTE_PREFIX: &str = "kasanagi-group-1:";

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupCardKind {
    KeyPackage,
    Welcome,
    Commit,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GroupCard {
    version: u8,
    kind: GroupCardKind,
    bytes: Vec<u8>,
}

impl GroupCard {
    pub fn key_package(bytes: &[u8]) -> Result<String, GroupError> {
        Self::encode(GroupCardKind::KeyPackage, bytes)
    }

    pub fn welcome(bytes: &[u8]) -> Result<String, GroupError> {
        Self::encode(GroupCardKind::Welcome, bytes)
    }

    pub fn commit(bytes: &[u8]) -> Result<String, GroupError> {
        Self::encode(GroupCardKind::Commit, bytes)
    }

    fn encode(kind: GroupCardKind, bytes: &[u8]) -> Result<String, GroupError> {
        check_wire_size(bytes)?;
        serialize(&Self {
            version: CARD_VERSION,
            kind,
            bytes: bytes.to_vec(),
        })
    }

    pub fn parse(card: &str) -> Result<Self, GroupError> {
        let card: Self = parse(card, MAX_CARD_BYTES)?;
        if card.version != CARD_VERSION {
            return Err(GroupError::InvalidWire);
        }
        check_wire_size(&card.bytes)?;
        Ok(card)
    }

    pub fn kind(&self) -> GroupCardKind {
        self.kind
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl GroupRef {
    pub fn card(self) -> String {
        self.id.iter().map(|byte| format!("{byte:02x}")).fold(
            ROUTE_PREFIX.to_owned(),
            |mut text, pair| {
                text.push_str(&pair);
                text
            },
        )
    }

    pub fn from_card(project: ProjectId, card: &str) -> Result<Self, GroupError> {
        let hex = card
            .strip_prefix(ROUTE_PREFIX)
            .ok_or(GroupError::InvalidWire)?;
        if hex.len() != GROUP_BYTES * 2 {
            return Err(GroupError::InvalidWire);
        }
        let (pairs, _) = hex.as_bytes().as_chunks::<2>();
        let id = pairs
            .iter()
            .map(|pair| {
                let pair = std::str::from_utf8(pair).map_err(|_| GroupError::InvalidWire)?;
                u8::from_str_radix(pair, 16).map_err(|_| GroupError::InvalidWire)
            })
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .map_err(|_| GroupError::InvalidWire)?;
        Ok(Self { project, id })
    }
}

pub struct PendingCheckpoint {
    pub(super) witness: ProjectPublicKey,
    pub(super) owner: ProjectPublicKey,
    pub(super) challenge: CheckpointChallenge,
    issued: PublicationTime,
    deadline: PublicationTime,
}

impl PendingCheckpoint {
    pub fn complete(
        self,
        response: &str,
        clock: fn() -> PublicationTime,
    ) -> Result<GroupFreshness, GroupError> {
        let response: ProofCard = parse(response, MAX_CHECKPOINT_CARD_BYTES)?;
        if response.version != CARD_VERSION
            || response.signature.len() != 64
            || !self.is_current(clock())
        {
            return Err(GroupError::StaleCheckpoint);
        }
        Ok(GroupFreshness::exchanged(
            self,
            CheckpointProof {
                epoch: response.epoch,
                authenticator: response.authenticator,
                signature: response.signature,
            },
            clock,
        ))
    }

    pub(super) fn is_current(&self, now: PublicationTime) -> bool {
        now >= self.issued && now <= self.deadline
    }
}

impl ProjectStore {
    pub fn attach_page_group(&mut self, page: PageRef, route: GroupRef) -> Result<(), GroupError> {
        self.check_group_project(route)?;
        if page != PageRef::from_ids(self.project(), page.page_id()) {
            return Err(GroupError::WrongProject);
        }
        let (tx, authority, device) = self.capability_transaction()?;
        let group = load_group(&open_provider(&tx)?, route)?;
        check_reader(&group, device)?;
        let readers = authority
            .page_readers(page.page_id())
            .map_err(|_| GroupError::Held)?;
        if *readers != group_members(&group, route.project)? {
            return Err(GroupError::Held);
        }
        tx.execute("INSERT INTO group_pages VALUES (?1, ?2) ON CONFLICT(page_id) DO UPDATE SET group_id=excluded.group_id",
            params![page.page_id().0.to_be_bytes(), route.id])?;
        if super::setup::has_preparation_table(&tx)? {
            tx.execute(
                "DELETE FROM group_preparation WHERE page_id=?1",
                [page.page_id().0.to_be_bytes()],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn group_for_page(&self, page: PageRef) -> Result<Option<GroupRef>, GroupError> {
        let project = self.project();
        if page != PageRef::from_ids(project, page.page_id()) {
            return Err(GroupError::WrongProject);
        }
        let id: Option<[u8; GROUP_BYTES]> = self
            .cache_connection()?
            .query_row(
                "SELECT group_id FROM group_pages WHERE page_id=?1",
                [page.page_id().0.to_be_bytes()],
                |row| row.get(0),
            )
            .optional()?;
        Ok(id.map(|id| GroupRef { project, id }))
    }

    pub fn prepare_checkpoint_exchange(
        &mut self,
        route: GroupRef,
        witness: ProjectPublicKey,
        now: PublicationTime,
    ) -> Result<(PendingCheckpoint, String), GroupError> {
        self.check_group_project(route)?;
        let (tx, authority, device) = self.capability_transaction()?;
        let provider = open_provider(&tx)?;
        let state = load_group(&provider, route)?;
        check_reader(&state, device)?;
        let requester = device.public_key();
        let owner = super::storage::group_owner(&tx, route)?;
        if !super::checkpoint::eligible_witness(owner, requester, witness)
            || !authority.is_verified_member(witness)
            || !group_members(&state, route.project)?.contains(&witness)
        {
            return Err(GroupError::StaleCheckpoint);
        }
        let challenge = CheckpointChallenge {
            group: route,
            requester,
            nonce: provider
                .rand()
                .random_array()
                .map_err(|_| GroupError::Mls)?,
        };
        let deadline = PublicationTime(
            now.0
                .checked_add(CHECKPOINT_LIFETIME_SECONDS)
                .ok_or(GroupError::StaleCheckpoint)?,
        );
        let card = serialize(&ChallengeCard {
            version: CARD_VERSION,
            project: *route.project.as_bytes(),
            group: route.id,
            requester: *requester.as_bytes(),
            nonce: challenge.nonce,
        })?;
        Ok((
            PendingCheckpoint {
                witness,
                owner,
                challenge,
                issued: now,
                deadline,
            },
            card,
        ))
    }

    pub fn answer_checkpoint_exchange(&mut self, card: &str) -> Result<String, GroupError> {
        let challenge: ChallengeCard = parse(card, MAX_CHECKPOINT_CARD_BYTES)?;
        let project = self.project();
        if challenge.version != CARD_VERSION || &challenge.project != project.as_bytes() {
            return Err(GroupError::WrongProject);
        }
        let proof = self.attest_current_group(CheckpointChallenge {
            group: GroupRef {
                project,
                id: challenge.group,
            },
            requester: ProjectPublicKey::from_stored_bytes(project, challenge.requester),
            nonce: challenge.nonce,
        })?;
        serialize(&ProofCard {
            version: CARD_VERSION,
            epoch: proof.epoch,
            authenticator: proof.authenticator,
            signature: proof.signature,
        })
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ChallengeCard {
    version: u8,
    project: [u8; 32],
    group: [u8; GROUP_BYTES],
    requester: [u8; 32],
    nonce: [u8; 32],
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ProofCard {
    version: u8,
    epoch: u64,
    authenticator: [u8; 32],
    signature: Vec<u8>,
}

fn parse<T: DeserializeOwned>(text: &str, maximum_bytes: usize) -> Result<T, GroupError> {
    if text.len() > maximum_bytes {
        return Err(GroupError::InvalidWire);
    }
    serde_json::from_str(text).map_err(|_| GroupError::InvalidWire)
}

fn serialize(value: &impl Serialize) -> Result<String, GroupError> {
    serde_json::to_string(value).map_err(|_| GroupError::InvalidWire)
}
