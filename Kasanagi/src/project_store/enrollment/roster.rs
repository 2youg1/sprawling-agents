// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;

use aws_lc_rs::rand;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use thiserror::Error;

use super::{
    ProjectPublicKey, ProjectStore, PublicationTime, Signed, StoreError, digest, encode, sign,
    verify,
};

#[cfg(test)]
mod tests;

const ROSTER_LIMIT: usize = 64 * 1024;
const MAX_MEMBERS: usize = 128;
const ROSTER_LIFETIME: u64 = 180;
const QUERY: &[u8] = b"membership-roster-request-v1\0";
const RESPONSE: &[u8] = b"membership-roster-response-v1\0";

#[derive(Debug, Error)]
pub enum RosterError {
    #[error("This Project has no verified inviting maintainer for the roster exchange.")]
    OwnerUnavailable,
    #[error("The roster card does not match this verified Project and request.")]
    InvalidCard,
    #[error("The roster request expired or was already used. Prepare a new request.")]
    Expired,
    #[error("The roster is older than the last reviewed membership or conflicts with it.")]
    Stale,
    #[error("The roster has too many members for one card.")]
    TooLarge,
    #[error(transparent)]
    Store(#[from] StoreError),
}

pub struct PendingRoster {
    owner: ProjectPublicKey,
    request: RosterRequest,
    session: [u8; 32],
    used: bool,
}

pub struct RosterReview {
    owner: ProjectPublicKey,
    members: BTreeSet<ProjectPublicKey>,
    generation: u64,
    digest: [u8; 32],
    request: RosterRequest,
    session: [u8; 32],
}

impl RosterReview {
    #[must_use]
    pub fn members(&self) -> &BTreeSet<ProjectPublicKey> {
        &self.members
    }

    #[must_use]
    pub fn owner(&self) -> ProjectPublicKey {
        self.owner
    }
}

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct RosterRequest {
    project: [u8; 32],
    owner: [u8; 32],
    recipient: [u8; 32],
    nonce: [u8; 32],
    issued: u64,
    expires: u64,
}

impl RosterRequest {
    fn verify_time(&self, now: PublicationTime) -> Result<(), RosterError> {
        if now.0 < self.issued
            || now.0 >= self.expires
            || self.issued.checked_add(ROSTER_LIFETIME) != Some(self.expires)
        {
            return Err(RosterError::Expired);
        }
        Ok(())
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct RosterAnswer {
    request: RosterRequest,
    generation: u64,
    members: BTreeSet<[u8; 32]>,
}

impl PendingRoster {
    pub fn review(
        &mut self,
        card: &str,
        now: PublicationTime,
    ) -> Result<RosterReview, RosterError> {
        self.request.verify_time(now)?;
        if self.used {
            return Err(RosterError::Expired);
        }
        let answer: Signed<RosterAnswer> = parse_card(card)?;
        if answer.body.request != self.request
            || answer.body.members.len() > MAX_MEMBERS
            || !answer.body.members.contains(self.owner.as_bytes())
            || !answer.body.members.contains(&self.request.recipient)
        {
            return Err(RosterError::InvalidCard);
        }
        verify(self.owner, RESPONSE, &answer).map_err(|_| RosterError::InvalidCard)?;
        let digest = digest(&answer.body.members)?;
        let members = answer
            .body
            .members
            .into_iter()
            .map(|key| ProjectPublicKey::from_stored_bytes(self.owner.project(), key))
            .collect();
        self.used = true;
        Ok(RosterReview {
            owner: self.owner,
            members,
            generation: answer.body.generation,
            digest,
            request: self.request.clone(),
            session: self.session,
        })
    }
}

impl ProjectStore {
    pub fn prepare_membership_roster(
        &self,
        now: PublicationTime,
    ) -> Result<(PendingRoster, String), RosterError> {
        self.require_current_authority()?;
        self.check_local_member()?;
        let owner = RosterAuthority::load(self)?.owner;
        let requester = self.device();
        let mut nonce = [0; 32];
        rand::fill(&mut nonce).map_err(|_| StoreError::Storage)?;
        let request = RosterRequest {
            project: *self.project().as_bytes(),
            owner: *owner.as_bytes(),
            recipient: *requester.as_bytes(),
            nonce,
            issued: now.0,
            expires: now
                .0
                .checked_add(ROSTER_LIFETIME)
                .ok_or(RosterError::Expired)?,
        };
        let card = encode(&sign(&self.device, QUERY, request.clone())?)?;
        let pending = PendingRoster {
            owner,
            request,
            session: self.capability_instance(),
            used: false,
        };
        Ok((pending, card))
    }

    pub fn answer_membership_roster(
        &mut self,
        card: &str,
        now: PublicationTime,
    ) -> Result<String, RosterError> {
        self.check_maintainer()?;
        let request: Signed<RosterRequest> = parse_card(card)?;
        request.body.verify_time(now)?;
        let project = self.project();
        let owner = self.device();
        let recipient = ProjectPublicKey::from_stored_bytes(project, request.body.recipient);
        if request.body.project != *project.as_bytes()
            || request.body.owner != *owner.as_bytes()
            || recipient == owner
            || !self.authority().is_verified_member(recipient)
        {
            return Err(RosterError::InvalidCard);
        }
        verify(recipient, QUERY, &request).map_err(|_| RosterError::InvalidCard)?;
        let (tx, authority, device) = self.capability_transaction()?;
        if authority.verified_members().len() > MAX_MEMBERS {
            return Err(RosterError::TooLarge);
        }
        let body = RosterAnswer {
            request: request.body,
            generation: authority.policy_checkpoint(),
            members: authority
                .verified_members()
                .iter()
                .map(|key| *key.as_bytes())
                .collect(),
        };
        let response = encode(&sign(device, RESPONSE, body)?)?;
        tx.commit()?;
        Ok(response)
    }

    pub fn apply_membership_roster(
        &mut self,
        review: RosterReview,
        now: PublicationTime,
    ) -> Result<(), RosterError> {
        self.require_current_authority()?;
        self.check_local_member()?;
        review.request.verify_time(now)?;
        let current = RosterAuthority::load(self)?;
        if current.owner != review.owner
            || self.capability_instance() != review.session
            || review.request.recipient != *self.device().as_bytes()
        {
            return Err(RosterError::InvalidCard);
        }
        if review.generation < current.generation {
            return Err(RosterError::Stale);
        }
        if review.generation == current.generation
            && let Some(seen) = current.digest
        {
            return if seen == review.digest {
                Ok(())
            } else {
                Err(RosterError::Stale)
            };
        }
        self.change(|db, authority, _| {
            let removed: Vec<_> = authority
                .verified_members()
                .difference(&review.members)
                .copied()
                .collect();
            for member in removed {
                authority.remove_member(member)?;
            }
            for member in review.members {
                authority.register_verified_member(member)?;
            }
            db.execute(
                "UPDATE roster_authority SET generation=?1, digest=?2 WHERE singleton=1",
                params![review.generation.to_be_bytes(), review.digest],
            )?;
            Ok(())
        })?;
        Ok(())
    }
}

struct RosterAuthority {
    owner: ProjectPublicKey,
    generation: u64,
    digest: Option<[u8; 32]>,
}

impl RosterAuthority {
    fn load(store: &ProjectStore) -> Result<Self, RosterError> {
        let conn = store.cache_connection()?;
        let present: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='roster_authority')",
            [], |row| row.get(0),
        ).map_err(StoreError::from)?;
        if !present {
            return Err(RosterError::OwnerUnavailable);
        }
        conn.query_row(
            "SELECT owner,generation,digest FROM roster_authority WHERE singleton=1",
            [],
            |row| {
                Ok(Self {
                    owner: ProjectPublicKey::from_stored_bytes(store.project(), row.get(0)?),
                    generation: u64::from_be_bytes(row.get(1)?),
                    digest: row.get(2)?,
                })
            },
        )
        .optional()
        .map_err(StoreError::from)?
        .ok_or(RosterError::OwnerUnavailable)
    }
}

pub(in crate::project_store) fn install_roster_authority(
    db: &Connection,
    owner: ProjectPublicKey,
    generation: u64,
) -> Result<(), StoreError> {
    db.execute_batch("CREATE TABLE roster_authority (
        singleton INTEGER PRIMARY KEY CHECK(singleton=1), owner BLOB NOT NULL CHECK(length(owner)=32),
        generation BLOB NOT NULL CHECK(length(generation)=8), digest BLOB CHECK(length(digest)=32)
    ) STRICT;")?;
    db.execute(
        "INSERT INTO roster_authority VALUES (1,?1,?2,NULL)",
        params![owner.as_bytes(), generation.to_be_bytes()],
    )?;
    Ok(())
}

fn parse_card<T: DeserializeOwned>(card: &str) -> Result<Signed<T>, RosterError> {
    if card.len() > ROSTER_LIMIT {
        return Err(RosterError::TooLarge);
    }
    serde_json::from_str(card).map_err(|_| RosterError::InvalidCard)
}
