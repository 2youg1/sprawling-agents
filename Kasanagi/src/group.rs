// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use openmls::prelude::{
    BasicCredential, Ciphersuite, CredentialWithKey, GroupId, KeyPackage, KeyPackageIn, LeafNode,
    MlsGroup, MlsGroupCreateConfig, MlsGroupJoinConfig, MlsMessageBodyIn, MlsMessageIn,
    MlsMessageOut, OpenMlsRand, PURE_CIPHERTEXT_WIRE_FORMAT_POLICY, ProcessedMessageContent,
    ProtocolVersion, Sender, StagedWelcome, WireFormat,
    tls_codec::{Deserialize, Serialize},
};
use openmls_traits::{
    OpenMlsProvider,
    signatures::{Signer, SignerError},
    types::SignatureScheme,
};
use rusqlite::{Connection, params};
use thiserror::Error;

use crate::identity::{ProjectDeviceKey, ProjectId, ProjectPublicKey};
use crate::project_store::{ProjectStore, StoreError};
use crate::publication::RequestKey;

pub(crate) mod attachment;
mod checkpoint;
mod exchange;
mod inbox;
mod note_wire;
mod notes;
mod storage;
#[cfg(test)]
mod tests;

pub use attachment::{AttachmentInfo, MAX_ATTACHMENT_BYTES};
pub use checkpoint::GroupFreshness;
use checkpoint::{CheckpointChallenge, CheckpointProof};
pub use exchange::{GroupCard, GroupCardKind, PendingCheckpoint};
pub use note_wire::GroupNote;
pub(crate) use storage::initialize;
use storage::{
    load_group, open_provider, read_control, require_owner, save_control, save_provider,
};

const CIPHERSUITE_ID: u16 = 1;
const GROUP_BYTES: usize = 16;
pub const MAX_WIRE_BYTES: usize = 256 * 1024;
const PRIVATE_MESSAGE_PADDING: usize = 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GroupRef {
    pub project: ProjectId,
    pub id: [u8; GROUP_BYTES],
}

impl GroupRef {
    fn mls_id(self) -> GroupId {
        GroupId::from_slice(&self.id)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WireEnvelope {
    group: GroupRef,
    request: RequestKey,
    bytes: Vec<u8>,
}

impl WireEnvelope {
    pub fn from_ciphertext(
        group: GroupRef,
        request: RequestKey,
        bytes: Vec<u8>,
    ) -> Result<Self, GroupError> {
        let envelope = Self {
            group,
            request,
            bytes,
        };
        envelope.protocol()?;
        Ok(envelope)
    }

    pub fn group(&self) -> GroupRef {
        self.group
    }

    pub fn request(&self) -> RequestKey {
        self.request
    }

    pub fn ciphertext(&self) -> &[u8] {
        &self.bytes
    }

    fn protocol(&self) -> Result<openmls::prelude::ProtocolMessage, GroupError> {
        let protocol = decode(&self.bytes)?
            .try_into_protocol_message()
            .map_err(|_| GroupError::InvalidWire)?;
        if protocol.wire_format() != WireFormat::PrivateMessage
            || protocol.group_id().as_slice() != self.group.id
        {
            return Err(GroupError::InvalidWire);
        }
        Ok(protocol)
    }
}

pub struct ReaderChange {
    pub commit: Vec<u8>,
    pub welcome: Vec<u8>,
}

pub struct GroupOwner {
    group: GroupRef,
    epoch: u64,
}

impl GroupOwner {
    pub fn group(&self) -> GroupRef {
        self.group
    }

    pub fn epoch(&self) -> u64 {
        self.epoch
    }
}

#[derive(Debug, Error)]
pub enum GroupError {
    #[error("Project differs from the group route")]
    WrongProject,
    #[error("author or reader is absent from the verified Project membership")]
    UnverifiedMember,
    #[error("the local device is not a current reader")]
    NotReader,
    #[error("the membership update does not come from the group owner")]
    WrongOwner,
    #[error("the group does not exist on this device")]
    MissingGroup,
    #[error("the MLS input is invalid, too large, or has the wrong group or epoch")]
    InvalidWire,
    #[error("the attachment name, size or encrypted content is invalid")]
    InvalidAttachment,
    #[error("the request key already identifies a different group note")]
    RequestConflict,
    #[error("the group needs a current independently authenticated checkpoint")]
    StaleCheckpoint,
    #[error("the group note is no longer eligible for relay")]
    Held,
    #[error("the configured relay is unavailable")]
    RelayUnavailable,
    #[error("the MLS operation could not be completed")]
    Mls,
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("the group transaction could not be completed")]
    Database(#[from] rusqlite::Error),
}

struct DeviceSigner<'key>(&'key ProjectDeviceKey);

impl Signer for DeviceSigner<'_> {
    fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignerError> {
        self.0
            .sign_mls(payload)
            .map_err(|_| SignerError::SigningError)
    }

    fn signature_scheme(&self) -> SignatureScheme {
        SignatureScheme::ED25519
    }
}

fn cipher_suite() -> Result<Ciphersuite, GroupError> {
    Ciphersuite::try_from(CIPHERSUITE_ID).map_err(|_| GroupError::Mls)
}

fn decode(bytes: &[u8]) -> Result<MlsMessageIn, GroupError> {
    check_wire_size(bytes)?;
    MlsMessageIn::tls_deserialize_exact(bytes).map_err(|_| GroupError::InvalidWire)
}

fn to_wire(message: &MlsMessageOut) -> Result<Vec<u8>, GroupError> {
    let bytes = message.to_bytes().map_err(|_| GroupError::Mls)?;
    check_wire_size(&bytes)?;
    Ok(bytes)
}

fn check_wire_size(bytes: &[u8]) -> Result<(), GroupError> {
    if bytes.is_empty() || bytes.len() > MAX_WIRE_BYTES {
        return Err(GroupError::InvalidWire);
    }
    Ok(())
}

fn credential(key: ProjectPublicKey) -> CredentialWithKey {
    CredentialWithKey {
        credential: BasicCredential::new(key.as_bytes().to_vec()).into(),
        signature_key: key.as_bytes().to_vec().into(),
    }
}

fn matches_leaf(leaf: &LeafNode, key: ProjectPublicKey) -> bool {
    leaf.signature_key().as_slice() == key.as_bytes()
        && leaf.credential().serialized_content() == key.as_bytes()
}

fn check_reader(group: &MlsGroup, device: &ProjectDeviceKey) -> Result<(), GroupError> {
    if !group.is_active()
        || !group
            .own_leaf_node()
            .is_some_and(|leaf| matches_leaf(leaf, device.public_key()))
    {
        return Err(GroupError::NotReader);
    }
    Ok(())
}

impl ProjectStore {
    pub fn create_reader_group(&mut self) -> Result<GroupOwner, GroupError> {
        self.check_local_group_member()?;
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
        save_provider(&tx, &provider)?;
        tx.commit()?;
        Ok(GroupOwner {
            group: route,
            epoch: group.epoch().as_u64(),
        })
    }

    pub fn create_reader_key_package(&mut self) -> Result<Vec<u8>, GroupError> {
        self.check_local_group_member()?;
        let (tx, _, device) = self.capability_transaction()?;
        let provider = open_provider(&tx)?;
        let package = KeyPackage::builder()
            .build(
                cipher_suite()?,
                &provider,
                &DeviceSigner(device),
                credential(device.public_key()),
            )
            .map_err(|_| GroupError::Mls)?;
        let bytes = package
            .key_package()
            .tls_serialize_detached()
            .map_err(|_| GroupError::Mls)?;
        check_wire_size(&bytes)?;
        save_provider(&tx, &provider)?;
        tx.commit()?;
        Ok(bytes)
    }

    pub fn add_group_reader(
        &mut self,
        owner: &mut GroupOwner,
        member: ProjectPublicKey,
        package: &[u8],
    ) -> Result<ReaderChange, GroupError> {
        self.check_local_group_member()?;
        self.check_group_project(owner.group)?;
        if !self.authority().is_verified_member(member) {
            return Err(GroupError::UnverifiedMember);
        }
        check_wire_size(package)?;
        let (tx, _, device) = self.capability_transaction()?;
        let provider = open_provider(&tx)?;
        let mut group = load_group(&provider, owner.group)?;
        check_owner(&tx, owner, device, &group)?;
        let validated = KeyPackageIn::tls_deserialize_exact(package)
            .map_err(|_| GroupError::InvalidWire)?
            .validate(provider.crypto(), ProtocolVersion::Mls10)
            .map_err(|_| GroupError::InvalidWire)?;
        if !matches_leaf(validated.leaf_node(), member)
            || validated.ciphersuite() != cipher_suite()?
        {
            return Err(GroupError::UnverifiedMember);
        }
        let inserted = tx.execute(
            "INSERT OR IGNORE INTO group_enrollment VALUES (?1)",
            [blake3::hash(package).as_bytes()],
        )?;
        if inserted != 1 {
            return Err(GroupError::RequestConflict);
        }
        let (commit, welcome, _) = group
            .add_members(&provider, &DeviceSigner(device), &[validated])
            .map_err(|_| GroupError::Mls)?;
        group
            .merge_pending_commit(&provider)
            .map_err(|_| GroupError::Mls)?;
        let change = ReaderChange {
            commit: to_wire(&commit)?,
            welcome: to_wire(&welcome)?,
        };
        save_control(&tx, owner.group, group.epoch().as_u64(), &change.commit)?;
        save_provider(&tx, &provider)?;
        tx.commit()?;
        owner.epoch = group.epoch().as_u64();
        Ok(change)
    }

    pub fn accept_reader_welcome(
        &mut self,
        owner: ProjectPublicKey,
        inbound: &[u8],
    ) -> Result<GroupRef, GroupError> {
        if !self.authority().is_verified_member(owner) {
            return Err(GroupError::UnverifiedMember);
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
        let staged = StagedWelcome::new_from_welcome(&provider, &config, welcome, None)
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
        let group = staged.into_group(&provider).map_err(|_| GroupError::Mls)?;
        let id = group
            .group_id()
            .as_slice()
            .try_into()
            .map_err(|_| GroupError::InvalidWire)?;
        tx.execute(
            "INSERT INTO reader_group VALUES (?1, ?2)",
            params![id, owner.as_bytes()],
        )?;
        save_provider(&tx, &provider)?;
        tx.commit()?;
        Ok(GroupRef { id, project })
    }

    pub fn remove_group_reader(
        &mut self,
        owner: &mut GroupOwner,
        member: ProjectPublicKey,
    ) -> Result<Vec<u8>, GroupError> {
        self.check_local_group_member()?;
        self.check_group_project(owner.group)?;
        if member.project() != owner.group.project {
            return Err(GroupError::WrongProject);
        }
        let (tx, _, device) = self.capability_transaction()?;
        let provider = open_provider(&tx)?;
        let mut group = load_group(&provider, owner.group)?;
        check_owner(&tx, owner, device, &group)?;
        let index = group
            .members()
            .find(|leaf| leaf.signature_key == member.as_bytes())
            .ok_or(GroupError::NotReader)?
            .index;
        let (commit, _, _) = group
            .remove_members(&provider, &DeviceSigner(device), &[index])
            .map_err(|_| GroupError::Mls)?;
        group
            .merge_pending_commit(&provider)
            .map_err(|_| GroupError::Mls)?;
        let wire = to_wire(&commit)?;
        save_control(&tx, owner.group, group.epoch().as_u64(), &wire)?;
        save_provider(&tx, &provider)?;
        tx.commit()?;
        owner.epoch = group.epoch().as_u64();
        Ok(wire)
    }

    pub fn group_commit_for_retry(
        &mut self,
        owner: &GroupOwner,
        epoch: u64,
    ) -> Result<Option<Vec<u8>>, GroupError> {
        self.check_local_group_member()?;
        self.check_group_project(owner.group)?;
        let (tx, _, device) = self.capability_transaction()?;
        let provider = open_provider(&tx)?;
        let group = load_group(&provider, owner.group)?;
        check_owner(&tx, owner, device, &group)?;
        read_control(&tx, owner.group, epoch)
    }

    pub fn accept_reader_commit(
        &mut self,
        route: GroupRef,
        inbound: Vec<u8>,
    ) -> Result<(), GroupError> {
        self.check_group_project(route)?;
        let envelope = WireEnvelope::from_ciphertext(route, RequestKey(0), inbound)?;
        let digest = blake3::hash(envelope.ciphertext());
        let protocol = envelope.protocol()?;
        let (tx, authority, _) = self.capability_transaction()?;
        let seen: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM group_applied_control WHERE group_id=?1 AND message=?2)",
            params![route.id, digest.as_bytes()],
            |row| row.get(0),
        )?;
        if seen {
            return Ok(());
        }
        let provider = open_provider(&tx)?;
        let mut group = load_group(&provider, route)?;
        let processed = group
            .process_message(&provider, protocol)
            .map_err(|_| GroupError::InvalidWire)?;
        let Sender::Member(index) = processed.sender() else {
            return Err(GroupError::WrongOwner);
        };
        let sender = group
            .members()
            .find(|member| member.index == *index)
            .ok_or(GroupError::WrongOwner)?;
        require_owner(&tx, route, &sender.signature_key)?;
        let sender_key = sender
            .signature_key
            .try_into()
            .map_err(|_| GroupError::WrongOwner)?;
        if !authority.is_verified_member(ProjectPublicKey::from_stored_bytes(
            route.project,
            sender_key,
        )) {
            return Err(GroupError::WrongOwner);
        }
        let ProcessedMessageContent::StagedCommitMessage(commit) = processed.into_content() else {
            return Err(GroupError::InvalidWire);
        };
        group
            .merge_staged_commit(&provider, *commit)
            .map_err(|_| GroupError::InvalidWire)?;
        tx.execute(
            "INSERT INTO group_applied_control VALUES (?1, ?2)",
            params![route.id, digest.as_bytes()],
        )?;
        save_provider(&tx, &provider)?;
        tx.commit()?;
        Ok(())
    }

    fn check_group_project(&self, route: GroupRef) -> Result<(), GroupError> {
        if self.project() != route.project {
            return Err(GroupError::WrongProject);
        }
        Ok(())
    }
}

fn check_owner(
    db: &Connection,
    owner: &GroupOwner,
    key: &ProjectDeviceKey,
    group: &MlsGroup,
) -> Result<(), GroupError> {
    check_reader(group, key)?;
    require_owner(db, owner.group, key.public_key().as_bytes())?;
    if owner.epoch != group.epoch().as_u64() {
        return Err(GroupError::StaleCheckpoint);
    }
    Ok(())
}
