// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{OptionalExtension, params};
use thiserror::Error;

use crate::identity::ProjectPublicKey;
use crate::publication::{NoteAnchor, PageId, ParagraphId, ParagraphVersion};

use super::content::insert_paragraph_revision;
use super::database::random_id;
use super::{Page, PageRef, Paragraph, PlanId, ProjectStore, StoreError};

pub const MEMORY_PASSAGE_BYTES: usize = 32_768;
const SOURCE_LABEL_BYTES: usize = 200;
const TABLE: &str = "
CREATE TABLE IF NOT EXISTS memory_imports(
    page BLOB NOT NULL,
    paragraph BLOB NOT NULL,
    revision BLOB NOT NULL,
    importing_device BLOB NOT NULL CHECK(length(importing_device) = 32),
    source_label TEXT NOT NULL,
    PRIMARY KEY(page, paragraph, revision),
    FOREIGN KEY(page, paragraph, revision) REFERENCES paragraphs(page_id, id, revision)
) STRICT;
";

#[derive(Debug, Error)]
pub enum PassageImportError {
    #[error("Use a one-line source label of 1–200 UTF-8 bytes")]
    SourceLabel,
    #[error("Paste a nonempty text passage of at most 32 KiB")]
    Passage,
    #[error(transparent)]
    Store(#[from] StoreError),
}

pub struct MemoryPreview {
    plan: PlanId,
    importing_device: ProjectPublicKey,
    source_label: String,
    passage: String,
}

impl MemoryPreview {
    pub fn source_label(&self) -> &str {
        &self.source_label
    }

    pub fn passage(&self) -> &str {
        &self.passage
    }

    pub fn importing_device(&self) -> ProjectPublicKey {
        self.importing_device
    }
}

pub struct ImportedMemory {
    pub page: Page,
    pub passage: Paragraph,
}

pub struct MemoryOrigin {
    pub source_label: String,
    pub importing_device: ProjectPublicKey,
}

impl ProjectStore {
    pub fn preview_memory(
        &self,
        plan: PlanId,
        source_label: &str,
        passage: &str,
    ) -> Result<MemoryPreview, PassageImportError> {
        self.check_project(plan.project)?;
        self.check_local_member()?;
        self.require_current_authority()?;
        let label = source_label.trim();
        if label.is_empty()
            || label.len() > SOURCE_LABEL_BYTES
            || label.chars().any(char::is_control)
        {
            return Err(PassageImportError::SourceLabel);
        }
        if passage.trim().is_empty()
            || passage.len() > MEMORY_PASSAGE_BYTES
            || passage
                .chars()
                .any(|character| character.is_control() && !matches!(character, '\n' | '\r' | '\t'))
        {
            return Err(PassageImportError::Passage);
        }
        self.conn
            .query_row(
                "SELECT 1 FROM plans WHERE id = ?1",
                [plan.id.to_be_bytes()],
                |_| Ok(()),
            )
            .map_err(StoreError::from)?;
        Ok(MemoryPreview {
            plan,
            importing_device: self.device(),
            source_label: label.to_owned(),
            passage: passage.to_owned(),
        })
    }

    pub fn import_memory(
        &mut self,
        reviewed: MemoryPreview,
    ) -> Result<ImportedMemory, PassageImportError> {
        self.check_project(reviewed.plan.project)?;
        self.check_local_member()?;
        if reviewed.importing_device != self.device() {
            return Err(StoreError::WrongProject.into());
        }
        let page = PageRef::from_ids(reviewed.plan.project, PageId(random_id()?));
        let paragraph = ParagraphId(random_id()?);
        let revision = ParagraphVersion(1);
        let title = format!("Memory · {}", reviewed.source_label);
        let memory = self.change(move |db, authority, _| {
            let page_version = authority.replace_page(
                page.id,
                BTreeSet::from([reviewed.importing_device]),
                BTreeMap::from([(paragraph, revision)]),
            )?;
            db.execute_batch(TABLE)?;
            let page_bytes = page.id.0.to_be_bytes();
            let paragraph_bytes = paragraph.0.to_be_bytes();
            let revision_bytes = revision.0.to_be_bytes();
            db.execute(
                "INSERT INTO pages VALUES (?1, ?2, ?3, ?4)",
                params![
                    page_bytes,
                    reviewed.plan.id.to_be_bytes(),
                    title,
                    page_version.as_stored().to_be_bytes()
                ],
            )?;
            insert_paragraph_revision(db, (page.id, paragraph, revision), &reviewed.passage)?;
            db.execute(
                "INSERT INTO memory_imports VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    page_bytes,
                    paragraph_bytes,
                    revision_bytes,
                    reviewed.importing_device.as_bytes(),
                    reviewed.source_label
                ],
            )?;
            Ok(ImportedMemory {
                page: Page {
                    id: page,
                    plan: reviewed.plan,
                    title,
                },
                passage: Paragraph {
                    anchor: NoteAnchor {
                        project: page.project,
                        page: page.id,
                        page_version,
                        paragraph,
                        paragraph_version: revision,
                    },
                    body: reviewed.passage,
                },
            })
        })?;
        Ok(memory)
    }

    pub fn memory_origin(&self, anchor: NoteAnchor) -> Result<Option<MemoryOrigin>, StoreError> {
        self.check_anchor(anchor)?;
        let exists: bool = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name = 'memory_imports')",
            [],
            |row| row.get(0),
        )?;
        if !exists {
            return Ok(None);
        }
        self.conn.query_row(
            "SELECT importing_device, source_label FROM memory_imports WHERE page = ?1 AND paragraph = ?2 AND revision = ?3",
            params![anchor.page.0.to_be_bytes(), anchor.paragraph.0.to_be_bytes(), anchor.paragraph_version.0.to_be_bytes()],
            |row| {
                let bytes: [u8; 32] = row.get(0)?;
                Ok(MemoryOrigin { source_label: row.get(1)?, importing_device: ProjectPublicKey::from_stored_bytes(anchor.project, bytes) })
            },
        ).optional().map_err(StoreError::from)
    }
}

#[cfg(test)]
mod tests {
    use secrecy::SecretString;

    use super::*;

    #[test]
    fn a_manually_imported_memory_keeps_the_first_page_position() -> Result<(), PassageImportError>
    {
        let directory = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
        let phrase = SecretString::from("a synthetic memory order fixture");
        let mut store = ProjectStore::create(&directory.path().join("project.db"), &phrase)?;
        let plan = store.create_plan("Memory order")?;
        let preview = store.preview_memory(plan.id, "Approved memory", "Imported first")?;
        let imported = store.import_memory(preview)?;
        store.add_paragraph(imported.page.id, "Appended second")?;
        let paragraphs = store.list_paragraphs(imported.page.id)?;
        let [first, second] = paragraphs.as_slice() else {
            return Err(StoreError::Storage.into());
        };
        assert_eq!(first.anchor.paragraph, imported.passage.anchor.paragraph);
        assert_eq!(
            (first.body.as_str(), second.body.as_str()),
            ("Imported first", "Appended second")
        );
        Ok(())
    }
}
