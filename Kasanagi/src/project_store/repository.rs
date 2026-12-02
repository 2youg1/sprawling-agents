// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use thiserror::Error;

use crate::identity::ProjectPublicKey;
use crate::publication::{NoteAnchor, PageVersion, ParagraphId, ParagraphVersion};

use super::content::{current_page_version, record_paragraph};
use super::database::random_id;
use super::{PageRef, Paragraph, ProjectStore, StoreError};

mod checkout;

#[cfg(test)]
mod tests;

use checkout::{Checkout, Revision};

const BINDINGS: &str = "CREATE TABLE IF NOT EXISTS repository_binding (
    singleton INTEGER PRIMARY KEY CHECK(singleton=1),
    salt BLOB NOT NULL CHECK(length(salt)=32),
    fingerprint BLOB NOT NULL CHECK(length(fingerprint)=32)
) STRICT;
CREATE TABLE IF NOT EXISTS repository_snapshots (
    page_id BLOB NOT NULL,
    paragraph_id BLOB NOT NULL,
    revision BLOB NOT NULL,
    commit_oid TEXT CHECK(commit_oid IS NULL OR length(commit_oid) IN (40, 64)),
    PRIMARY KEY (page_id, paragraph_id, revision),
    FOREIGN KEY(page_id, paragraph_id, revision) REFERENCES paragraphs(page_id, id, revision)
) STRICT;";

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Choose a normal Git checkout with accessible local revision metadata.")]
    Unavailable,
    #[error("This Project is already bound to a different local checkout.")]
    DifferentCheckout,
    #[error("The selected Git revision or destination page changed. Review the update again.")]
    ReviewChanged,
    #[error(transparent)]
    Store(#[from] StoreError),
}

pub struct RepositoryPreview {
    checkout: Checkout,
    revision: Revision,
    summary: String,
    readers: BTreeSet<ProjectPublicKey>,
    page: PageRef,
    version: PageVersion,
    session: [u8; 32],
}

impl RepositoryPreview {
    #[must_use]
    pub fn summary(&self) -> &str {
        &self.summary
    }

    #[must_use]
    pub fn readers(&self) -> &BTreeSet<ProjectPublicKey> {
        &self.readers
    }

    #[must_use]
    pub fn commit(&self) -> Option<&str> {
        self.revision.commit.as_deref()
    }
}

impl ProjectStore {
    pub fn preview_repository(
        &self,
        page: PageRef,
        path: &Path,
    ) -> Result<RepositoryPreview, RepositoryError> {
        self.require_current_authority()?;
        self.check_page(page)?;
        let checkout = Checkout::open(path)?;
        let data = self.cache_connection()?;
        check_binding(data, &checkout)?;
        let revision = checkout.revision()?;
        let summary = revision.summary();
        Ok(RepositoryPreview {
            checkout,
            revision,
            summary,
            readers: self.page_readers(page)?,
            page,
            version: current_page_version(data, page.id)?,
            session: self.instance,
        })
    }

    pub fn import_repository(
        &mut self,
        preview: &RepositoryPreview,
    ) -> Result<Paragraph, RepositoryError> {
        self.require_current_authority()?;
        let page = preview.page;
        self.check_page(page)?;
        let data = self.cache_connection()?;
        if preview.session != self.instance
            || preview.version != current_page_version(data, page.id)?
            || preview.readers != self.page_readers(page)?
            || preview.checkout.revision()? != preview.revision
        {
            return Err(RepositoryError::ReviewChanged);
        }
        let binding = match check_binding(data, &preview.checkout)? {
            Some(binding) => binding,
            None => Binding::new(&preview.checkout)?,
        };
        let paragraph = ParagraphId(random_id()?);
        let revision = ParagraphVersion(1);
        Ok(self.change(|db, authority, _| {
            db.execute_batch(BINDINGS)?;
            let bound = db.execute(
                "INSERT INTO repository_binding VALUES (1, ?1, ?2)
                 ON CONFLICT(singleton) DO UPDATE SET fingerprint=excluded.fingerprint
                 WHERE repository_binding.salt=excluded.salt AND repository_binding.fingerprint=excluded.fingerprint",
                params![binding.salt, binding.fingerprint],
            )?;
            if bound != 1 {
                return Err(StoreError::Storage);
            }
            let result =
                record_paragraph(db, authority, (page, paragraph, revision), &preview.summary)?;
            db.execute(
                "INSERT INTO repository_snapshots VALUES (?1, ?2, ?3, ?4)",
                params![
                    page.id.0.to_be_bytes(),
                    paragraph.0.to_be_bytes(),
                    revision.0.to_be_bytes(),
                    preview.commit()
                ],
            )?;
            Ok(result)
        })?)
    }

    pub fn approved_repository_commit(
        &self,
        source: NoteAnchor,
    ) -> Result<Option<String>, RepositoryError> {
        self.require_current_authority()?;
        self.check_anchor(source)?;
        let db = self.cache_connection()?;
        if !has_binding_table(db)? {
            return Ok(None);
        }
        let commit = db
            .query_row(
                "SELECT commit_oid FROM repository_snapshots
             WHERE page_id=?1 AND paragraph_id=?2 AND revision=?3 AND commit_oid IS NOT NULL",
                params![
                    source.page.0.to_be_bytes(),
                    source.paragraph.0.to_be_bytes(),
                    source.paragraph_version.0.to_be_bytes()
                ],
                |row| row.get(0),
            )
            .optional()
            .map_err(StoreError::from)?;
        Ok(commit)
    }
}

struct Binding {
    salt: [u8; 32],
    fingerprint: [u8; 32],
}

impl Binding {
    fn new(checkout: &Checkout) -> Result<Self, StoreError> {
        let mut salt = [0; 32];
        aws_lc_rs::rand::fill(&mut salt).map_err(|_| StoreError::Storage)?;
        Ok(Self {
            salt,
            fingerprint: checkout.fingerprint(&salt),
        })
    }
}

fn has_binding_table(db: &Connection) -> Result<bool, StoreError> {
    Ok(db.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type='table' AND name='repository_binding')",
        [], |row| row.get(0),
    )?)
}

fn check_binding(db: &Connection, checkout: &Checkout) -> Result<Option<Binding>, RepositoryError> {
    if !has_binding_table(db)? {
        return Ok(None);
    }
    let saved: Option<Binding> = db
        .query_row(
            "SELECT salt, fingerprint FROM repository_binding WHERE singleton=1",
            [],
            |row| {
                Ok(Binding {
                    salt: row.get(0)?,
                    fingerprint: row.get(1)?,
                })
            },
        )
        .optional()
        .map_err(StoreError::from)?;
    if saved
        .as_ref()
        .is_some_and(|saved| saved.fingerprint != checkout.fingerprint(&saved.salt))
    {
        return Err(RepositoryError::DifferentCheckout);
    }
    Ok(saved)
}
