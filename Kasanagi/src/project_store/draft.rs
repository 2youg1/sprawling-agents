// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;

use rusqlite::{Connection, Row, params};

use super::attachment::read_attachment_info;
use super::database::{fixed, id, random_id, version};
use super::{
    Draft, DraftId, DraftOrigin, Note, PageRef, PendingPublication, ProjectStore, StoreError,
};
use crate::group::{AttachmentInfo, check_note_layout};
use crate::identity::{ProjectId, ProjectPublicKey};
use crate::publication::{
    NoteAnchor, PageId, PageVersion, ParagraphId, ParagraphVersion, PolicyVersion,
    PublicationAuthority, PublicationError, PublicationOutcome, PublicationRequest,
    PublicationTime, RequestKey,
};

pub struct DraftPreview {
    draft: Draft,
    readers: BTreeSet<ProjectPublicKey>,
    policy: PolicyVersion,
    expires_at: PublicationTime,
    instance: [u8; 32],
    attachment: Option<AttachmentInfo>,
    original_passage: Option<String>,
}

impl DraftPreview {
    #[must_use]
    pub fn original_passage(&self) -> Option<&str> {
        self.original_passage.as_deref()
    }

    #[must_use]
    pub fn attachment(&self) -> Option<&AttachmentInfo> {
        self.attachment.as_ref()
    }

    #[must_use]
    pub fn draft(&self) -> &Draft {
        &self.draft
    }

    #[must_use]
    pub fn readers(&self) -> &BTreeSet<ProjectPublicKey> {
        &self.readers
    }

    #[must_use]
    pub fn expires_at(&self) -> PublicationTime {
        self.expires_at
    }
}

impl ProjectStore {
    pub fn create_draft(&mut self, anchor: NoteAnchor, body: &str) -> Result<Draft, StoreError> {
        self.check_anchor(anchor)?;
        let id = DraftId {
            project: anchor.project,
            id: random_id()?,
        };
        let draft = Draft {
            id,
            anchor,
            body: body.into(),
            published: false,
            origin: DraftOrigin::Person,
            revision: 1,
            agent_receipt: None,
        };
        self.conn.execute(
            "INSERT INTO drafts (id, page_id, paragraph_id, page_version, paragraph_version,
                                  body, revision) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id.id.to_be_bytes(),
                anchor.page.0.to_be_bytes(),
                anchor.paragraph.0.to_be_bytes(),
                anchor.page_version.as_stored().to_be_bytes(),
                anchor.paragraph_version.0.to_be_bytes(),
                &draft.body,
                draft.revision.to_be_bytes(),
            ],
        )?;
        Ok(draft)
    }

    pub fn load_draft(&self, requested: DraftId) -> Result<Draft, StoreError> {
        self.check_project(requested.project)?;
        let draft = read_draft(&self.conn, requested)?;
        self.check_page(PageRef::from_ids(draft.anchor.project, draft.anchor.page))?;
        Ok(draft)
    }

    pub fn list_drafts(&self, anchor: NoteAnchor) -> Result<Vec<Draft>, StoreError> {
        self.check_page(PageRef::from_ids(anchor.project, anchor.page))?;
        let mut query = self.conn.prepare(
            "SELECT id, page_id, paragraph_id, page_version, paragraph_version,
                    body, revision, published, agent_origin
             FROM drafts WHERE page_id = ?1 AND paragraph_id = ?2 ORDER BY id",
        )?;
        let rows = query.query_map(
            params![
                anchor.page.0.to_be_bytes(),
                anchor.paragraph.0.to_be_bytes()
            ],
            |row| decode_draft(row, anchor.project),
        )?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn update_draft(&mut self, id: DraftId, body: &str) -> Result<Draft, StoreError> {
        let draft = self.load_draft(id)?;
        let anchor = draft.anchor;
        self.write_draft(draft, anchor, body)
    }

    pub fn reanchor_draft(&mut self, id: DraftId, anchor: NoteAnchor) -> Result<Draft, StoreError> {
        self.check_anchor(anchor)?;
        let draft = self.load_draft(id)?;
        let body = draft.body.clone();
        self.write_draft(draft, anchor, &body)
    }

    pub fn preview_draft(
        &self,
        id: DraftId,
        now: PublicationTime,
        expires_at: PublicationTime,
    ) -> Result<DraftPreview, StoreError> {
        let draft = self.load_draft(id)?;
        check_editable(&draft)?;
        let preview = self
            .authority
            .preview(&self.device, request(&draft, expires_at), now)?;
        let readers = preview.readers().clone();
        check_origin(&self.conn, &self.authority, &draft)?;
        let policy = preview.policy_version();
        let (attachment, original_passage) = checked_payload(self.cache_connection()?, &draft)?;
        Ok(DraftPreview {
            draft,
            readers,
            policy,
            expires_at,
            instance: self.instance,
            attachment,
            original_passage,
        })
    }

    pub fn confirm_publish(
        &mut self,
        preview: &DraftPreview,
        now: PublicationTime,
    ) -> Result<PendingPublication, StoreError> {
        self.check_project(preview.draft.id.project)?;
        let instance = self.check_review_session(preview.instance)?;
        self.change(|db, authority, device| {
            let draft = read_draft(db, preview.draft.id)?;
            check_editable(&draft)?;
            if draft.revision != preview.draft.revision {
                return Err(StoreError::DraftChanged);
            }
            let checked = authority.preview(device, request(&draft, preview.expires_at), now)?;
            if checked.readers() != &preview.readers {
                return Err(PublicationError::AudienceChanged.into());
            }
            if checked.policy_version() != preview.policy {
                return Err(PublicationError::StalePolicy.into());
            }
            check_origin(db, authority, &draft)?;
            checked_payload(db, &draft)?;
            let intent = authority.confirm(device, checked, now)?;
            Ok(PendingPublication {
                draft: draft.id,
                revision: draft.revision,
                intent,
                readers: preview.readers.clone(),
                instance,
            })
        })
    }

    pub fn cancel_publish(&mut self, confirmed: &PendingPublication) -> Result<(), StoreError> {
        self.check_project(confirmed.draft.project)?;
        self.check_review_session(confirmed.instance)?;
        self.change(|_, authority, device| Ok(authority.cancel(device, &confirmed.intent)?))
    }

    pub fn publish(
        &mut self,
        confirmed: &PendingPublication,
        now: PublicationTime,
    ) -> Result<PublicationOutcome, StoreError> {
        self.check_project(confirmed.draft.project)?;
        self.check_review_session(confirmed.instance)?;
        self.change(|db, authority, device| {
            let draft = read_draft(db, confirmed.draft)?;
            if draft.revision != confirmed.revision {
                return Err(StoreError::DraftChanged);
            }
            let result = authority.consume(device, &confirmed.intent, &draft.body, now)?;
            if matches!(result, PublicationOutcome::Recorded(_)) {
                check_origin(db, authority, &draft)?;
                checked_payload(db, &draft)?;
                record_note(db, &draft, device.public_key(), confirmed)?;
            }
            Ok(result)
        })
    }

    pub fn list_notes(&self, anchor: NoteAnchor) -> Result<Vec<Note>, StoreError> {
        self.check_page(PageRef::from_ids(anchor.project, anchor.page))?;
        let mut query = self.conn.prepare(
            "SELECT n.id, n.page_id, n.paragraph_id, n.page_version, n.paragraph_version,
                    n.author, n.body, n.agent_origin IS NOT NULL
             FROM notes AS n JOIN note_readers AS r ON r.note_id = n.id
             WHERE n.page_id = ?1 AND n.paragraph_id = ?2 AND r.reader = ?3
             ORDER BY n.id",
        )?;
        let rows = query.query_map(
            params![
                anchor.page.0.to_be_bytes(),
                anchor.paragraph.0.to_be_bytes(),
                self.device().as_bytes()
            ],
            |row| {
                Ok(Note {
                    id: DraftId {
                        project: anchor.project,
                        id: id(row, 0)?,
                    },
                    anchor: decode_anchor(row, anchor.project)?,
                    author: ProjectPublicKey::from_stored_bytes(anchor.project, fixed(row, 5)?),
                    body: row.get(6)?,
                    origin: origin(row.get(7)?),
                })
            },
        )?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn write_draft(
        &mut self,
        mut draft: Draft,
        anchor: NoteAnchor,
        body: &str,
    ) -> Result<Draft, StoreError> {
        check_editable(&draft)?;
        if draft.anchor == anchor && draft.body == body {
            return Ok(draft);
        }
        draft.revision = draft
            .revision
            .checked_add(1)
            .ok_or(StoreError::RevisionExhausted)?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "UPDATE drafts SET page_id = ?1, paragraph_id = ?2, page_version = ?3,
             paragraph_version = ?4, body = ?5, revision = ?6 WHERE id = ?7 AND published = 0",
            params![
                anchor.page.0.to_be_bytes(),
                anchor.paragraph.0.to_be_bytes(),
                anchor.page_version.as_stored().to_be_bytes(),
                anchor.paragraph_version.0.to_be_bytes(),
                body,
                draft.revision.to_be_bytes(),
                draft.id.id.to_be_bytes(),
            ],
        )?;
        if draft.anchor != anchor {
            super::passage::clear_draft_passage(&tx, draft.id)?;
        }
        tx.commit()?;
        draft.anchor = anchor;
        draft.body = body.into();
        Ok(draft)
    }

    fn check_review_session(&self, instance: [u8; 32]) -> Result<[u8; 32], StoreError> {
        self.require_current_authority()?;
        if self.instance != instance {
            return Err(StoreError::ReviewRequired);
        }
        Ok(self.instance)
    }
}

fn check_editable(draft: &Draft) -> Result<(), StoreError> {
    if draft.published {
        return Err(StoreError::AlreadyPublished);
    }
    Ok(())
}

fn request(draft: &Draft, expires_at: PublicationTime) -> PublicationRequest<'_> {
    PublicationRequest {
        anchor: draft.anchor,
        body: &draft.body,
        key: RequestKey(draft.id.id),
        expires_at,
    }
}

fn check_origin(
    db: &Connection,
    authority: &PublicationAuthority,
    draft: &Draft,
) -> Result<(), StoreError> {
    if let Some(receipt) = draft.agent_receipt {
        crate::capability::check_linked_draft(db, authority, receipt, draft.anchor)
            .map_err(|_| StoreError::AgentOriginUnavailable)?;
    }
    Ok(())
}

fn checked_payload(
    db: &Connection,
    draft: &Draft,
) -> Result<(Option<AttachmentInfo>, Option<String>), StoreError> {
    let request = RequestKey(draft.id.id);
    let attachment = read_attachment_info(db, request)?;
    let passage = super::read_passage(db, request, draft.anchor)?;
    check_note_layout(&draft.body, passage.as_deref(), attachment.as_ref())?;
    Ok((attachment, passage))
}

fn read_draft(db: &Connection, requested: DraftId) -> Result<Draft, StoreError> {
    let draft = db.query_row(
        "SELECT id, page_id, paragraph_id, page_version, paragraph_version,
                body, revision, published, agent_origin
         FROM drafts WHERE id = ?1",
        [requested.id.to_be_bytes()],
        |row| decode_draft(row, requested.project),
    )?;
    Ok(draft)
}

fn decode_draft(row: &Row<'_>, project: ProjectId) -> rusqlite::Result<Draft> {
    let agent_receipt = row
        .get_ref(8)?
        .as_blob_or_null()?
        .map(|bytes| {
            bytes
                .try_into()
                .map(u128::from_be_bytes)
                .map_err(|_| rusqlite::Error::InvalidQuery)
        })
        .transpose()?;
    Ok(Draft {
        id: DraftId {
            project,
            id: id(row, 0)?,
        },
        anchor: decode_anchor(row, project)?,
        body: row.get(5)?,
        revision: version(row, 6)?,
        published: row.get(7)?,
        origin: origin(agent_receipt.is_some()),
        agent_receipt,
    })
}

fn origin(agent: bool) -> DraftOrigin {
    if agent {
        DraftOrigin::Agent
    } else {
        DraftOrigin::Person
    }
}

fn decode_anchor(row: &Row<'_>, project: ProjectId) -> rusqlite::Result<NoteAnchor> {
    Ok(NoteAnchor {
        project,
        page: PageId(id(row, 1)?),
        paragraph: ParagraphId(id(row, 2)?),
        page_version: PageVersion::from_stored(version(row, 3)?),
        paragraph_version: ParagraphVersion(version(row, 4)?),
    })
}

fn record_note(
    db: &Connection,
    draft: &Draft,
    author: ProjectPublicKey,
    confirmed: &PendingPublication,
) -> Result<(), StoreError> {
    let id = draft.id.id.to_be_bytes();
    let anchor = draft.anchor;
    db.execute(
        "INSERT INTO notes VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            id,
            anchor.page.0.to_be_bytes(),
            anchor.paragraph.0.to_be_bytes(),
            anchor.page_version.as_stored().to_be_bytes(),
            anchor.paragraph_version.0.to_be_bytes(),
            author.as_bytes(),
            &draft.body,
            draft.agent_receipt.map(u128::to_be_bytes),
        ],
    )?;
    for reader in &confirmed.readers {
        db.execute(
            "INSERT INTO note_readers VALUES (?1, ?2)",
            params![id, reader.as_bytes()],
        )?;
    }
    db.execute("INSERT INTO held_outbox VALUES (?1)", [id])?;
    if db.execute(
        "UPDATE drafts SET published = 1 WHERE id = ?1 AND published = 0",
        [id],
    )? != 1
    {
        return Err(StoreError::AlreadyPublished);
    }
    Ok(())
}
