// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use crate::identity::{ProjectId, ProjectPublicKey};
use crate::project_store::{MAX_ORIGINAL_PASSAGE_BYTES, StoreError};
use crate::publication::{
    NoteAnchor, PageId, PageVersion, ParagraphId, ParagraphVersion, RequestKey,
};

use super::attachment::{Attachment, AttachmentInfo};
use super::{GroupError, MAX_WIRE_BYTES, PRIVATE_MESSAGE_PADDING};

const NOTE_VERSION: u8 = 1;
const ATTACHED_NOTE_VERSION: u8 = 2;
const PASSAGE_NOTE_VERSION: u8 = 3;
const NOTE_METADATA_BYTES: usize = 2 + 2 * size_of::<u128>() + 2 * size_of::<u64>();
pub(crate) const MAX_NOTE_BODY_BYTES: usize = 64 * 1024 - NOTE_METADATA_BYTES;
const MLS_FRAMING_BUDGET: usize = 256;
const MAX_NOTE_PAYLOAD_BYTES: usize = MAX_WIRE_BYTES - PRIVATE_MESSAGE_PADDING - MLS_FRAMING_BUDGET;

#[derive(Debug, Eq, PartialEq)]
pub struct GroupNote {
    pub author: ProjectPublicKey,
    pub request: RequestKey,
    pub anchor: NoteAnchor,
    pub body: String,
    pub agent_assisted: bool,
    pub attachment: Option<AttachmentInfo>,
    pub original_passage: Option<String>,
}

pub(crate) struct NoteLayout {
    version: u8,
    payload_bytes: usize,
}

pub(crate) fn check_note_layout(
    body: &str,
    passage: Option<&str>,
    attachment: Option<&AttachmentInfo>,
) -> Result<NoteLayout, StoreError> {
    if body.is_empty() || body.len() > MAX_NOTE_BODY_BYTES {
        return Err(StoreError::InvalidNoteBody);
    }
    if passage.is_some_and(|text| text.is_empty() || text.len() > MAX_ORIGINAL_PASSAGE_BYTES) {
        return Err(StoreError::InvalidPassage);
    }
    let version = if passage.is_some() {
        PASSAGE_NOTE_VERSION
    } else if attachment.is_some() {
        ATTACHED_NOTE_VERSION
    } else {
        NOTE_VERSION
    };
    let mut payload_bytes = NOTE_METADATA_BYTES.saturating_add(body.len());
    if version != NOTE_VERSION {
        payload_bytes = payload_bytes.saturating_add(size_of::<u32>());
    }
    if let Some(text) = passage {
        payload_bytes = payload_bytes
            .saturating_add(size_of::<u32>())
            .saturating_add(text.len());
    }
    if let Some(file) = attachment {
        payload_bytes = payload_bytes.saturating_add(file.encoded_len());
    }
    if payload_bytes > MAX_NOTE_PAYLOAD_BYTES {
        return Err(StoreError::NotePayloadTooLarge);
    }
    Ok(NoteLayout {
        version,
        payload_bytes,
    })
}

pub(super) fn encode_note(
    note: &GroupNote,
    file: Option<&Attachment>,
) -> Result<Vec<u8>, GroupError> {
    let layout = check_note_layout(
        &note.body,
        note.original_passage.as_deref(),
        file.map(|attachment| &attachment.info),
    )
    .map_err(|_| GroupError::InvalidWire)?;
    let mut payload = Vec::with_capacity(layout.payload_bytes);
    payload.extend_from_slice(&[layout.version, u8::from(note.agent_assisted)]);
    payload.extend_from_slice(&note.anchor.page.0.to_be_bytes());
    payload.extend_from_slice(&note.anchor.page_version.as_stored().to_be_bytes());
    payload.extend_from_slice(&note.anchor.paragraph.0.to_be_bytes());
    payload.extend_from_slice(&note.anchor.paragraph_version.0.to_be_bytes());
    if layout.version == NOTE_VERSION {
        payload.extend_from_slice(note.body.as_bytes());
    } else {
        append_text(&mut payload, &note.body)?;
    }
    if let Some(passage) = &note.original_passage {
        append_text(&mut payload, passage)?;
    }
    if let Some(file) = file {
        payload.extend(file.encode()?);
    }
    Ok(payload)
}

pub(super) fn decode_note(
    project: ProjectId,
    author: ProjectPublicKey,
    request: RequestKey,
    payload: &[u8],
) -> Result<(GroupNote, Option<Attachment>), GroupError> {
    if payload.len() > MAX_NOTE_PAYLOAD_BYTES {
        return Err(GroupError::InvalidWire);
    }
    let (version, payload) = payload.split_first().ok_or(GroupError::InvalidWire)?;
    let (origin, payload) = payload.split_first().ok_or(GroupError::InvalidWire)?;
    let agent_assisted = match origin {
        0 => false,
        1 => true,
        _ => return Err(GroupError::InvalidWire),
    };
    let (page, rest) = payload
        .split_first_chunk::<16>()
        .ok_or(GroupError::InvalidWire)?;
    let (page_version, rest) = rest
        .split_first_chunk::<8>()
        .ok_or(GroupError::InvalidWire)?;
    let (paragraph, rest) = rest
        .split_first_chunk::<16>()
        .ok_or(GroupError::InvalidWire)?;
    let (paragraph_version, remaining) = rest
        .split_first_chunk::<8>()
        .ok_or(GroupError::InvalidWire)?;
    let NoteFields {
        body,
        passage,
        file,
    } = split_note_fields(*version, remaining)?;
    let body = std::str::from_utf8(body).map_err(|_| GroupError::InvalidWire)?;
    check_note_layout(
        body,
        passage.as_deref(),
        file.as_ref().map(|attachment| &attachment.info),
    )
    .map_err(|_| GroupError::InvalidWire)?;
    Ok((
        GroupNote {
            author,
            request,
            anchor: NoteAnchor {
                project,
                page: PageId(u128::from_be_bytes(*page)),
                page_version: PageVersion::from_stored(u64::from_be_bytes(*page_version)),
                paragraph: ParagraphId(u128::from_be_bytes(*paragraph)),
                paragraph_version: ParagraphVersion(u64::from_be_bytes(*paragraph_version)),
            },
            body: body.to_owned(),
            agent_assisted,
            attachment: file.as_ref().map(|attachment| attachment.info.clone()),
            original_passage: passage,
        },
        file,
    ))
}

struct NoteFields<'note> {
    body: &'note [u8],
    passage: Option<String>,
    file: Option<Attachment>,
}

fn split_note_fields(version: u8, bytes: &[u8]) -> Result<NoteFields<'_>, GroupError> {
    let (body, passage, file) = match version {
        NOTE_VERSION => (bytes, None, None),
        ATTACHED_NOTE_VERSION => {
            let (body, file) = split_sized(bytes)?;
            (body, None, Some(Attachment::decode(file)?))
        }
        PASSAGE_NOTE_VERSION => {
            let (body, remaining) = split_sized(bytes)?;
            let (passage, file) = split_sized(remaining)?;
            let passage = std::str::from_utf8(passage).map_err(|_| GroupError::InvalidWire)?;
            let file = (!file.is_empty())
                .then(|| Attachment::decode(file))
                .transpose()?;
            (body, Some(passage.to_owned()), file)
        }
        _ => return Err(GroupError::InvalidWire),
    };
    Ok(NoteFields {
        body,
        passage,
        file,
    })
}

fn split_sized(bytes: &[u8]) -> Result<(&[u8], &[u8]), GroupError> {
    let (size, rest) = bytes
        .split_first_chunk::<4>()
        .ok_or(GroupError::InvalidWire)?;
    let size = usize::try_from(u32::from_be_bytes(*size)).map_err(|_| GroupError::InvalidWire)?;
    rest.split_at_checked(size).ok_or(GroupError::InvalidWire)
}

fn append_text(bytes: &mut Vec<u8>, text: &str) -> Result<(), GroupError> {
    let length = u32::try_from(text.len()).map_err(|_| GroupError::InvalidWire)?;
    bytes.extend_from_slice(&length.to_be_bytes());
    bytes.extend_from_slice(text.as_bytes());
    Ok(())
}
