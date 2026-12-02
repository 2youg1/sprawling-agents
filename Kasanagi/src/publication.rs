// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::{BTreeMap, BTreeSet};

use thiserror::Error;

use crate::identity::{
    IdentityError, ProjectDeviceKey, ProjectId, ProjectPublicKey, PublishSignature,
};

mod durable;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct PageId(pub u128);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ParagraphId(pub u128);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PageVersion(u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParagraphVersion(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PolicyVersion(u64);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct RequestKey(pub u128);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct PublicationTime(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NoteAnchor {
    pub project: ProjectId,
    pub page: PageId,
    pub page_version: PageVersion,
    pub paragraph: ParagraphId,
    pub paragraph_version: ParagraphVersion,
}

#[derive(Clone, Copy)]
pub struct PublicationRequest<'body> {
    pub anchor: NoteAnchor,
    pub body: &'body str,
    pub key: RequestKey,
    pub expires_at: PublicationTime,
}

pub struct PublicationPreview<'body> {
    terms: IntentTerms,
    request: PublicationRequest<'body>,
}

impl<'body> PublicationPreview<'body> {
    pub fn request(&self) -> PublicationRequest<'body> {
        self.request
    }

    pub fn holder(&self) -> ProjectPublicKey {
        self.terms.holder
    }

    pub fn readers(&self) -> &BTreeSet<ProjectPublicKey> {
        &self.terms.destination.readers
    }

    pub fn policy_version(&self) -> PolicyVersion {
        self.terms.policy_version
    }
}

pub struct PublicationIntent {
    terms: IntentTerms,
    generation: IntentGeneration,
    signature: PublishSignature,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublicationReceipt {
    pub request: RequestKey,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublicationOutcome {
    Recorded(PublicationReceipt),
    Replayed(PublicationReceipt),
}

#[derive(Debug, Error, Eq, PartialEq)]
pub enum PublicationError {
    #[error("the device or anchor belongs to another Project")]
    WrongProject,
    #[error("the signed intent belongs to another device")]
    WrongHolder,
    #[error("the device is absent from the current verified membership")]
    UnverifiedMember,
    #[error("the device is outside the current page readers")]
    NotPageReader,
    #[error("the page or paragraph version is no longer current")]
    StaleAnchor,
    #[error("the Project policy version has changed")]
    StalePolicy,
    #[error("the page readers have changed")]
    AudienceChanged,
    #[error("the publication intent has expired")]
    Expired,
    #[error("the publication intent signature is invalid")]
    InvalidSignature,
    #[error("the submitted body differs from the reviewed body")]
    BodyChanged,
    #[error("this intent was replaced or cancelled before publication")]
    InactiveIntent,
    #[error("this request key already recorded a different publication")]
    RequestConflict,
    #[error("the Project policy version is exhausted")]
    PolicyVersionExhausted,
    #[error("the Project publication intent generations are exhausted")]
    IntentGenerationExhausted,
    #[error(transparent)]
    Identity(#[from] IdentityError),
}

#[derive(Eq, PartialEq)]
struct Destination {
    anchor: NoteAnchor,
    readers: BTreeSet<ProjectPublicKey>,
}

struct IntentTerms {
    holder: ProjectPublicKey,
    destination: Destination,
    policy_version: PolicyVersion,
    key: RequestKey,
    expires_at: PublicationTime,
    body_hash: blake3::Hash,
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct IntentGeneration(u64);

type PublicationKey = (ProjectPublicKey, RequestKey);

impl IntentTerms {
    fn key(&self) -> PublicationKey {
        (self.holder, self.key)
    }

    fn signed_bytes(&self, generation: IntentGeneration) -> Vec<u8> {
        let anchor = self.destination.anchor;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&anchor.page.0.to_be_bytes());
        bytes.extend_from_slice(&anchor.page_version.0.to_be_bytes());
        bytes.extend_from_slice(&anchor.paragraph.0.to_be_bytes());
        bytes.extend_from_slice(&anchor.paragraph_version.0.to_be_bytes());
        bytes.extend_from_slice(&self.policy_version.0.to_be_bytes());
        bytes.extend_from_slice(&self.key.0.to_be_bytes());
        bytes.extend_from_slice(&self.expires_at.0.to_be_bytes());
        bytes.extend_from_slice(&generation.0.to_be_bytes());
        bytes.extend_from_slice(self.holder.as_bytes());
        bytes.extend_from_slice(self.body_hash.as_bytes());
        for reader in &self.destination.readers {
            bytes.extend_from_slice(reader.as_bytes());
        }
        bytes
    }
}

struct PagePolicy {
    version: PageVersion,
    readers: BTreeSet<ProjectPublicKey>,
    paragraphs: BTreeMap<ParagraphId, ParagraphVersion>,
}

struct RecordedPublication {
    destination: Destination,
    body: Box<str>,
}

impl RecordedPublication {
    fn check_effect(&self, destination: &Destination, body: &str) -> Result<(), PublicationError> {
        if &self.destination != destination || self.body.as_ref() != body {
            return Err(PublicationError::RequestConflict);
        }
        Ok(())
    }
}

pub struct PublicationAuthority {
    project: ProjectId,
    version: PolicyVersion,
    members: BTreeSet<ProjectPublicKey>,
    pages: BTreeMap<PageId, PagePolicy>,
    recorded: BTreeMap<PublicationKey, RecordedPublication>,
    pending: BTreeMap<PublicationKey, IntentGeneration>,
    last_intent: IntentGeneration,
}

impl PublicationAuthority {
    pub fn create() -> Result<Self, PublicationError> {
        Ok(Self::create_for_project(ProjectId::generate()?))
    }

    pub fn project(&self) -> ProjectId {
        self.project
    }

    pub fn register_verified_member(
        &mut self,
        member: ProjectPublicKey,
    ) -> Result<(), PublicationError> {
        self.check_project(member.project())?;
        if !self.members.contains(&member) {
            self.advance_policy()?;
            self.members.insert(member);
        }
        Ok(())
    }

    pub fn remove_member(&mut self, member: ProjectPublicKey) -> Result<(), PublicationError> {
        self.check_project(member.project())?;
        if self.members.contains(&member) {
            self.advance_policy()?;
            self.members.remove(&member);
            for page in self.pages.values_mut() {
                page.readers.remove(&member);
            }
        }
        Ok(())
    }

    pub fn replace_page(
        &mut self,
        page: PageId,
        readers: BTreeSet<ProjectPublicKey>,
        paragraphs: BTreeMap<ParagraphId, ParagraphVersion>,
    ) -> Result<PageVersion, PublicationError> {
        for reader in &readers {
            self.check_member(*reader)?;
        }
        let version = PageVersion(self.advance_policy()?.0);
        drop(self.pages.insert(
            page,
            PagePolicy {
                version,
                readers,
                paragraphs,
            },
        ));
        Ok(version)
    }

    pub fn replace_readers(
        &mut self,
        page: PageId,
        readers: BTreeSet<ProjectPublicKey>,
    ) -> Result<(), PublicationError> {
        for reader in &readers {
            self.check_member(*reader)?;
        }
        let policy = self
            .pages
            .get_mut(&page)
            .ok_or(PublicationError::StaleAnchor)?;
        if policy.readers != readers {
            self.version = self.version.next()?;
            policy.readers = readers;
            self.pending.clear();
        }
        Ok(())
    }

    pub fn preview<'body>(
        &self,
        device: &ProjectDeviceKey,
        request: PublicationRequest<'body>,
        now: PublicationTime,
    ) -> Result<PublicationPreview<'body>, PublicationError> {
        let holder = device.public_key();
        self.check_member(holder)?;
        check_expiry(request.expires_at, now)?;
        let page = self.check_anchor(request.anchor)?;
        if !page.readers.contains(&holder) {
            return Err(PublicationError::NotPageReader);
        }
        let terms = IntentTerms {
            holder,
            destination: Destination {
                anchor: request.anchor,
                readers: page.readers.clone(),
            },
            policy_version: self.version,
            key: request.key,
            expires_at: request.expires_at,
            body_hash: body_hash(request.body),
        };
        Ok(PublicationPreview { terms, request })
    }

    pub fn confirm(
        &mut self,
        device: &ProjectDeviceKey,
        preview: PublicationPreview<'_>,
        now: PublicationTime,
    ) -> Result<PublicationIntent, PublicationError> {
        let terms = preview.terms;
        self.check_holder(device, &terms)?;
        self.check_current(&terms, now)?;
        let key = terms.key();
        let prior = self.recorded.get(&key);
        if let Some(prior) = prior {
            prior.check_effect(&terms.destination, preview.request.body)?;
        }
        let generation = self.last_intent.next()?;
        let signature = device.sign_publish_intent(&terms.signed_bytes(generation))?;
        self.last_intent = generation;
        if prior.is_none() {
            let _superseded = self.pending.insert(key, generation);
        }
        Ok(PublicationIntent {
            terms,
            generation,
            signature,
        })
    }

    pub fn cancel(
        &mut self,
        device: &ProjectDeviceKey,
        intent: &PublicationIntent,
    ) -> Result<(), PublicationError> {
        self.check_holder(device, &intent.terms)?;
        let key = intent.terms.key();
        if self.pending.get(&key) == Some(&intent.generation) {
            let _cancelled = self.pending.remove(&key);
        }
        Ok(())
    }

    pub fn consume(
        &mut self,
        device: &ProjectDeviceKey,
        intent: &PublicationIntent,
        body: &str,
        now: PublicationTime,
    ) -> Result<PublicationOutcome, PublicationError> {
        let terms = &intent.terms;
        self.check_holder(device, terms)?;
        if !terms.holder.verify_publish_intent(
            self.project,
            &terms.signed_bytes(intent.generation),
            &intent.signature,
        ) {
            return Err(PublicationError::InvalidSignature);
        }
        if terms.body_hash != body_hash(body) {
            return Err(PublicationError::BodyChanged);
        }
        let key = terms.key();
        let receipt = PublicationReceipt { request: terms.key };
        if let Some(prior) = self.recorded.get(&key) {
            prior.check_effect(&terms.destination, body)?;
            return Ok(PublicationOutcome::Replayed(receipt));
        }
        self.check_current(terms, now)?;
        if self.pending.get(&key) != Some(&intent.generation) {
            return Err(PublicationError::InactiveIntent);
        }
        let destination = Destination {
            anchor: terms.destination.anchor,
            readers: terms.destination.readers.clone(),
        };
        drop(self.recorded.insert(
            key,
            RecordedPublication {
                destination,
                body: body.into(),
            },
        ));
        let _consumed = self.pending.remove(&key);
        Ok(PublicationOutcome::Recorded(receipt))
    }

    fn check_project(&self, project: ProjectId) -> Result<(), PublicationError> {
        if self.project != project {
            return Err(PublicationError::WrongProject);
        }
        Ok(())
    }

    fn check_member(&self, member: ProjectPublicKey) -> Result<(), PublicationError> {
        self.check_project(member.project())?;
        if !self.members.contains(&member) {
            return Err(PublicationError::UnverifiedMember);
        }
        Ok(())
    }

    fn check_holder(
        &self,
        device: &ProjectDeviceKey,
        terms: &IntentTerms,
    ) -> Result<(), PublicationError> {
        self.check_project(terms.destination.anchor.project)?;
        let holder = device.public_key();
        self.check_project(holder.project())?;
        if holder != terms.holder {
            return Err(PublicationError::WrongHolder);
        }
        self.check_member(holder)
    }

    fn check_anchor(&self, anchor: NoteAnchor) -> Result<&PagePolicy, PublicationError> {
        self.check_project(anchor.project)?;
        let page = self
            .pages
            .get(&anchor.page)
            .ok_or(PublicationError::StaleAnchor)?;
        if page.version != anchor.page_version
            || page.paragraphs.get(&anchor.paragraph) != Some(&anchor.paragraph_version)
        {
            return Err(PublicationError::StaleAnchor);
        }
        Ok(page)
    }

    fn check_current(
        &self,
        terms: &IntentTerms,
        now: PublicationTime,
    ) -> Result<(), PublicationError> {
        check_expiry(terms.expires_at, now)?;
        let page = self.check_anchor(terms.destination.anchor)?;
        if page.readers != terms.destination.readers {
            return Err(PublicationError::AudienceChanged);
        }
        if !page.readers.contains(&terms.holder) {
            return Err(PublicationError::NotPageReader);
        }
        if self.version != terms.policy_version {
            return Err(PublicationError::StalePolicy);
        }
        Ok(())
    }

    fn advance_policy(&mut self) -> Result<PolicyVersion, PublicationError> {
        self.version = self.version.next()?;
        self.pending.clear();
        Ok(self.version)
    }
}

impl PolicyVersion {
    fn next(self) -> Result<Self, PublicationError> {
        let next = self
            .0
            .checked_add(1)
            .ok_or(PublicationError::PolicyVersionExhausted)?;
        Ok(Self(next))
    }
}

impl IntentGeneration {
    fn next(self) -> Result<Self, PublicationError> {
        let next = self
            .0
            .checked_add(1)
            .ok_or(PublicationError::IntentGenerationExhausted)?;
        Ok(Self(next))
    }
}

fn check_expiry(expires_at: PublicationTime, now: PublicationTime) -> Result<(), PublicationError> {
    if now >= expires_at {
        return Err(PublicationError::Expired);
    }
    Ok(())
}

fn body_hash(body: &str) -> blake3::Hash {
    blake3::Hasher::new_derive_key("Kasanagi publication body v1")
        .update(body.as_bytes())
        .finalize()
}
