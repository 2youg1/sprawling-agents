// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;

use rusqlite::{OptionalExtension, params};
use thiserror::Error;

use super::{PageRef, ProjectStore, StoreError, database};
use crate::identity::{ProjectId, ProjectPublicKey};
use crate::legacy::{LEGACY_VERSION, LegacyPreview};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS legacy_sources(
    source BLOB PRIMARY KEY CHECK(length(source) = 32),
    alias TEXT NOT NULL UNIQUE
) STRICT;
CREATE TABLE IF NOT EXISTS legacy_copies(
    origin BLOB PRIMARY KEY CHECK(length(origin) = 32),
    page_id BLOB NOT NULL REFERENCES pages(id),
    source BLOB NOT NULL REFERENCES legacy_sources(source),
    height INTEGER NOT NULL CHECK(height >= 0),
    body BLOB NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS legacy_readers(
    origin BLOB NOT NULL REFERENCES legacy_copies(origin),
    reader BLOB NOT NULL CHECK(length(reader) = 32),
    PRIMARY KEY(origin, reader)
) STRICT;
";

pub struct LegacyCopy {
    pub source_label: String,
    pub height: u64,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LegacyImportReceipt {
    pub inserted: usize,
    pub already_present: usize,
}

#[derive(Debug, Error)]
pub enum LegacyImportError {
    #[error("legacy.selection: select one or more distinct entries from the verified preview")]
    Selection,
    #[error("legacy.audience: select current page readers and include your verified device")]
    Audience,
    #[error(
        "legacy.duplicate_scope: the source record was already staged under a different Project page or reader set"
    )]
    DuplicateScope,
    #[error(transparent)]
    Store(#[from] StoreError),
}

impl From<rusqlite::Error> for LegacyImportError {
    fn from(error: rusqlite::Error) -> Self {
        StoreError::from(error).into()
    }
}

impl ProjectStore {
    pub fn import_legacy(
        &mut self,
        page: PageRef,
        preview: &LegacyPreview,
        selected: &[usize],
        readers: &BTreeSet<ProjectPublicKey>,
    ) -> Result<LegacyImportReceipt, LegacyImportError> {
        self.check_page(page)?;
        let selection = selected.iter().copied().collect::<BTreeSet<_>>();
        if selection.is_empty() || selection.len() != selected.len() {
            return Err(LegacyImportError::Selection);
        }
        if !readers.contains(&self.device())
            || !readers.is_subset(
                self.authority
                    .page_readers(page.id)
                    .map_err(StoreError::from)?,
            )
        {
            return Err(LegacyImportError::Audience);
        }
        let project = self.project();
        let page = page.id.0.to_be_bytes();
        let transaction = self.transaction()?;
        transaction.execute_batch(SCHEMA)?;
        let source = project_origin(
            project,
            preview.author(),
            "kasanagi legacy import source v1",
        );
        let alias = format!("Legacy peer {:012x}", database::random_id()? >> 80);
        transaction.execute(
            "INSERT INTO legacy_sources VALUES (?1, ?2) ON CONFLICT(source) DO NOTHING",
            params![source, alias],
        )?;
        let mut receipt = LegacyImportReceipt {
            inserted: 0,
            already_present: 0,
        };
        for index in selection {
            let entry = preview
                .entries()
                .get(index)
                .ok_or(LegacyImportError::Selection)?;
            let origin =
                project_origin(project, entry.source(), "kasanagi legacy import receipt v1");
            let height = i64::try_from(entry.height()).map_err(|_| StoreError::Storage)?;
            let present = transaction.execute(
                "INSERT INTO legacy_copies VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT(origin) DO NOTHING",
                params![origin, page, source, height, entry.bytes()],
            )? == 0;
            if present {
                let prior_page: Vec<u8> = transaction.query_row(
                    "SELECT page_id FROM legacy_copies WHERE origin = ?1",
                    [origin],
                    |row| row.get(0),
                )?;
                let mut query =
                    transaction.prepare("SELECT reader FROM legacy_readers WHERE origin = ?1")?;
                let known = query.query_map([origin], |row| row.get::<_, Vec<u8>>(0))?;
                let known = known.collect::<rusqlite::Result<BTreeSet<_>>>()?;
                let requested = readers
                    .iter()
                    .map(|reader| reader.as_bytes().to_vec())
                    .collect();
                if prior_page != page || known != requested {
                    return Err(LegacyImportError::DuplicateScope);
                }
                receipt.already_present = receipt.already_present.saturating_add(1);
            } else {
                for reader in readers {
                    transaction.execute(
                        "INSERT INTO legacy_readers VALUES (?1, ?2)",
                        params![origin, reader.as_bytes()],
                    )?;
                }
                receipt.inserted = receipt.inserted.saturating_add(1);
            }
        }
        if transaction.commit().is_err() {
            self.usable = false;
            return Err(StoreError::ReopenRequired.into());
        }
        Ok(receipt)
    }

    pub fn list_legacy(&self, page: PageRef) -> Result<Vec<LegacyCopy>, LegacyImportError> {
        self.check_page(page)?;
        let exists = self
            .conn
            .query_row(
                "SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'legacy_copies'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .optional()?;
        if exists.is_none() {
            return Ok(Vec::new());
        }
        let mut query = self.conn.prepare(
            "SELECT c.height, c.body, s.alias FROM legacy_copies AS c JOIN legacy_readers AS r
                ON c.origin = r.origin JOIN legacy_sources AS s ON c.source = s.source
                WHERE c.page_id = ?1 AND r.reader = ?2 ORDER BY c.height, c.origin",
        )?;
        let rows = query.query_map(
            params![page.id.0.to_be_bytes(), self.device().as_bytes()],
            |row| {
                let height: i64 = row.get(0)?;
                Ok(LegacyCopy {
                    height: u64::try_from(height)
                        .map_err(|_| rusqlite::Error::IntegralValueOutOfRange(0, height))?,
                    bytes: row.get(1)?,
                    source_label: row.get(2)?,
                })
            },
        )?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

fn project_origin(project: ProjectId, source: &[u8; 32], purpose: &'static str) -> [u8; 32] {
    let mut origin = blake3::Hasher::new_derive_key(purpose);
    origin
        .update(project.as_bytes())
        .update(LEGACY_VERSION.as_bytes())
        .update(source);
    *origin.finalize().as_bytes()
}
