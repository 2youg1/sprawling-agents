// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, Transaction, params};

use super::database::{id, random_id, version};
use super::{Page, PageRef, Paragraph, Plan, PlanId, ProjectStore, StoreError};
use crate::identity::ProjectPublicKey;
use crate::publication::{
    NoteAnchor, PageId, PageVersion, ParagraphId, ParagraphVersion, PublicationAuthority,
    PublicationError,
};

impl ProjectStore {
    pub fn create_plan(&mut self, title: &str) -> Result<Plan, StoreError> {
        self.check_local_member()?;
        let id = PlanId {
            project: self.project(),
            id: random_id()?,
        };
        let db = self.transaction()?;
        db.execute(
            "INSERT INTO plans VALUES (?1, ?2)",
            params![id.id.to_be_bytes(), title],
        )?;
        db.commit()?;
        Ok(Plan {
            id,
            title: title.into(),
        })
    }

    pub fn list_plans(&self) -> Result<Vec<Plan>, StoreError> {
        self.check_local_member()?;
        let project = self.project();
        let mut query = self
            .conn
            .prepare("SELECT id, title FROM plans ORDER BY id")?;
        let rows = query.query_map([], |row| {
            Ok(Plan {
                id: PlanId {
                    project,
                    id: id(row, 0)?,
                },
                title: row.get(1)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn create_page(
        &mut self,
        plan: PlanId,
        title: &str,
        readers: BTreeSet<ProjectPublicKey>,
    ) -> Result<Page, StoreError> {
        self.check_project(plan.project)?;
        self.check_local_member()?;
        let page = PageRef::from_ids(plan.project, PageId(random_id()?));
        self.change(|db, authority, _| {
            db.query_row(
                "SELECT 1 FROM plans WHERE id = ?1",
                [plan.id.to_be_bytes()],
                |_| Ok(()),
            )?;
            let version = authority.replace_page(page.id, readers, BTreeMap::new())?;
            db.execute(
                "INSERT INTO pages VALUES (?1, ?2, ?3, ?4)",
                params![
                    page.id.0.to_be_bytes(),
                    plan.id.to_be_bytes(),
                    title,
                    version.as_stored().to_be_bytes()
                ],
            )?;
            Ok(Page {
                id: page,
                plan,
                title: title.into(),
            })
        })
    }

    pub fn list_pages(&self, plan: PlanId) -> Result<Vec<Page>, StoreError> {
        self.check_project(plan.project)?;
        self.check_local_member()?;
        let mut query = self
            .conn
            .prepare("SELECT id, title FROM pages WHERE plan_id = ?1 ORDER BY id")?;
        let rows = query.query_map([plan.id.to_be_bytes()], |row| {
            Ok(Page {
                id: PageRef::from_ids(plan.project, PageId(id(row, 0)?)),
                plan,
                title: row.get(1)?,
            })
        })?;
        let mut pages = Vec::new();
        for page in rows {
            let page = page?;
            match self.authority.page_reader(page.id.id, self.device()) {
                Ok(()) => pages.push(page),
                Err(PublicationError::NotPageReader) => {}
                Err(error) => return Err(error.into()),
            }
        }
        Ok(pages)
    }

    pub fn replace_readers(
        &mut self,
        page: PageRef,
        readers: BTreeSet<ProjectPublicKey>,
    ) -> Result<(), StoreError> {
        self.check_page(page)?;
        self.change(|_, authority, _| Ok(authority.replace_readers(page.id, readers)?))
    }

    pub fn page_readers(&self, page: PageRef) -> Result<BTreeSet<ProjectPublicKey>, StoreError> {
        self.check_page(page)?;
        Ok(self.authority.page_readers(page.id)?.clone())
    }

    pub fn add_paragraph(&mut self, page: PageRef, body: &str) -> Result<Paragraph, StoreError> {
        self.check_page(page)?;
        self.write_paragraph(page, ParagraphId(random_id()?), ParagraphVersion(1), body)
    }

    pub fn replace_paragraph(
        &mut self,
        anchor: NoteAnchor,
        body: &str,
    ) -> Result<Paragraph, StoreError> {
        self.check_anchor(anchor)?;
        let version = anchor
            .paragraph_version
            .0
            .checked_add(1)
            .ok_or(StoreError::RevisionExhausted)?;
        self.write_paragraph(
            PageRef::from_ids(anchor.project, anchor.page),
            anchor.paragraph,
            ParagraphVersion(version),
            body,
        )
    }

    pub fn get_paragraph(&self, anchor: NoteAnchor) -> Result<Paragraph, StoreError> {
        self.check_anchor(anchor)?;
        let body = self.conn.query_row(
            "SELECT body FROM paragraphs WHERE page_id = ?1 AND id = ?2 AND revision = ?3",
            params![
                anchor.page.0.to_be_bytes(),
                anchor.paragraph.0.to_be_bytes(),
                anchor.paragraph_version.0.to_be_bytes(),
            ],
            |row| row.get(0),
        )?;
        Ok(Paragraph { anchor, body })
    }

    pub fn list_paragraphs(&self, page: PageRef) -> Result<Vec<Paragraph>, StoreError> {
        self.check_page(page)?;
        let page_version = current_page_version(&self.conn, page.id)?;
        let mut query = self.conn.prepare(
            "SELECT p.id, p.revision, p.body
             FROM paragraph_positions AS s JOIN paragraphs AS p
               ON p.page_id = s.page_id AND p.id = s.id AND p.revision =
                 (SELECT MAX(revision) FROM paragraphs WHERE page_id = s.page_id AND id = s.id)
             WHERE s.page_id = ?1 ORDER BY s.position",
        )?;
        let rows = query.query_map([page.id.0.to_be_bytes()], |row| {
            Ok(Paragraph {
                anchor: NoteAnchor {
                    project: page.project,
                    page: page.id,
                    page_version,
                    paragraph: ParagraphId(id(row, 0)?),
                    paragraph_version: ParagraphVersion(version(row, 1)?),
                },
                body: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub(super) fn check_page(&self, page: PageRef) -> Result<(), StoreError> {
        self.check_project(page.project)?;
        Ok(self.authority.page_reader(page.id, self.device())?)
    }

    pub(super) fn check_anchor(&self, anchor: NoteAnchor) -> Result<(), StoreError> {
        self.check_page(PageRef::from_ids(anchor.project, anchor.page))?;
        self.authority.readers_for(anchor)?;
        Ok(())
    }

    pub(super) fn check_local_member(&self) -> Result<(), StoreError> {
        self.ready()?;
        if !self.authority.is_verified_member(self.device()) {
            return Err(PublicationError::UnverifiedMember.into());
        }
        Ok(())
    }

    fn write_paragraph(
        &mut self,
        page: PageRef,
        paragraph: ParagraphId,
        revision: ParagraphVersion,
        body: &str,
    ) -> Result<Paragraph, StoreError> {
        self.change(|db, authority, _| {
            record_paragraph(db, authority, (page, paragraph, revision), body)
        })
    }
}

pub(super) fn record_paragraph(
    db: &Transaction<'_>,
    authority: &mut PublicationAuthority,
    (page, paragraph, revision): (PageRef, ParagraphId, ParagraphVersion),
    body: &str,
) -> Result<Paragraph, StoreError> {
    let readers = authority.page_readers(page.id)?.clone();
    let mut paragraphs = current_paragraph_versions(db, page.id)?;
    let _previous = paragraphs.insert(paragraph, revision);
    let page_version = authority.replace_page(page.id, readers, paragraphs)?;
    insert_paragraph_revision(db, (page.id, paragraph, revision), body)?;
    db.execute(
        "UPDATE pages SET version = ?1 WHERE id = ?2",
        params![
            page_version.as_stored().to_be_bytes(),
            page.id.0.to_be_bytes()
        ],
    )?;
    Ok(Paragraph {
        anchor: NoteAnchor {
            project: page.project,
            page: page.id,
            page_version,
            paragraph,
            paragraph_version: revision,
        },
        body: body.into(),
    })
}

pub(super) fn insert_paragraph_revision(
    db: &Transaction<'_>,
    (page, paragraph, revision): (PageId, ParagraphId, ParagraphVersion),
    body: &str,
) -> Result<(), StoreError> {
    let page = page.0.to_be_bytes();
    let paragraph = paragraph.0.to_be_bytes();
    db.execute(
        "INSERT INTO paragraph_positions (page_id, id, position)
         SELECT ?1, ?2, COALESCE(MAX(position), 0) + 1
         FROM paragraph_positions WHERE page_id = ?1
         ON CONFLICT(page_id, id) DO NOTHING",
        params![page, paragraph],
    )?;
    db.execute(
        "INSERT INTO paragraphs (page_id, id, revision, body) VALUES (?1, ?2, ?3, ?4)",
        params![page, paragraph, revision.0.to_be_bytes(), body],
    )?;
    Ok(())
}

pub(super) fn current_page_version(
    db: &Connection,
    page: PageId,
) -> Result<PageVersion, StoreError> {
    let value = db.query_row(
        "SELECT version FROM pages WHERE id = ?1",
        [page.0.to_be_bytes()],
        |row| version(row, 0),
    )?;
    Ok(PageVersion::from_stored(value))
}

fn current_paragraph_versions(
    db: &Connection,
    page: PageId,
) -> Result<BTreeMap<ParagraphId, ParagraphVersion>, StoreError> {
    let mut query =
        db.prepare("SELECT id, MAX(revision) FROM paragraphs WHERE page_id = ?1 GROUP BY id")?;
    let rows = query.query_map([page.0.to_be_bytes()], |row| {
        Ok((ParagraphId(id(row, 0)?), ParagraphVersion(version(row, 1)?)))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
