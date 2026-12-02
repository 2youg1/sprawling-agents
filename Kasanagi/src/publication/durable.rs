// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use serde::{Deserialize, Serialize};

use super::*;

#[derive(Serialize, Deserialize)]
struct StoredPolicy<'a> {
    project: [u8; 32],
    version: u64,
    members: Vec<[u8; 32]>,
    pages: Vec<(u128, StoredPage)>,
    pending: Vec<(StoredRequest, u64)>,
    recorded: Vec<(StoredRequest, StoredRecord<'a>)>,
    last_intent: u64,
}

type StoredRequest = ([u8; 32], u128);

#[derive(Serialize, Deserialize)]
struct StoredPage {
    version: u64,
    readers: Vec<[u8; 32]>,
    paragraphs: Vec<(u128, u64)>,
}

#[derive(Serialize, Deserialize)]
struct StoredRecord<'a> {
    anchor: (u128, u64, u128, u64),
    readers: Vec<[u8; 32]>,
    body: std::borrow::Cow<'a, str>,
}

impl PageVersion {
    pub fn number(self) -> u64 {
        self.0
    }

    pub(crate) fn from_stored(value: u64) -> Self {
        Self(value)
    }

    pub(crate) fn as_stored(self) -> u64 {
        self.0
    }
}

impl PublicationAuthority {
    pub(crate) fn create_for_project(project: ProjectId) -> Self {
        Self {
            project,
            version: PolicyVersion(0),
            members: BTreeSet::new(),
            pages: BTreeMap::new(),
            recorded: BTreeMap::new(),
            pending: BTreeMap::new(),
            last_intent: IntentGeneration(0),
        }
    }

    pub(crate) fn is_verified_member(&self, member: ProjectPublicKey) -> bool {
        self.check_member(member).is_ok()
    }

    pub(crate) fn verified_members(&self) -> &BTreeSet<ProjectPublicKey> {
        &self.members
    }

    pub(crate) fn policy_checkpoint(&self) -> u64 {
        self.version.0
    }

    pub(crate) fn adopt_initial_checkpoint(&mut self, checkpoint: u64) {
        self.version.0 = self.version.0.max(checkpoint);
    }

    pub(crate) fn page_readers(
        &self,
        page: PageId,
    ) -> Result<&BTreeSet<ProjectPublicKey>, PublicationError> {
        let page = self.pages.get(&page).ok_or(PublicationError::StaleAnchor)?;
        Ok(&page.readers)
    }

    pub(crate) fn page_reader(
        &self,
        page: PageId,
        member: ProjectPublicKey,
    ) -> Result<(), PublicationError> {
        self.check_member(member)?;
        if !self.page_readers(page)?.contains(&member) {
            return Err(PublicationError::NotPageReader);
        }
        Ok(())
    }

    pub(crate) fn readers_for(
        &self,
        anchor: NoteAnchor,
    ) -> Result<&BTreeSet<ProjectPublicKey>, PublicationError> {
        Ok(&self.check_anchor(anchor)?.readers)
    }

    pub(crate) fn durable_bytes(&self) -> Result<Vec<u8>, serde_json::Error> {
        let stored = StoredPolicy {
            project: *self.project.as_bytes(),
            version: self.version.0,
            members: key_bytes(&self.members),
            pages: self
                .pages
                .iter()
                .map(|(id, page)| {
                    (
                        id.0,
                        StoredPage {
                            version: page.version.0,
                            readers: key_bytes(&page.readers),
                            paragraphs: page
                                .paragraphs
                                .iter()
                                .map(|(id, version)| (id.0, version.0))
                                .collect(),
                        },
                    )
                })
                .collect(),
            pending: self
                .pending
                .iter()
                .map(|(key, generation)| (store_request(*key), generation.0))
                .collect(),
            recorded: self
                .recorded
                .iter()
                .map(|(key, record)| {
                    let anchor = record.destination.anchor;
                    (
                        store_request(*key),
                        StoredRecord {
                            anchor: (
                                anchor.page.0,
                                anchor.page_version.0,
                                anchor.paragraph.0,
                                anchor.paragraph_version.0,
                            ),
                            readers: key_bytes(&record.destination.readers),
                            body: std::borrow::Cow::Borrowed(&record.body),
                        },
                    )
                })
                .collect(),
            last_intent: self.last_intent.0,
        };
        serde_json::to_vec(&stored)
    }

    pub(crate) fn from_durable(
        project: ProjectId,
        bytes: &[u8],
    ) -> Result<Self, serde_json::Error> {
        let stored: StoredPolicy<'_> = serde_json::from_slice(bytes)?;
        if &stored.project != project.as_bytes() {
            return Err(serde::de::Error::custom(
                "publication state belongs to another Project",
            ));
        }
        Ok(Self {
            project,
            version: PolicyVersion(stored.version),
            members: load_keys(project, stored.members),
            pages: stored
                .pages
                .into_iter()
                .map(|(id, page)| {
                    (
                        PageId(id),
                        PagePolicy {
                            version: PageVersion(page.version),
                            readers: load_keys(project, page.readers),
                            paragraphs: page
                                .paragraphs
                                .into_iter()
                                .map(|(id, version)| (ParagraphId(id), ParagraphVersion(version)))
                                .collect(),
                        },
                    )
                })
                .collect(),
            pending: stored
                .pending
                .into_iter()
                .map(|(key, generation)| (load_request(project, key), IntentGeneration(generation)))
                .collect(),
            recorded: stored
                .recorded
                .into_iter()
                .map(|(key, record)| {
                    let (page, page_version, paragraph, paragraph_version) = record.anchor;
                    (
                        load_request(project, key),
                        RecordedPublication {
                            destination: Destination {
                                anchor: NoteAnchor {
                                    project,
                                    page: PageId(page),
                                    page_version: PageVersion(page_version),
                                    paragraph: ParagraphId(paragraph),
                                    paragraph_version: ParagraphVersion(paragraph_version),
                                },
                                readers: load_keys(project, record.readers),
                            },
                            body: record.body.into_owned().into_boxed_str(),
                        },
                    )
                })
                .collect(),
            last_intent: IntentGeneration(stored.last_intent),
        })
    }
}

fn key_bytes(keys: &BTreeSet<ProjectPublicKey>) -> Vec<[u8; 32]> {
    keys.iter().map(|key| *key.as_bytes()).collect()
}

fn load_keys(project: ProjectId, keys: Vec<[u8; 32]>) -> BTreeSet<ProjectPublicKey> {
    keys.into_iter()
        .map(|key| ProjectPublicKey::from_stored_bytes(project, key))
        .collect()
}

fn store_request((key, request): PublicationKey) -> StoredRequest {
    (*key.as_bytes(), request.0)
}

fn load_request(project: ProjectId, (key, request): StoredRequest) -> PublicationKey {
    (
        ProjectPublicKey::from_stored_bytes(project, key),
        RequestKey(request),
    )
}
