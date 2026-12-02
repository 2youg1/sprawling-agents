// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use crate::identity::{ProjectId, ProjectPublicKey};
use crate::project_store::MAX_ORIGINAL_PASSAGE_BYTES;
use crate::publication::{
    NoteAnchor, PageId, PageVersion, ParagraphId, ParagraphVersion, RequestKey,
};

use super::attachment::{Attachment, AttachmentInfo};
use super::{GroupError, MAX_WIRE_BYTES};

const NOTE_VERSION: u8 = 1;
const ATTACHED_NOTE_VERSION: u8 = 2;
const PASSAGE_NOTE_VERSION: u8 = 3;
const NOTE_METADATA_BYTES: usize = 50;
const MAX_NOTE_BYTES: usize = 64 * 1024;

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

pub(super) fn encode_note(
    note: &GroupNote,
    file: Option<&Attachment>,
) -> Result<Vec<u8>, GroupError> {
    validate_body(&note.body)?;
    let version = if note.original_passage.is_some() {
        PASSAGE_NOTE_VERSION
    } else if file.is_some() {
        ATTACHED_NOTE_VERSION
    } else {
        NOTE_VERSION
    };
    let header: &[u8] = &[version, u8::from(note.agent_assisted)];
    let mut payload = [
        header,
        &note.anchor.page.0.to_be_bytes(),
        &note.anchor.page_version.as_stored().to_be_bytes(),
        &note.anchor.paragraph.0.to_be_bytes(),
        &note.anchor.paragraph_version.0.to_be_bytes(),
    ]
    .concat();
    if version == NOTE_VERSION {
        payload.extend_from_slice(note.body.as_bytes());
    } else {
        append_text(&mut payload, &note.body)?;
    }
    if let Some(passage) = &note.original_passage {
        validate_passage(passage)?;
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
    if payload.len() > MAX_WIRE_BYTES {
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
    validate_body(body)?;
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
            validate_passage(passage)?;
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

fn validate_passage(passage: &str) -> Result<(), GroupError> {
    if passage.is_empty() || passage.len() > MAX_ORIGINAL_PASSAGE_BYTES {
        return Err(GroupError::InvalidWire);
    }
    Ok(())
}

fn validate_body(body: &str) -> Result<(), GroupError> {
    if body.is_empty() || body.len().saturating_add(NOTE_METADATA_BYTES) > MAX_NOTE_BYTES {
        return Err(GroupError::InvalidWire);
    }
    Ok(())
}
