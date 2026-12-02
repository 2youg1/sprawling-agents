// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use rusqlite::{Connection, OptionalExtension, params};

use crate::publication::{NoteAnchor, RequestKey};

use super::attachment::next_draft_revision;
use super::{DraftId, ProjectStore, StoreError};

pub(crate) const MAX_ORIGINAL_PASSAGE_BYTES: usize = 48 * 1024;
const TABLE: &str = "CREATE TABLE IF NOT EXISTS draft_passage (
    draft_id BLOB PRIMARY KEY NOT NULL REFERENCES drafts(id) ON DELETE CASCADE,
    page_id BLOB NOT NULL, page_version BLOB NOT NULL, paragraph_id BLOB NOT NULL,
    paragraph_version BLOB NOT NULL,
    FOREIGN KEY(page_id, paragraph_id, paragraph_version) REFERENCES paragraphs(page_id, id, revision)
) STRICT";

impl ProjectStore {
    pub fn draft_passage(&self, id: DraftId) -> Result<bool, StoreError> {
        let draft = self.load_draft(id)?;
        Ok(read_passage(self.cache_connection()?, RequestKey(id.id), draft.anchor)?.is_some())
    }

    pub fn set_draft_passage(&mut self, id: DraftId, include: bool) -> Result<(), StoreError> {
        let draft = self.load_draft(id)?;
        let revision = next_draft_revision(&draft)?;
        let anchor = draft.anchor;
        if include {
            let source = self.get_paragraph(anchor)?;
            if source.body.is_empty() || source.body.len() > MAX_ORIGINAL_PASSAGE_BYTES {
                return Err(StoreError::InvalidPassage);
            }
        }
        let tx = self.transaction()?;
        tx.execute_batch(TABLE)?;
        let changed = if include {
            tx.execute(
                "INSERT INTO draft_passage VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(draft_id) DO UPDATE SET page_id=excluded.page_id,
                   page_version=excluded.page_version, paragraph_id=excluded.paragraph_id,
                   paragraph_version=excluded.paragraph_version
                 WHERE (page_id, page_version, paragraph_id, paragraph_version) <>
                   (excluded.page_id, excluded.page_version, excluded.paragraph_id, excluded.paragraph_version)",
                params![id.id.to_be_bytes(), anchor.page.0.to_be_bytes(), anchor.page_version.as_stored().to_be_bytes(),
                    anchor.paragraph.0.to_be_bytes(), anchor.paragraph_version.0.to_be_bytes()],
            )?
        } else {
            clear_draft_passage(&tx, id)?
        };
        if changed == 0 {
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

pub(crate) fn read_passage(
    db: &Connection,
    request: RequestKey,
    anchor: NoteAnchor,
) -> Result<Option<String>, StoreError> {
    if !passage_table_exists(db)? {
        return Ok(None);
    }
    Ok(db
        .query_row(
            "SELECT p.body FROM draft_passage AS s JOIN paragraphs AS p
           ON p.page_id=s.page_id AND p.id=s.paragraph_id AND p.revision=s.paragraph_version
         WHERE s.draft_id=?1 AND s.page_id=?2 AND s.page_version=?3
           AND s.paragraph_id=?4 AND s.paragraph_version=?5",
            params![
                request.0.to_be_bytes(),
                anchor.page.0.to_be_bytes(),
                anchor.page_version.as_stored().to_be_bytes(),
                anchor.paragraph.0.to_be_bytes(),
                anchor.paragraph_version.0.to_be_bytes()
            ],
            |row| row.get(0),
        )
        .optional()?)
}

pub(super) fn clear_draft_passage(db: &Connection, id: DraftId) -> Result<usize, StoreError> {
    if !passage_table_exists(db)? {
        return Ok(0);
    }
    Ok(db.execute(
        "DELETE FROM draft_passage WHERE draft_id=?1",
        [id.id.to_be_bytes()],
    )?)
}

fn passage_table_exists(db: &Connection) -> Result<bool, StoreError> {
    Ok(db.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type='table' AND name='draft_passage')",
        [],
        |row| row.get(0),
    )?)
}
