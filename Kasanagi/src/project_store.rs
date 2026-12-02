// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;

use rusqlite::{Connection, ErrorCode, Transaction, TransactionBehavior};
use secrecy::SecretString;
use thiserror::Error;
use zeroize::Zeroizing;

use crate::identity::{IdentityError, ProjectDeviceKey, ProjectId, ProjectPublicKey};
use crate::publication::{
    NoteAnchor, PageId, PublicationAuthority, PublicationError, PublicationIntent, RequestKey,
};

mod archive;
mod attachment;
mod content;
mod coordinators;
mod database;
mod draft;
mod duress;
mod enrollment;
mod erase;
mod legacy;
mod local_notes;
mod memory;
mod passage;
mod repository;
mod trust;

pub use archive::BackupNotes;
pub use coordinators::{CoordinatorPrograms, CoordinatorSlot};
pub use draft::DraftPreview;
pub use duress::DuressOutcome;
pub use enrollment::{PendingEnrollment, PendingRoster, RosterError, RosterReview};
pub use legacy::{LegacyCopy, LegacyImportError, LegacyImportReceipt};
pub use memory::{
    ImportedMemory, MEMORY_PASSAGE_BYTES, MemoryOrigin, MemoryPreview, PassageImportError,
};
pub(crate) use passage::{MAX_ORIGINAL_PASSAGE_BYTES, read_passage};
pub use repository::{RepositoryError, RepositoryPreview};
pub use trust::LocalProjectTrust;
use trust::{AuthorityAccess, Checkpoint, TrustedTransaction};

#[cfg(test)]
mod tests;

pub struct ProjectStore {
    conn: Connection,
    authority: PublicationAuthority,
    device: ProjectDeviceKey,
    maintainer: bool,
    usable: bool,
    access: AuthorityAccess,
    instance: [u8; 32],
    unlock_proof: Zeroizing<[u8; 32]>,
    file_proof: Result<[u8; 32], StoreError>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct PlanId {
    project: ProjectId,
    id: u128,
}

impl fmt::Debug for PlanId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PlanId(..)")
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct PageRef {
    project: ProjectId,
    id: PageId,
}

impl fmt::Debug for PageRef {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PageRef(..)")
    }
}

impl PageRef {
    #[must_use]
    pub fn page_id(self) -> PageId {
        self.id
    }

    pub(crate) fn from_ids(project: ProjectId, id: PageId) -> Self {
        Self { project, id }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct DraftId {
    project: ProjectId,
    id: u128,
}

impl DraftId {
    pub(crate) fn from_ids(project: ProjectId, id: u128) -> Self {
        Self { project, id }
    }
}

impl fmt::Debug for DraftId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("DraftId(..)")
    }
}

pub struct Plan {
    pub id: PlanId,
    pub title: String,
}

pub struct Page {
    pub id: PageRef,
    pub plan: PlanId,
    pub title: String,
}

pub struct Paragraph {
    pub anchor: NoteAnchor,
    pub body: String,
}

pub struct Draft {
    pub id: DraftId,
    pub anchor: NoteAnchor,
    pub body: String,
    pub published: bool,
    pub origin: DraftOrigin,
    revision: u64,
    agent_receipt: Option<u128>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DraftOrigin {
    Person,
    Agent,
}

pub struct Note {
    pub id: DraftId,
    pub anchor: NoteAnchor,
    pub author: ProjectPublicKey,
    pub body: String,
    pub origin: DraftOrigin,
}

impl Note {
    #[must_use]
    pub fn request_key(&self) -> RequestKey {
        RequestKey(self.id.id)
    }
}

pub struct PendingPublication {
    draft: DraftId,
    revision: u64,
    intent: PublicationIntent,
    readers: BTreeSet<ProjectPublicKey>,
    instance: [u8; 32],
}

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("the Project path already exists")]
    Exists,
    #[error("provide a nonempty Project passphrase of at most 1024 bytes without NUL")]
    InvalidPassphrase,
    #[error("the passphrase or the encrypted Project format is invalid")]
    BadPassphraseOrFormat,
    #[error(
        "the installed database backend does not match the supported SQLCipher and SQLite versions"
    )]
    UnsupportedCipherBackend,
    #[error("another process holds this Project open")]
    Busy,
    #[error("access to the Project storage was denied")]
    AccessDenied,
    #[error("the Project handle belongs to a different Project")]
    WrongProject,
    #[error("select three absolute program paths of at most 4096 bytes each")]
    InvalidPrograms,
    #[error("the Project record does not exist")]
    NotFound,
    #[error("the selected file or its parent folder does not exist")]
    PathMissing,
    #[error("the saved draft changed after review")]
    DraftChanged,
    #[error(
        "the note must contain 1 to {} UTF-8 bytes",
        crate::group::MAX_NOTE_BODY_BYTES
    )]
    InvalidNoteBody,
    #[error(
        "the note, selected passage and attachment together are too large for encrypted delivery"
    )]
    NotePayloadTooLarge,
    #[error("the attachment name, size or encrypted content is invalid")]
    InvalidAttachment,
    #[error("the selected source passage is empty or too large to share")]
    InvalidPassage,
    #[error("this approval came from a prior Project opening. Review the saved draft again")]
    ReviewRequired,
    #[error("the draft has already been published")]
    AlreadyPublished,
    #[error("the Agent draft lacks a source authorization for the current audience")]
    AgentOriginUnavailable,
    #[error("the local device does not manage membership for this Project")]
    NotMaintainer,
    #[error("the Project membership card, fingerprint or signature is invalid")]
    InvalidEnrollment,
    #[error("the Project membership invitation has expired")]
    InvitationExpired,
    #[error("the Project membership invitation was already accepted by a different request")]
    InvitationUsed,
    #[error(
        "the Project is open for cached reading and drafts. Restore current authority before publishing or delegating"
    )]
    AuthorityRequired,
    #[error("the independent Project checkpoint is unavailable")]
    TrustUnavailable,
    #[error(
        "the Project checkpoint is older or uncertain. Recover the current file to resume protected operations"
    )]
    TrustMismatch,
    #[error("protected operations were permanently disabled for this local Project identity")]
    TrustErased,
    #[error("local Project access was revoked and erasure could not be verified")]
    EraseUnverified,
    #[error("enter a distinct duress phrase between 16 and 1024 bytes, without NUL")]
    InvalidDuressPhrase,
    #[error(
        "the enrolled Project file changed. Select the original file before applying its local duress action"
    )]
    DuressTargetChanged,
    #[error("the record revision is exhausted")]
    RevisionExhausted,
    #[error("the Project storage operation failed")]
    Storage,
    #[error("the outcome of the storage commit is uncertain. Reopen the Project before retrying")]
    ReopenRequired,
    #[error(transparent)]
    Identity(#[from] IdentityError),
    #[error(transparent)]
    Publication(#[from] PublicationError),
}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Self::Busy,
            Some(ErrorCode::PermissionDenied | ErrorCode::ReadOnly) => Self::AccessDenied,
            Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => {
                Self::BadPassphraseOrFormat
            }
            _ if matches!(error, rusqlite::Error::QueryReturnedNoRows) => Self::NotFound,
            _ => Self::Storage,
        }
    }
}

impl ProjectStore {
    pub fn create(path: &Path, passphrase: &SecretString) -> Result<Self, StoreError> {
        let authority = PublicationAuthority::create()?;
        let project = authority.project();
        database::create(
            path,
            passphrase,
            authority,
            database::LocalIdentity::Maintainer,
        )?;
        Self::open_newly_installed(path, passphrase, project)
    }

    pub fn create_with_trust(
        path: &Path,
        passphrase: &SecretString,
        trust: &LocalProjectTrust,
    ) -> Result<Self, StoreError> {
        let mut store = Self::create(path, passphrase)?;
        store.establish_trust(trust)?;
        Ok(store)
    }

    pub fn open(path: &Path, passphrase: &SecretString) -> Result<Self, StoreError> {
        database::open(path, passphrase, None)
    }

    pub fn open_expected(
        path: &Path,
        passphrase: &SecretString,
        expected: ProjectId,
    ) -> Result<Self, StoreError> {
        database::open(path, passphrase, Some(expected))
    }

    pub fn open_with_trust(
        path: &Path,
        passphrase: &SecretString,
        trust: &LocalProjectTrust,
    ) -> Result<Self, StoreError> {
        let mut store = Self::open(path, passphrase)?;
        store.check_trust_path(trust)?;
        store.access =
            AuthorityAccess::Anchored(trust.load(store.device(), Checkpoint::read(&store.conn)?)?);
        Ok(store)
    }

    pub fn open_cached_with_trust(
        path: &Path,
        passphrase: &SecretString,
        trust: &LocalProjectTrust,
    ) -> Result<Self, StoreError> {
        let mut store = Self::open(path, passphrase)?;
        store.check_trust_path(trust)?;
        store.access = AuthorityAccess::GuardedCache {
            _lock: trust.hold_cache(store.device())?,
        };
        Ok(store)
    }

    pub fn open_for_erasure(
        path: &Path,
        passphrase: &SecretString,
        trust: &LocalProjectTrust,
    ) -> Result<Self, StoreError> {
        let mut store = Self::open(path, passphrase)?;
        store.check_trust_path(trust)?;
        store.access = AuthorityAccess::Erasing(trust.load_erased(store.device())?);
        Ok(store)
    }

    fn open_newly_installed(
        path: &Path,
        passphrase: &SecretString,
        project: ProjectId,
    ) -> Result<Self, StoreError> {
        let mut store = Self::open_expected(path, passphrase, project)?;
        store.access = AuthorityAccess::Live;
        Ok(store)
    }

    #[must_use]
    pub fn is_cache_only(&self) -> bool {
        !self.usable
            || matches!(
                &self.access,
                AuthorityAccess::CacheOnly
                    | AuthorityAccess::GuardedCache { .. }
                    | AuthorityAccess::Erasing(_)
            )
    }

    #[must_use]
    pub fn project(&self) -> ProjectId {
        self.authority.project()
    }

    #[must_use]
    pub fn device(&self) -> ProjectPublicKey {
        self.device.public_key()
    }

    #[must_use]
    pub fn can_manage_membership(&self) -> bool {
        self.check_maintainer().is_ok()
    }

    pub fn verified_members(&self) -> Result<BTreeSet<ProjectPublicKey>, StoreError> {
        self.check_local_member()?;
        Ok(self.authority.verified_members().clone())
    }

    #[cfg(test)]
    pub(crate) fn register_verified_member(
        &mut self,
        member: ProjectPublicKey,
    ) -> Result<(), StoreError> {
        self.change(|_, authority, _| Ok(authority.register_verified_member(member)?))
    }

    pub fn remove_member(&mut self, member: ProjectPublicKey) -> Result<(), StoreError> {
        self.check_maintainer()?;
        self.change(|_, authority, _| Ok(authority.remove_member(member)?))
    }

    pub(crate) fn authority(&self) -> &PublicationAuthority {
        &self.authority
    }

    pub(crate) fn transaction(&mut self) -> Result<TrustedTransaction<'_>, StoreError> {
        Ok(self.capability_transaction()?.0)
    }

    pub(crate) fn capability_transaction(
        &mut self,
    ) -> Result<
        (
            TrustedTransaction<'_>,
            &PublicationAuthority,
            &ProjectDeviceKey,
        ),
        StoreError,
    > {
        self.require_current_authority()?;
        let db = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let tx = TrustedTransaction {
            db,
            access: &mut self.access,
            usable: &mut self.usable,
        };
        Ok((tx, &self.authority, &self.device))
    }

    pub(crate) fn capability_instance(&self) -> [u8; 32] {
        self.instance
    }

    pub(crate) fn cache_connection(&self) -> Result<&Connection, StoreError> {
        self.ready()?;
        Ok(&self.conn)
    }

    fn require_current_authority(&self) -> Result<(), StoreError> {
        self.ready()?;
        if self.is_cache_only() {
            return Err(StoreError::AuthorityRequired);
        }
        Ok(())
    }

    fn check_project(&self, project: ProjectId) -> Result<(), StoreError> {
        self.ready()?;
        if self.project() != project {
            return Err(StoreError::WrongProject);
        }
        Ok(())
    }

    fn check_maintainer(&self) -> Result<(), StoreError> {
        self.require_current_authority()?;
        self.check_local_member()?;
        if !self.maintainer {
            return Err(StoreError::NotMaintainer);
        }
        Ok(())
    }

    fn ready(&self) -> Result<(), StoreError> {
        if !self.usable {
            return Err(StoreError::ReopenRequired);
        }
        Ok(())
    }

    fn change<T>(
        &mut self,
        operation: impl FnOnce(
            &Transaction<'_>,
            &mut PublicationAuthority,
            &ProjectDeviceKey,
        ) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.require_current_authority()?;
        let saved = self
            .authority
            .durable_bytes()
            .map_err(|_| StoreError::Storage)?;
        let mut authority = PublicationAuthority::from_durable(self.project(), &saved)
            .map_err(|_| StoreError::Storage)?;
        let (db, _, device) = self.capability_transaction()?;
        let output = operation(&db, &mut authority, device)?;
        let saved = authority.durable_bytes().map_err(|_| StoreError::Storage)?;
        db.execute(
            "UPDATE project_identity SET authority = ?1 WHERE singleton = 1",
            [saved],
        )?;
        db.commit()?;
        self.authority = authority;
        Ok(output)
    }
}
