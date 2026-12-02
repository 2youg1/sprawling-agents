// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::fs::OpenOptions;
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use kasanagi::group::{
    GroupCard, GroupCardKind, GroupNote, GroupOwner, GroupRef, PendingCheckpoint,
};
use kasanagi::identity::ProjectPublicKey;
use kasanagi::project_store::{PageRef, ProjectStore};
use kasanagi::publication::{PublicationTime, RequestKey};
use kasanagi::relay_client::MailboxClient;

use crate::workspace::Result;

pub(crate) struct PageDelivery {
    pub page: PageRef,
    pub group: Option<GroupRef>,
    pub owner: Option<GroupOwner>,
    pub cards: Vec<ExchangeCard>,
    pub pending: Option<Transfer>,
    pub selected_note: Option<(RequestKey, String)>,
    pub cursor: u64,
    pub received: Vec<GroupNote>,
}

pub(crate) struct ExchangeCard {
    pub label: &'static str,
    pub value: String,
}

#[derive(Clone, Copy)]
pub(crate) enum TransferKind {
    OpenGroup,
    Send,
    Fetch,
    SaveAttachment,
}

pub(crate) enum RelayOperation {
    OpenGroup,
    Send(MailboxClient, RequestKey),
    Fetch(MailboxClient, u64),
    SaveAttachment(ProjectPublicKey, RequestKey, PathBuf),
}

pub(crate) struct Transfer {
    pub group: GroupRef,
    pub page: PageRef,
    pub peer: PendingCheckpoint,
    pub operation: RelayOperation,
}

pub(crate) enum TransferReceipt {
    Group(GroupOwner),
    Sent,
    Received(u64, Option<GroupNote>),
    Empty,
    AttachmentSaved,
}

impl ExchangeCard {
    pub fn new(label: &'static str, value: String) -> Self {
        Self { label, value }
    }
}

impl PageDelivery {
    pub fn new(page: PageRef, group: Option<GroupRef>) -> Self {
        Self {
            page,
            group,
            owner: None,
            cards: Vec::new(),
            pending: None,
            selected_note: None,
            cursor: 0,
            received: Vec::new(),
        }
    }

    pub fn selected_group(&self) -> Result<GroupRef> {
        self.group
            .ok_or_else(|| "Create a reader group or accept its welcome card first.".into())
    }

    pub fn apply_card(
        &mut self,
        store: &mut ProjectStore,
        fingerprint: &str,
        card: &str,
    ) -> Result<()> {
        let card = GroupCard::parse(card)?;
        match card.kind() {
            GroupCardKind::KeyPackage => {
                let member = verified_peer(store, fingerprint)?;
                let owner = self
                    .owner
                    .as_mut()
                    .ok_or("Resume ownership of this reader group first.")?;
                let update = store.add_group_reader(owner, member, card.bytes())?;
                self.cards = vec![
                    ExchangeCard::new("Copy welcome card", GroupCard::welcome(&update.welcome)?),
                    ExchangeCard::new("Copy membership update", GroupCard::commit(&update.commit)?),
                ];
            }
            GroupCardKind::Welcome => {
                let owner = verified_peer(store, fingerprint)?;
                self.group = Some(store.accept_reader_welcome(owner, card.bytes())?);
                self.owner = None;
                self.received.clear();
                self.cursor = 0;
            }
            GroupCardKind::Commit => {
                store.accept_reader_commit(self.selected_group()?, card.bytes().to_vec())?;
            }
        }
        Ok(())
    }

    pub fn record(&mut self, receipt: TransferReceipt) -> &'static str {
        match receipt {
            TransferReceipt::Group(owner) => {
                self.owner = Some(owner);
                "Group ownership resumed."
            }
            TransferReceipt::Sent => "Encrypted note accepted by the configured relay.",
            TransferReceipt::Received(cursor, note) => {
                self.cursor = cursor;
                if let Some(note) = note {
                    self.received.push(note);
                    "Received and verified an encrypted note."
                } else {
                    "This encrypted note was already present."
                }
            }
            TransferReceipt::Empty => "The configured relay has no next note.",
            TransferReceipt::AttachmentSaved => "Verified attachment saved to the chosen file.",
        }
    }
}

impl Transfer {
    pub fn perform(
        self,
        response: &str,
        workspace: &Arc<Mutex<ProjectStore>>,
    ) -> Result<TransferReceipt> {
        let mut proof = self.peer.complete(response, clock)?;
        let mut store = workspace
            .lock()
            .map_err(|_| "Reopen the Project to resume local access.")?;
        match self.operation {
            RelayOperation::OpenGroup => Ok(TransferReceipt::Group(
                store.resume_group_owner(self.group, &mut proof)?,
            )),
            RelayOperation::Send(mut relay, request) => {
                store.send_page_note(self.page, request, &mut proof, &mut |envelope| {
                    relay.submit(envelope)
                })?;
                Ok(TransferReceipt::Sent)
            }
            RelayOperation::Fetch(relay, cursor) => {
                let Some((cursor, envelope)) = relay.receive_after(self.group, cursor)? else {
                    return Ok(TransferReceipt::Empty);
                };
                let verified = store.receive_page_group_note(self.page, &envelope, &mut proof)?;
                Ok(TransferReceipt::Received(cursor, verified))
            }
            RelayOperation::SaveAttachment(author, request, target) => {
                let content = store
                    .download_page_attachment(self.page, author, request, &mut proof)?
                    .ok_or("This verified note has no available attachment.")?;
                let mut options = OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)]
                options.mode(0o600);
                let mut file = options.open(target)?;
                file.write_all(&content)?;
                file.sync_all()?;
                Ok(TransferReceipt::AttachmentSaved)
            }
        }
    }
}

pub(crate) fn verified_peer(store: &ProjectStore, fingerprint: &str) -> Result<ProjectPublicKey> {
    store
        .verified_members()?
        .into_iter()
        .find(|device| *device != store.device() && device.fingerprint() == fingerprint.trim())
        .ok_or_else(|| "Enter a different verified device fingerprint from this Project.".into())
}

fn clock() -> PublicationTime {
    PublicationTime(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(u64::MAX, |now| now.as_secs()),
    )
}
