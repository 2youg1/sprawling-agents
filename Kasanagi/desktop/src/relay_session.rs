// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use kasanagi::group::{
    GroupCard, GroupCardKind, GroupError, GroupNote, GroupOwner, GroupRef, PendingCheckpoint,
};
use kasanagi::identity::ProjectPublicKey;
use kasanagi::project_store::{PageRef, ProjectStore};
use kasanagi::publication::{PublicationTime, RequestKey};
use kasanagi::relay_client::{MailboxClient, MailboxCursor, MailboxRead};

use crate::relay_diagnostic::LocalTransferError;
use crate::workspace::Result;

pub(crate) struct PageDelivery {
    pub page: PageRef,
    pub group: Option<GroupRef>,
    pub attached: bool,
    pub local_owner: bool,
    pub owner: Option<GroupOwner>,
    pub admission_recipient: Option<ProjectPublicKey>,
    pub cards: Vec<ExchangeCard>,
    pub pending: Option<Transfer>,
    pub selected_note: Option<(RequestKey, String)>,
    pub cursor: Option<MailboxCursor>,
    pub received: Vec<GroupNote>,
}

pub(crate) struct ExchangeCard {
    pub label: &'static str,
    pub value: String,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum TransferKind {
    OpenGroup,
    Send,
    Fetch,
    SaveAttachment,
}

pub(crate) enum RelayOperation {
    OpenGroup,
    Send(MailboxClient, RequestKey),
    Fetch(MailboxClient, Option<MailboxCursor>),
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
    Received(MailboxCursor, Option<Box<GroupNote>>),
    Obsolete(MailboxCursor),
    Empty(MailboxCursor, bool),
    Continue(MailboxCursor),
    AttachmentSaved,
}

impl ExchangeCard {
    pub fn new(label: &'static str, value: String) -> Self {
        Self { label, value }
    }
}

impl PageDelivery {
    pub fn new(page: PageRef, group: Option<GroupRef>, attached: bool, local_owner: bool) -> Self {
        Self {
            page,
            group,
            attached,
            local_owner,
            owner: None,
            admission_recipient: None,
            cards: Vec::new(),
            pending: None,
            selected_note: None,
            cursor: None,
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
                store.add_group_reader(owner, member, card.bytes())?;
                self.cards.clear();
                self.admission_recipient = Some(member);
            }
            GroupCardKind::Welcome => {
                let owner = verified_peer(store, fingerprint)?;
                let active = store.group_for_page(self.page)?;
                let prepared =
                    store.accept_reader_welcome_for_page(self.page, owner, card.bytes())?;
                self.group = Some(prepared);
                self.attached = active == self.group;
                self.local_owner = false;
                self.owner = None;
                self.admission_recipient = None;
                self.cards.clear();
                self.received.clear();
                self.cursor = None;
            }
            GroupCardKind::Commit => {
                store.accept_reader_commit(self.selected_group()?, card.bytes().to_vec())?;
                self.admission_recipient = None;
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
                self.cursor = Some(cursor);
                if let Some(note) = note {
                    self.received.push(*note);
                    "Received and verified an encrypted note."
                } else {
                    "This encrypted note was already present."
                }
            }
            TransferReceipt::Obsolete(cursor) => {
                self.cursor = Some(cursor);
                "Skipped an encrypted note from an earlier reader-group epoch. Retrieve again to continue."
            }
            TransferReceipt::Empty(cursor, skipped_other_groups) => {
                self.cursor = Some(cursor);
                if skipped_other_groups {
                    "The remaining encrypted records were for other reader groups."
                } else {
                    "The configured relay has no next note."
                }
            }
            TransferReceipt::Continue(cursor) => {
                self.cursor = Some(cursor);
                "Skipped encrypted records for other reader groups. Retrieve again to continue."
            }
            TransferReceipt::AttachmentSaved => "Verified attachment saved to the chosen file.",
        }
    }
}

impl Transfer {
    pub fn perform(
        self,
        response: &str,
        workspace: &Arc<Mutex<ProjectStore>>,
        clock: fn() -> PublicationTime,
    ) -> Result<TransferReceipt> {
        let mut proof = self.peer.complete(response, clock)?;
        let mut store = workspace
            .lock()
            .map_err(|_| LocalTransferError::Workspace)?;
        match self.operation {
            RelayOperation::OpenGroup => Ok(TransferReceipt::Group(
                store.resume_group_owner(self.group, &mut proof)?,
            )),
            RelayOperation::Send(relay, request) => {
                let mut transport_error = None;
                let outcome =
                    store.send_page_note(self.page, request, &mut proof, &mut |envelope| {
                        relay.submit_checked(envelope).map_err(|error| {
                            transport_error = Some(error);
                            GroupError::RelayUnavailable
                        })
                    });
                if let Some(error) = transport_error {
                    return Err(error.into());
                }
                outcome?;
                Ok(TransferReceipt::Sent)
            }
            RelayOperation::Fetch(relay, cursor) => {
                match relay.receive_after(self.group, cursor)? {
                    MailboxRead::Note(cursor, envelope) => {
                        match store.receive_page_group_note(self.page, &envelope, &mut proof) {
                            Ok(verified) => {
                                Ok(TransferReceipt::Received(cursor, verified.map(Box::new)))
                            }
                            Err(GroupError::ObsoleteEpoch) => Ok(TransferReceipt::Obsolete(cursor)),
                            Err(error) => Err(error.into()),
                        }
                    }
                    MailboxRead::Empty {
                        cursor,
                        skipped_other_groups,
                    } => Ok(TransferReceipt::Empty(cursor, skipped_other_groups)),
                    MailboxRead::Continue(cursor) => Ok(TransferReceipt::Continue(cursor)),
                }
            }
            RelayOperation::SaveAttachment(author, request, target) => {
                let content = store
                    .download_page_attachment(self.page, author, request, &mut proof)?
                    .ok_or(crate::relay_diagnostic::LocalTransferError::MissingAttachment)?;
                save_attachment(&target, |file| file.write_all(&content))?;
                Ok(TransferReceipt::AttachmentSaved)
            }
        }
    }
}

fn save_attachment(
    target: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let directory = target.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let mut file = tempfile::NamedTempFile::new_in(directory)
        .map_err(|error| io::Error::from(error.kind()))?;
    write(file.as_file_mut())?;
    file.as_file().sync_all()?;
    file.persist_noclobber(target)
        .map(drop)
        .map_err(|error| error.error)
}

pub(crate) fn verified_peer(store: &ProjectStore, fingerprint: &str) -> Result<ProjectPublicKey> {
    store
        .verified_members()?
        .into_iter()
        .find(|device| *device != store.device() && device.fingerprint() == fingerprint.trim())
        .ok_or_else(|| "Enter a different verified device fingerprint from this Project.".into())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn failed_write_keeps_the_destination_free_for_retry() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let target = directory.path().join("download.txt");
        assert!(matches!(
            save_attachment(&target, |file| {
                file.write_all(b"partial plaintext")?;
                Err(io::ErrorKind::StorageFull.into())
            }),
            Err(error) if error.kind() == io::ErrorKind::StorageFull
        ));
        assert!(!target.try_exists()?);
        assert!(fs::read_dir(directory.path())?.next().is_none());

        save_attachment(&target, |file| file.write_all(b"verified attachment"))?;
        assert_eq!(fs::read(&target)?, b"verified attachment");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&target)?.permissions().mode() & 0o077, 0);
        }
        Ok(())
    }

    #[test]
    fn save_preserves_a_destination_created_while_the_attachment_is_written() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let target = directory.path().join("download.txt");
        assert!(matches!(
            save_attachment(&target, |file| {
                file.write_all(b"verified attachment")?;
                fs::File::create_new(&target)?.write_all(b"existing content")
            }),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists
        ));
        assert_eq!(fs::read(&target)?, b"existing content");
        assert_eq!(fs::read_dir(directory.path())?.count(), 1);
        Ok(())
    }

    #[test]
    fn destination_errors_keep_the_kind_without_a_private_path() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let target = directory.path().join("private-missing-folder/download.txt");
        let result = save_attachment(&target, |file| file.write_all(b"verified attachment"));
        assert!(matches!(
            result,
            Err(error) if error.kind() == io::ErrorKind::NotFound
                && !error.to_string().contains("private-missing-folder")
        ));
        assert!(!target.try_exists()?);
        Ok(())
    }
}
