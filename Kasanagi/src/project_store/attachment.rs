// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use rusqlite::{Connection, params};

use crate::group::AttachmentInfo;
use crate::group::attachment::{Attachment, AttachmentContext, ensure_table, read_attachment};
use crate::publication::RequestKey;

use super::{Draft, DraftId, ProjectStore, StoreError};

impl ProjectStore {
    pub fn draft_file(&self, id: DraftId) -> Result<Option<AttachmentInfo>, StoreError> {
        self.load_draft(id)?;
        read_attachment_info(self.cache_connection()?, RequestKey(id.id))
    }

    pub fn attach_draft_file(
        &mut self,
        id: DraftId,
        name: &str,
        bytes: &[u8],
    ) -> Result<AttachmentInfo, StoreError> {
        let draft = self.load_draft(id)?;
        let revision = next_draft_revision(&draft)?;
        let sealed = Attachment::seal(
            AttachmentContext {
                project: id.project,
                request: RequestKey(id.id),
            },
            name,
            bytes,
        )
        .map_err(|_| StoreError::InvalidAttachment)?;
        let encoded = sealed.encode().map_err(|_| StoreError::InvalidAttachment)?;
        let tx = self.transaction()?;
        ensure_table(&tx)?;
        if tx.execute(
            "UPDATE drafts SET revision=?1 WHERE id=?2 AND revision=?3 AND published=0",
            params![revision, id.id.to_be_bytes(), draft.revision.to_be_bytes()],
        )? != 1
        {
            return Err(StoreError::DraftChanged);
        }
        tx.execute("INSERT INTO draft_attachment VALUES (?1,?2) ON CONFLICT(draft_id) DO UPDATE SET payload=excluded.payload",
            params![id.id.to_be_bytes(), encoded])?;
        tx.commit()?;
        Ok(sealed.info)
    }

    pub fn remove_draft_file(&mut self, id: DraftId) -> Result<(), StoreError> {
        let draft = self.load_draft(id)?;
        let revision = next_draft_revision(&draft)?;
        let tx = self.transaction()?;
        ensure_table(&tx)?;
        if tx.execute(
            "DELETE FROM draft_attachment WHERE draft_id=?1",
            [id.id.to_be_bytes()],
        )? == 0
        {
            return Ok(());
        }
        if tx.execute(
            "UPDATE drafts SET revision=?1 WHERE id=?2 AND revision=?3 AND published=0",
            params![revision, id.id.to_be_bytes(), draft.revision.to_be_bytes()],
        )? != 1
        {
            return Err(StoreError::DraftChanged);
        }
        tx.commit()?;
        Ok(())
    }
}

pub(super) fn read_attachment_info(
    db: &Connection,
    request: RequestKey,
) -> Result<Option<AttachmentInfo>, StoreError> {
    Ok(read_attachment(db, request)
        .map_err(|_| StoreError::InvalidAttachment)?
        .map(|file| file.info))
}

pub(super) fn next_draft_revision(draft: &Draft) -> Result<[u8; 8], StoreError> {
    if draft.published {
        return Err(StoreError::AlreadyPublished);
    }
    Ok(draft
        .revision
        .checked_add(1)
        .ok_or(StoreError::RevisionExhausted)?
        .to_be_bytes())
}
