// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use aws_lc_rs::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use aws_lc_rs::rand;
use rusqlite::{OptionalExtension, params};
use zeroize::Zeroizing;

use crate::identity::ProjectId;
use crate::publication::RequestKey;

use super::GroupError;

pub const MAX_ATTACHMENT_BYTES: usize = 128 * 1024;
const MAX_NAME_BYTES: usize = 255;
const AUTH_TAG_BYTES: usize = 16;
const ATTACHMENT_DOMAIN: &[u8] = b"kasanagi:page-attachment:v1\0";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttachmentInfo {
    pub name: String,
    pub size: usize,
}

impl AttachmentInfo {
    pub(super) fn encoded_len(&self) -> usize {
        const HEADER_AND_TAG_BYTES: usize = 16 + 32 + 12 + size_of::<u16>() + AUTH_TAG_BYTES;
        HEADER_AND_TAG_BYTES
            .saturating_add(self.name.len())
            .saturating_add(self.size)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct AttachmentContext {
    pub project: ProjectId,
    pub request: RequestKey,
}

pub(crate) struct Attachment {
    pub info: AttachmentInfo,
    id: [u8; 16],
    key: Zeroizing<[u8; 32]>,
    nonce: [u8; 12],
    ciphertext: Vec<u8>,
}

impl Attachment {
    pub(crate) fn seal(
        context: AttachmentContext,
        name: &str,
        bytes: &[u8],
    ) -> Result<Self, GroupError> {
        if !valid_name(name) || bytes.len() > MAX_ATTACHMENT_BYTES {
            return Err(GroupError::InvalidAttachment);
        }
        let mut id = [0; 16];
        let mut key = Zeroizing::new([0; 32]);
        let mut nonce = [0; 12];
        rand::fill(&mut id).map_err(|_| GroupError::Mls)?;
        rand::fill(key.as_mut()).map_err(|_| GroupError::Mls)?;
        rand::fill(&mut nonce).map_err(|_| GroupError::Mls)?;
        let info = AttachmentInfo {
            name: name.to_owned(),
            size: bytes.len(),
        };
        let mut ciphertext = bytes.to_vec();
        cipher(&key)?
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(aad(context, &id, &info)?),
                &mut ciphertext,
            )
            .map_err(|_| GroupError::Mls)?;
        Ok(Self {
            info,
            id,
            key,
            nonce,
            ciphertext,
        })
    }

    pub(crate) fn encode(&self) -> Result<Vec<u8>, GroupError> {
        let name_size =
            u16::try_from(self.info.name.len()).map_err(|_| GroupError::InvalidAttachment)?;
        Ok([
            self.id.as_slice(),
            self.key.as_slice(),
            &self.nonce,
            &name_size.to_be_bytes(),
            self.info.name.as_bytes(),
            &self.ciphertext,
        ]
        .concat())
    }

    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, GroupError> {
        let (id, bytes) = take::<16>(bytes)?;
        let (key, bytes) = take::<32>(bytes)?;
        let (nonce, bytes) = take::<12>(bytes)?;
        let (name_size, bytes) = take::<2>(bytes)?;
        let (name, ciphertext) = bytes
            .split_at_checked(usize::from(u16::from_be_bytes(*name_size)))
            .ok_or(GroupError::InvalidAttachment)?;
        let name = std::str::from_utf8(name).map_err(|_| GroupError::InvalidAttachment)?;
        let size = ciphertext
            .len()
            .checked_sub(AUTH_TAG_BYTES)
            .ok_or(GroupError::InvalidAttachment)?;
        if !valid_name(name) || size > MAX_ATTACHMENT_BYTES {
            return Err(GroupError::InvalidAttachment);
        }
        Ok(Self {
            info: AttachmentInfo {
                name: name.to_owned(),
                size,
            },
            id: *id,
            key: Zeroizing::new(*key),
            nonce: *nonce,
            ciphertext: ciphertext.to_vec(),
        })
    }

    pub(crate) fn open(&self, context: AttachmentContext) -> Result<Vec<u8>, GroupError> {
        let mut bytes = self.ciphertext.clone();
        let length = cipher(&self.key)?
            .open_in_place(
                Nonce::assume_unique_for_key(self.nonce),
                Aad::from(aad(context, &self.id, &self.info)?),
                &mut bytes,
            )
            .map_err(|_| GroupError::InvalidAttachment)?
            .len();
        bytes.truncate(length);
        Ok(bytes)
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME_BYTES
        && name != "."
        && name != ".."
        && !name
            .chars()
            .any(|c| c.is_control() || c == '/' || c == '\\' || c == ':')
}

fn cipher(bytes: &[u8; 32]) -> Result<LessSafeKey, GroupError> {
    Ok(LessSafeKey::new(
        UnboundKey::new(&AES_256_GCM, bytes).map_err(|_| GroupError::Mls)?,
    ))
}

fn aad(
    context: AttachmentContext,
    id: &[u8; 16],
    info: &AttachmentInfo,
) -> Result<Vec<u8>, GroupError> {
    let size = u32::try_from(info.size).map_err(|_| GroupError::InvalidAttachment)?;
    Ok([
        ATTACHMENT_DOMAIN,
        context.project.as_bytes(),
        &context.request.0.to_be_bytes(),
        id,
        &size.to_be_bytes(),
        info.name.as_bytes(),
    ]
    .concat())
}

fn take<const N: usize>(bytes: &[u8]) -> Result<(&[u8; N], &[u8]), GroupError> {
    bytes
        .split_first_chunk::<N>()
        .ok_or(GroupError::InvalidAttachment)
}

pub(crate) fn ensure_table(db: &rusqlite::Connection) -> rusqlite::Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS draft_attachment (
        draft_id BLOB PRIMARY KEY NOT NULL REFERENCES drafts(id) ON DELETE CASCADE,
        payload BLOB NOT NULL
    ) STRICT",
    )
}

pub(crate) fn read_attachment(
    db: &rusqlite::Connection,
    request: RequestKey,
) -> Result<Option<Attachment>, GroupError> {
    let exists: bool = db.query_row("SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type='table' AND name='draft_attachment')", [], |row| row.get(0))?;
    if !exists {
        return Ok(None);
    }
    let payload: Option<Vec<u8>> = db
        .query_row(
            "SELECT payload FROM draft_attachment WHERE draft_id=?1",
            [request.0.to_be_bytes()],
            |row| row.get(0),
        )
        .optional()?;
    payload
        .map(Zeroizing::new)
        .map(|bytes| Attachment::decode(&bytes))
        .transpose()
}

impl crate::project_store::ProjectStore {
    pub fn download_page_attachment(
        &mut self,
        page: crate::project_store::PageRef,
        author: crate::identity::ProjectPublicKey,
        request: RequestKey,
        freshness: &mut super::GroupFreshness,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, GroupError> {
        let route = self.group_for_page(page)?.ok_or(GroupError::Held)?;
        if author.project() != route.project {
            return Err(GroupError::WrongProject);
        }
        let (tx, authority, device) = self.capability_transaction()?;
        super::notes::check_witness(authority, freshness)?;
        let provider = super::storage::open_provider(&tx)?;
        let group = super::load_group(&provider, route)?;
        let state = super::storage::GroupState {
            route,
            group: &group,
        };
        super::notes::check_group_page(&tx, authority, state, page.page_id())?;
        super::checkpoint::require_current(state, device, freshness)?;
        let payload: Option<Vec<u8>> = tx.query_row(
            "SELECT n.body FROM group_inbox_pages p JOIN group_inbox n USING (group_id, author, request)
             WHERE p.page=?1 AND p.group_id=?2 AND p.author=?3 AND p.request=?4",
            params![page.page_id().0.to_be_bytes(), route.id, author.as_bytes(), request.0.to_be_bytes()],
            |row| row.get(0),
        ).optional()?;
        let Some(payload) = payload.map(Zeroizing::new) else {
            return Ok(None);
        };
        let (_, file) = super::note_wire::decode_note(route.project, author, request, &payload)?;
        file.map(|file| {
            file.open(AttachmentContext {
                project: route.project,
                request,
            })
            .map(Zeroizing::new)
        })
        .transpose()
    }
}
