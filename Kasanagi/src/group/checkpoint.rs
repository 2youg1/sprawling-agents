// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};
use openmls::prelude::MlsGroup;

use crate::identity::{ProjectDeviceKey, ProjectPublicKey};
use crate::project_store::ProjectStore;
use crate::publication::PublicationTime;

use super::exchange::PendingCheckpoint;
use super::storage::{GroupState, group_owner, open_provider};
use super::{GroupError, GroupOwner, GroupRef, check_reader, load_group, require_owner};

const CHECKPOINT_DOMAIN: &[u8] = b"kasanagi:current-group:v1\0";

#[derive(Clone, Copy)]
pub(super) struct CheckpointChallenge {
    pub(super) group: GroupRef,
    pub(super) requester: ProjectPublicKey,
    pub(super) nonce: [u8; 32],
}

#[derive(Clone)]
pub(super) struct CheckpointProof {
    pub(super) epoch: u64,
    pub(super) authenticator: [u8; 32],
    pub(super) signature: Vec<u8>,
}

pub struct GroupFreshness {
    pub(super) witness: ProjectPublicKey,
    exchange: Option<Box<(PendingCheckpoint, CheckpointProof)>>,
    clock: fn() -> PublicationTime,
}

impl GroupFreshness {
    #[cfg(test)]
    pub(super) fn missing(witness: ProjectPublicKey) -> Self {
        Self {
            witness,
            exchange: None,
            clock: || PublicationTime(0),
        }
    }

    pub(super) fn exchanged(
        pending: PendingCheckpoint,
        proof: CheckpointProof,
        clock: fn() -> PublicationTime,
    ) -> Self {
        Self {
            witness: pending.witness,
            exchange: Some(Box::new((pending, proof))),
            clock,
        }
    }

    pub(super) fn spend(&mut self) {
        self.exchange = None;
    }
}

impl ProjectStore {
    pub(super) fn check_local_group_member(&self) -> Result<(), GroupError> {
        if !self.authority().is_verified_member(self.device()) {
            return Err(GroupError::UnverifiedMember);
        }
        Ok(())
    }

    pub fn resume_group_owner(
        &mut self,
        route: GroupRef,
        freshness: &mut GroupFreshness,
    ) -> Result<GroupOwner, GroupError> {
        self.check_group_project(route)?;
        self.check_local_group_member()?;
        let (tx, authority, device) = self.capability_transaction()?;
        if !authority.is_verified_member(freshness.witness) {
            return Err(GroupError::StaleCheckpoint);
        }
        let provider = open_provider(&tx)?;
        let group = load_group(&provider, route)?;
        require_owner(&tx, route, device.public_key().as_bytes())?;
        require_current(
            GroupState {
                route,
                group: &group,
            },
            device,
            freshness,
        )?;
        let epoch = group.epoch().as_u64();
        tx.commit()?;
        Ok(GroupOwner {
            group: route,
            epoch,
        })
    }

    pub(super) fn attest_current_group(
        &mut self,
        challenge: CheckpointChallenge,
    ) -> Result<CheckpointProof, GroupError> {
        self.check_group_project(challenge.group)?;
        self.check_local_group_member()?;
        if !self.authority().is_verified_member(challenge.requester) {
            return Err(GroupError::UnverifiedMember);
        }
        let (tx, _, witness) = self.capability_transaction()?;
        let provider = open_provider(&tx)?;
        let group = load_group(&provider, challenge.group)?;
        check_reader(&group, witness)?;
        if challenge.requester == witness.public_key()
            || !is_group_member(&group, challenge.requester)
        {
            return Err(GroupError::NotReader);
        }
        if !eligible_witness(
            group_owner(&tx, challenge.group)?,
            challenge.requester,
            witness.public_key(),
        ) {
            return Err(GroupError::StaleCheckpoint);
        }
        let epoch = group.epoch().as_u64();
        let authenticator = checkpoint_authenticator(&group);
        let signature = witness
            .sign_mls(&checkpoint_payload(challenge, epoch, &authenticator))
            .map_err(|_| GroupError::Mls)?;
        tx.commit()?;
        Ok(CheckpointProof {
            epoch,
            authenticator,
            signature,
        })
    }
}

pub(super) fn require_current(
    state: GroupState<'_>,
    device: &ProjectDeviceKey,
    freshness: &mut GroupFreshness,
) -> Result<(), GroupError> {
    let outcome = check_current(state, device, freshness);
    freshness.spend();
    outcome
}

pub(super) fn check_current(
    state: GroupState<'_>,
    device: &ProjectDeviceKey,
    freshness: &GroupFreshness,
) -> Result<(), GroupError> {
    let GroupState { route, group } = state;
    check_reader(group, device)?;
    let requester = device.public_key();
    if freshness.witness == requester
        || freshness.witness.project() != route.project
        || !is_group_member(group, freshness.witness)
    {
        return Err(GroupError::StaleCheckpoint);
    }
    let (pending, response) = freshness
        .exchange
        .as_deref()
        .ok_or(GroupError::StaleCheckpoint)?;
    let challenge = pending.challenge;
    if !pending.is_current((freshness.clock)())
        || challenge.group != route
        || challenge.requester != requester
        || !eligible_witness(pending.owner, requester, freshness.witness)
    {
        return Err(GroupError::StaleCheckpoint);
    }
    let verifying_key = UnparsedPublicKey::new(&ED25519, freshness.witness.as_bytes());
    if response.epoch != group.epoch().as_u64()
        || response.authenticator != checkpoint_authenticator(group)
        || verifying_key
            .verify(
                &checkpoint_payload(challenge, response.epoch, &response.authenticator),
                &response.signature,
            )
            .is_err()
    {
        return Err(GroupError::StaleCheckpoint);
    }
    Ok(())
}

pub(super) fn eligible_witness(
    owner: ProjectPublicKey,
    requester: ProjectPublicKey,
    witness: ProjectPublicKey,
) -> bool {
    requester != witness && (requester == owner || witness == owner)
}

fn is_group_member(group: &MlsGroup, key: ProjectPublicKey) -> bool {
    group.members().any(|member| {
        member.signature_key == key.as_bytes()
            && member.credential.serialized_content() == key.as_bytes()
    })
}

fn checkpoint_authenticator(group: &MlsGroup) -> [u8; 32] {
    blake3::derive_key(
        "Kasanagi current MLS authenticator v1",
        group.epoch_authenticator().as_slice(),
    )
}

fn checkpoint_payload(
    challenge: CheckpointChallenge,
    epoch: u64,
    authenticator: &[u8; 32],
) -> Vec<u8> {
    [
        CHECKPOINT_DOMAIN,
        challenge.group.project.as_bytes(),
        &challenge.group.id,
        challenge.requester.as_bytes(),
        &challenge.nonce,
        &epoch.to_be_bytes(),
        authenticator,
    ]
    .concat()
}
