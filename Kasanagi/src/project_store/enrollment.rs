// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use aws_lc_rs::rand;
use rusqlite::{OptionalExtension, params};
use secrecy::SecretString;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use zeroize::Zeroizing;

use super::{ProjectStore, StoreError, database};
use crate::identity::{IdentityError, ProjectDeviceKey, ProjectId, ProjectPublicKey};
use crate::publication::{PublicationAuthority, PublicationTime};

const CARD_LIMIT: usize = 8192;
const OFFER_KIND: &[u8] = b"offer\0";
const REQUEST_KIND: &[u8] = b"request\0";
const ADMISSION_KIND: &[u8] = b"admission\0";

mod roster;
pub(super) use roster::install_roster_authority;
pub use roster::{PendingRoster, RosterError, RosterReview};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Signed<T> {
    body: T,
    signature: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Offer {
    project: [u8; 32],
    inviter: [u8; 32],
    nonce: [u8; 16],
    expires_at: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    offer: Signed<Offer>,
    candidate: [u8; 32],
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Admission {
    request: [u8; 32],
    policy_checkpoint: u64,
    accepted_at: u64,
}

pub struct PendingEnrollment {
    seed: Option<Zeroizing<[u8; 32]>>,
    project: ProjectId,
    inviter: ProjectPublicKey,
    candidate: ProjectPublicKey,
    request: [u8; 32],
    expires_at: PublicationTime,
    card: String,
}

impl PendingEnrollment {
    pub fn prepare(
        offer_card: &str,
        expected_inviter_fingerprint: &str,
        now: PublicationTime,
    ) -> Result<Self, StoreError> {
        let offer: Signed<Offer> = parse(offer_card)?;
        let project = ProjectId::from_stored_bytes(offer.body.project);
        let inviter = ProjectPublicKey::from_stored_bytes(project, offer.body.inviter);
        check_fingerprint(inviter, expected_inviter_fingerprint)?;
        verify(inviter, OFFER_KIND, &offer)?;
        let expires_at = PublicationTime(offer.body.expires_at);
        check_live(expires_at, now)?;

        let mut seed = Zeroizing::new([0_u8; 32]);
        rand::fill(seed.as_mut()).map_err(|_| IdentityError::DeviceKeyGeneration)?;
        let device = ProjectDeviceKey::from_stored_seed(project, &seed)?;
        let candidate = device.public_key();
        let request = sign(
            &device,
            REQUEST_KIND,
            Request {
                offer,
                candidate: *candidate.as_bytes(),
            },
        )?;
        Ok(Self {
            seed: Some(seed),
            project,
            inviter,
            candidate,
            request: digest(&request)?,
            expires_at,
            card: encode(&request)?,
        })
    }

    #[must_use]
    pub fn request_card(&self) -> &str {
        &self.card
    }

    #[must_use]
    pub fn fingerprint(&self) -> String {
        self.candidate.fingerprint()
    }

    pub fn complete(
        &mut self,
        path: &Path,
        passphrase: &SecretString,
        admission_card: &str,
        now: PublicationTime,
    ) -> Result<ProjectStore, StoreError> {
        check_live(self.expires_at, now)?;
        let admission: Signed<Admission> = parse(admission_card)?;
        verify(self.inviter, ADMISSION_KIND, &admission)?;
        if admission.body.request != self.request || admission.body.accepted_at > now.0 {
            return Err(StoreError::InvalidEnrollment);
        }
        let mut authority = PublicationAuthority::create_for_project(self.project);
        authority.register_verified_member(self.inviter)?;
        authority.register_verified_member(self.candidate)?;
        authority.adopt_initial_checkpoint(admission.body.policy_checkpoint);
        let seed = self.seed.as_ref().ok_or(StoreError::InvalidEnrollment)?;
        database::create(
            path,
            passphrase,
            authority,
            database::LocalIdentity::Member {
                seed,
                inviter: self.inviter,
                generation: admission.body.policy_checkpoint,
            },
        )?;
        self.seed = None;
        ProjectStore::open_newly_installed(path, passphrase, self.project)
    }
}

impl ProjectStore {
    pub fn issue_invitation(
        &mut self,
        now: PublicationTime,
        expires_at: PublicationTime,
    ) -> Result<String, StoreError> {
        self.check_maintainer()?;
        check_live(expires_at, now)?;
        let nonce = database::random_id()?.to_be_bytes();
        let offer = sign(
            &self.device,
            OFFER_KIND,
            Offer {
                project: *self.project().as_bytes(),
                inviter: *self.device().as_bytes(),
                nonce,
                expires_at: expires_at.0,
            },
        )?;
        let card = encode(&offer)?;
        let db = self.transaction()?;
        db.execute(
            "INSERT INTO invitations (nonce, offer_hash) VALUES (?1, ?2)",
            params![nonce, digest(&offer)?],
        )?;
        db.commit()?;
        Ok(card)
    }

    pub fn accept_enrollment(
        &mut self,
        request_card: &str,
        expected_candidate_fingerprint: &str,
        now: PublicationTime,
    ) -> Result<String, StoreError> {
        self.check_maintainer()?;
        let request: Signed<Request> = parse(request_card)?;
        let offer = &request.body.offer;
        let project = ProjectId::from_stored_bytes(offer.body.project);
        self.check_project(project)?;
        if self.device().as_bytes() != &offer.body.inviter {
            return Err(StoreError::InvalidEnrollment);
        }
        check_live(PublicationTime(offer.body.expires_at), now)?;
        verify(self.device(), OFFER_KIND, offer)?;
        let candidate = ProjectPublicKey::from_stored_bytes(project, request.body.candidate);
        if candidate == self.device() {
            return Err(StoreError::InvalidEnrollment);
        }
        check_fingerprint(candidate, expected_candidate_fingerprint)?;
        verify(candidate, REQUEST_KIND, &request)?;

        let offer_hash = digest(offer)?;
        let request_hash = digest(&request)?;
        self.change(|db, authority, device| {
            let previous = db
                .query_row(
                    "SELECT offer_hash, request_hash, admission FROM invitations WHERE nonce = ?1",
                    [offer.body.nonce],
                    |row| {
                        Ok((
                            database::fixed::<32>(row, 0)?,
                            row.get::<_, Option<Vec<u8>>>(1)?,
                            row.get::<_, Option<String>>(2)?,
                        ))
                    },
                )
                .optional()?
                .ok_or(StoreError::InvalidEnrollment)?;
            if previous.0 != offer_hash {
                return Err(StoreError::InvalidEnrollment);
            }
            if let Some(hash) = previous.1 {
                if hash.as_slice() != request_hash {
                    return Err(StoreError::InvitationUsed);
                }
                if !authority.is_verified_member(candidate) {
                    return Err(StoreError::InvalidEnrollment);
                }
                return previous.2.ok_or(StoreError::Storage);
            }
            authority.register_verified_member(candidate)?;
            let admission = sign(
                device,
                ADMISSION_KIND,
                Admission {
                    request: request_hash,
                    policy_checkpoint: authority.policy_checkpoint(),
                    accepted_at: now.0,
                },
            )?;
            let card = encode(&admission)?;
            if db.execute(
                "UPDATE invitations SET request_hash = ?1, admission = ?2
                 WHERE nonce = ?3 AND request_hash IS NULL",
                params![request_hash, &card, offer.body.nonce],
            )? != 1
            {
                return Err(StoreError::InvitationUsed);
            }
            Ok(card)
        })
    }
}

fn check_live(expires_at: PublicationTime, now: PublicationTime) -> Result<(), StoreError> {
    if now >= expires_at {
        return Err(StoreError::InvitationExpired);
    }
    Ok(())
}

fn check_fingerprint(key: ProjectPublicKey, expected: &str) -> Result<(), StoreError> {
    if key.fingerprint() != expected.trim() {
        return Err(StoreError::InvalidEnrollment);
    }
    Ok(())
}

fn sign<T: Serialize>(
    device: &ProjectDeviceKey,
    kind: &[u8],
    body: T,
) -> Result<Signed<T>, StoreError> {
    let signature = device.sign_enrollment(&framed(kind, &body)?)?;
    Ok(Signed { body, signature })
}

fn verify<T: Serialize>(
    signer: ProjectPublicKey,
    kind: &[u8],
    card: &Signed<T>,
) -> Result<(), StoreError> {
    if !signer.verify_enrollment(&framed(kind, &card.body)?, &card.signature) {
        return Err(StoreError::InvalidEnrollment);
    }
    Ok(())
}

fn framed(kind: &[u8], body: &impl Serialize) -> Result<Vec<u8>, StoreError> {
    let body = encode(body)?;
    Ok([kind, body.as_bytes()].concat())
}

fn digest(card: &impl Serialize) -> Result<[u8; 32], StoreError> {
    let serialized = encode(card)?;
    Ok(*blake3::hash(serialized.as_bytes()).as_bytes())
}

fn encode(card: &impl Serialize) -> Result<String, StoreError> {
    serde_json::to_string(card).map_err(|_| StoreError::Storage)
}

fn parse<T: DeserializeOwned>(card: &str) -> Result<Signed<T>, StoreError> {
    if card.len() > CARD_LIMIT {
        return Err(StoreError::InvalidEnrollment);
    }
    serde_json::from_str(card).map_err(|_| StoreError::InvalidEnrollment)
}
