// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::fmt::Write;
use std::path::Path;

use aws_lc_rs::rand;
use rusqlite::{Connection, OpenFlags, params};
use secrecy::SecretString;
use zeroize::Zeroizing;

use super::database::{self, APPLICATION_ID, LegacyParagraphs, SCHEMA_VERSION, SchemaVersion};
use super::local_notes::has_notes_table;
use super::{AuthorityAccess, LocalProjectTrust, ProjectStore, StoreError};
use crate::identity::ProjectId;

const ARCHIVE_APPLICATION_ID: i64 = 0x4B53_4201;
const ARCHIVE_PEER: Option<&str> = Some("archive_peer");

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BackupNotes {
    #[default]
    Exclude,
    Include,
}

impl ProjectStore {
    pub fn export_backup(
        &mut self,
        path: &Path,
        passphrase: &SecretString,
        notes: BackupNotes,
    ) -> Result<(), StoreError> {
        self.require_current_authority()?;
        self.check_local_member()?;
        let result = database::write_new_file(path, |staged| {
            if super::coordinators::has_setups(&self.conn)?
                || (notes == BackupNotes::Exclude && has_notes_table(&self.conn)?)
            {
                return export_filtered(&self.conn, staged, passphrase, notes);
            }
            export_to(&self.conn, staged, passphrase, ARCHIVE_APPLICATION_ID)
        });
        if matches!(result, Err(StoreError::ReopenRequired)) {
            self.usable = false;
        }
        result
    }

    pub fn restore_backup(
        source: &Path,
        destination: &Path,
        backup_passphrase: &SecretString,
        project_passphrase: &SecretString,
    ) -> Result<Self, StoreError> {
        Restore {
            source,
            destination,
            backup_passphrase,
            project_passphrase,
        }
        .run(None)
    }
}

impl LocalProjectTrust {
    pub fn restore_backup(
        &self,
        source: &Path,
        destination: &Path,
        backup_passphrase: &SecretString,
        project_passphrase: &SecretString,
    ) -> Result<ProjectStore, StoreError> {
        Restore {
            source,
            destination,
            backup_passphrase,
            project_passphrase,
        }
        .run(Some(self))
    }
}

struct Restore<'a> {
    source: &'a Path,
    destination: &'a Path,
    backup_passphrase: &'a SecretString,
    project_passphrase: &'a SecretString,
}

impl Restore<'_> {
    fn run(self, trust: Option<&LocalProjectTrust>) -> Result<ProjectStore, StoreError> {
        let Self {
            source,
            destination,
            backup_passphrase,
            project_passphrase,
        } = self;
        let source = source
            .canonicalize()
            .map_err(|error| database::path_error(&error))?;
        require_self_contained(&source)?;
        let source_uri = archive_input_uri(&source)?;
        let (project, guarded) = database::write_new_file(destination, |staged| {
            let db = database::unlocked_with_flags(
                staged,
                project_passphrase,
                OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_URI,
            )?;
            let project = with_peer(&db, source_uri.as_str(), backup_passphrase, || {
                let snapshot = db.unchecked_transaction()?;
                let schema =
                    database::validate_header_at(&snapshot, ARCHIVE_PEER, ARCHIVE_APPLICATION_ID)?;
                let project = snapshot.query_row(
                    "SELECT project FROM archive_peer.project_identity WHERE singleton = 1",
                    [],
                    |row| database::fixed(row, 0).map(ProjectId::from_stored_bytes),
                )?;
                snapshot.query_row(
                    "SELECT sqlcipher_export('main', 'archive_peer')",
                    [],
                    |_| Ok(()),
                )?;
                if matches!(schema, SchemaVersion::Legacy) {
                    database::backfill_paragraph_positions(&snapshot, LegacyParagraphs::Archive)?;
                }
                require_self_contained(&source)?;
                snapshot.commit()?;
                Ok(project)
            })?;
            set_header(&db, None, APPLICATION_ID)?;
            db.close().map_err(|(_, error)| error)?;
            let opened = ProjectStore::open_expected(staged, project_passphrase, project)?;
            let guarded = trust
                .map(|trust| {
                    opened.check_trust_path(trust)?;
                    trust.hold_cache(opened.device())
                })
                .transpose()?;
            drop(opened);
            Ok((project, guarded))
        })?;
        let mut restored = ProjectStore::open_expected(destination, project_passphrase, project)?;
        if let Some(lock) = guarded {
            restored.access = AuthorityAccess::GuardedCache { _lock: lock };
        }
        Ok(restored)
    }
}

fn export_filtered(
    source: &Connection,
    destination: &Path,
    passphrase: &SecretString,
    notes: BackupNotes,
) -> Result<(), StoreError> {
    let parent = destination.parent().ok_or(StoreError::Storage)?;
    let temporary = tempfile::NamedTempFile::new_in(parent).map_err(|_| StoreError::Storage)?;
    let temporary_secret = staging_secret()?;
    export_to(source, temporary.path(), &temporary_secret, APPLICATION_ID)?;
    let filtered = database::unlocked(temporary.path(), &temporary_secret)?;
    filtered
        .execute_batch("PRAGMA secure_delete = ON; DROP TABLE IF EXISTS local_coordinators;")?;
    if notes == BackupNotes::Exclude {
        filtered.execute_batch("DROP TABLE IF EXISTS local_identity_notes;")?;
    }
    export_to(&filtered, destination, passphrase, ARCHIVE_APPLICATION_ID)
}

fn export_to(
    source: &Connection,
    destination: &Path,
    passphrase: &SecretString,
    application: i64,
) -> Result<(), StoreError> {
    let destination = destination.to_str().ok_or(StoreError::Storage)?;
    with_peer(source, destination, passphrase, || {
        let journal: String =
            source.pragma_update_and_check(ARCHIVE_PEER, "journal_mode", "DELETE", |row| {
                row.get(0)
            })?;
        if journal != "delete" {
            return Err(StoreError::Storage);
        }
        source.query_row(
            "SELECT sqlcipher_export('archive_peer', 'main')",
            [],
            |_| Ok(()),
        )?;
        set_header(source, ARCHIVE_PEER, application)
    })
}

fn with_peer<T>(
    db: &Connection,
    path: &str,
    passphrase: &SecretString,
    run: impl FnOnce() -> Result<T, StoreError>,
) -> Result<T, StoreError> {
    let key = database::passphrase_key(passphrase)?;
    db.execute(
        "ATTACH DATABASE ?1 AS archive_peer KEY ?2",
        params![path, key.as_bytes()],
    )?;
    let result = run();
    if db.execute_batch("DETACH DATABASE archive_peer").is_err() {
        return Err(StoreError::ReopenRequired);
    }
    result
}

fn set_header(db: &Connection, schema: Option<&str>, application: i64) -> Result<(), StoreError> {
    db.pragma_update(schema, "application_id", application)?;
    db.pragma_update(schema, "user_version", SCHEMA_VERSION)?;
    Ok(())
}

fn staging_secret() -> Result<SecretString, StoreError> {
    let mut random = Zeroizing::new([0_u8; 32]);
    rand::fill(random.as_mut()).map_err(|_| StoreError::Storage)?;
    let mut rendered = String::with_capacity(64);
    for byte in random.iter() {
        write!(&mut rendered, "{byte:02x}").map_err(|_| StoreError::Storage)?;
    }
    Ok(SecretString::from(rendered))
}

fn archive_input_uri(source: &Path) -> Result<url::Url, StoreError> {
    let mut uri = url::Url::from_file_path(source).map_err(|()| StoreError::Storage)?;
    uri.query_pairs_mut().append_pair("mode", "ro");
    Ok(uri)
}

fn require_self_contained(path: &Path) -> Result<(), StoreError> {
    if !path.is_file() {
        return Err(StoreError::BadPassphraseOrFormat);
    }
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut companion = path.as_os_str().to_owned();
        companion.push(suffix);
        match Path::new(&companion).symlink_metadata() {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return Err(StoreError::Storage),
            Ok(_) => return Err(StoreError::BadPassphraseOrFormat),
        }
    }
    Ok(())
}
