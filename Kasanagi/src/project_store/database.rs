// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

use aws_lc_rs::rand;
use rusqlite::{Connection, OpenFlags, Row, TransactionBehavior, params};
use secrecy::{ExposeSecret, SecretString};
use zeroize::Zeroizing;

use super::{AuthorityAccess, Checkpoint, ProjectStore, StoreError, duress};
use crate::identity::{IdentityError, ProjectDeviceKey, ProjectId, ProjectPublicKey};
use crate::publication::PublicationAuthority;

pub(super) const APPLICATION_ID: i64 = 0x4B53_4E01;
pub(super) const SCHEMA_VERSION: i64 = 2;
const KDF_ITERATIONS: i64 = 256_000;
const SQLITE_VERSION: &str = "3.54.1";
const PASSPHRASE_DOMAIN: &str = "kasanagi-project-passphrase-v1:";
const SCHEMA: &str = "
CREATE TABLE project_identity(
    singleton INTEGER PRIMARY KEY CHECK(singleton = 1),
    project BLOB NOT NULL CHECK(length(project) = 32),
    device BLOB NOT NULL CHECK(length(device) = 32),
    device_seed BLOB NOT NULL CHECK(length(device_seed) = 32),
    maintainer INTEGER NOT NULL CHECK(maintainer IN (0, 1)),
    authority BLOB NOT NULL
) STRICT;
CREATE TABLE plans(
    id BLOB PRIMARY KEY CHECK(length(id) = 16),
    title TEXT NOT NULL
) STRICT;
CREATE TABLE pages(
    id BLOB PRIMARY KEY CHECK(length(id) = 16),
    plan_id BLOB NOT NULL REFERENCES plans(id),
    title TEXT NOT NULL,
    version BLOB NOT NULL CHECK(length(version) = 8)
) STRICT;
CREATE TABLE paragraphs(
    page_id BLOB NOT NULL REFERENCES pages(id),
    id BLOB NOT NULL CHECK(length(id) = 16),
    revision BLOB NOT NULL CHECK(length(revision) = 8),
    body TEXT NOT NULL,
    PRIMARY KEY(page_id, id, revision)
) STRICT;
CREATE TABLE drafts(
    id BLOB PRIMARY KEY CHECK(length(id) = 16),
    page_id BLOB NOT NULL,
    paragraph_id BLOB NOT NULL,
    page_version BLOB NOT NULL CHECK(length(page_version) = 8),
    paragraph_version BLOB NOT NULL,
    body TEXT NOT NULL,
    revision BLOB NOT NULL CHECK(length(revision) = 8),
    published INTEGER NOT NULL DEFAULT 0 CHECK(published IN (0, 1)),
    agent_origin BLOB CHECK(agent_origin IS NULL OR length(agent_origin) = 16),
    FOREIGN KEY(page_id, paragraph_id, paragraph_version)
        REFERENCES paragraphs(page_id, id, revision)
) STRICT;
CREATE TABLE notes(
    id BLOB PRIMARY KEY REFERENCES drafts(id),
    page_id BLOB NOT NULL,
    paragraph_id BLOB NOT NULL,
    page_version BLOB NOT NULL CHECK(length(page_version) = 8),
    paragraph_version BLOB NOT NULL,
    author BLOB NOT NULL CHECK(length(author) = 32),
    body TEXT NOT NULL,
    agent_origin BLOB CHECK(agent_origin IS NULL OR length(agent_origin) = 16),
    FOREIGN KEY(page_id, paragraph_id, paragraph_version)
        REFERENCES paragraphs(page_id, id, revision)
) STRICT;
CREATE TABLE note_readers(
    note_id BLOB NOT NULL REFERENCES notes(id),
    reader BLOB NOT NULL CHECK(length(reader) = 32),
    PRIMARY KEY(note_id, reader)
) STRICT;
CREATE TABLE held_outbox(
    note_id BLOB PRIMARY KEY REFERENCES notes(id)
) STRICT;
CREATE TABLE invitations(
    nonce BLOB PRIMARY KEY CHECK(length(nonce) = 16),
    offer_hash BLOB NOT NULL CHECK(length(offer_hash) = 32),
    request_hash BLOB CHECK(request_hash IS NULL OR length(request_hash) = 32),
    admission TEXT,
    CHECK((request_hash IS NULL) = (admission IS NULL))
) STRICT;
CREATE TABLE independent_checkpoint(
    singleton INTEGER PRIMARY KEY CHECK(singleton = 1),
    generation BLOB NOT NULL CHECK(length(generation) = 8),
    nonce BLOB NOT NULL CHECK(length(nonce) = 16)
) STRICT;
";
const PARAGRAPH_POSITIONS: &str = "
CREATE TABLE paragraph_positions(
    page_id BLOB NOT NULL REFERENCES pages(id),
    id BLOB NOT NULL CHECK(length(id) = 16),
    position INTEGER NOT NULL CHECK(position > 0),
    PRIMARY KEY(page_id, id),
    UNIQUE(page_id, position)
) STRICT;
";

pub(super) enum SchemaVersion {
    Legacy,
    Current,
}

pub(super) enum LegacyParagraphs {
    Project,
    Archive,
}

pub(super) enum LocalIdentity<'a> {
    Maintainer,
    Member {
        seed: &'a [u8; 32],
        inviter: ProjectPublicKey,
        generation: u64,
    },
}

pub(super) fn create(
    path: &Path,
    passphrase: &SecretString,
    authority: PublicationAuthority,
    identity: LocalIdentity<'_>,
) -> Result<(), StoreError> {
    write_new_file(path, |stage_path| {
        stage(stage_path, passphrase, authority, identity)
    })
}

pub(super) fn write_new_file<T>(
    path: &Path,
    build: impl FnOnce(&Path) -> Result<T, StoreError>,
) -> Result<T, StoreError> {
    let parent = path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = parent.canonicalize().map_err(|error| path_error(&error))?;
    let target = parent.join(path.file_name().ok_or(StoreError::Storage)?);
    let temp = tempfile::NamedTempFile::new_in(parent).map_err(|error| path_error(&error))?;
    let output = build(temp.path())?;
    temp.as_file()
        .sync_all()
        .map_err(|error| path_error(&error))?;
    temp.persist_noclobber(target)
        .map_err(|error| path_error(&error.error))?;
    Ok(output)
}

fn stage(
    path: &Path,
    passphrase: &SecretString,
    mut authority: PublicationAuthority,
    identity: LocalIdentity<'_>,
) -> Result<(), StoreError> {
    let mut conn = unlocked(path, passphrase)?;
    let journal: String =
        conn.pragma_update_and_check(None, "journal_mode", "DELETE", |row| row.get(0))?;
    if journal != "delete" {
        return Err(StoreError::Storage);
    }
    let project = authority.project();
    let mut generated = Zeroizing::new([0_u8; 32]);
    let (secret, roster) = match identity {
        LocalIdentity::Maintainer => {
            rand::fill(generated.as_mut()).map_err(|_| IdentityError::DeviceKeyGeneration)?;
            (&*generated, None)
        }
        LocalIdentity::Member {
            seed,
            inviter,
            generation,
        } => (seed, Some((inviter, generation))),
    };
    let device = ProjectDeviceKey::from_stored_seed(project, secret)?;
    let public = device.public_key();
    authority.register_verified_member(public)?;
    let state = authority.durable_bytes().map_err(|_| StoreError::Storage)?;
    let db = conn.transaction_with_behavior(TransactionBehavior::Exclusive)?;
    db.execute_batch(SCHEMA)?;
    db.execute_batch(PARAGRAPH_POSITIONS)?;
    Checkpoint::initial()?.install(&db)?;
    if let Some((inviter, generation)) = roster {
        super::enrollment::install_roster_authority(&db, inviter, generation)?;
    }
    db.pragma_update(None, "application_id", APPLICATION_ID)?;
    db.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    db.execute(
        "INSERT INTO project_identity VALUES (1, ?1, ?2, ?3, ?4, ?5)",
        params![
            project.as_bytes(),
            public.as_bytes(),
            secret.as_slice(),
            roster.is_none(),
            state
        ],
    )?;
    db.commit()?;
    crate::group::initialize(&mut conn)?;
    conn.close().map_err(|(_, error)| StoreError::from(error))
}

pub(super) fn open(
    path: &Path,
    passphrase: &SecretString,
    expected: Option<ProjectId>,
) -> Result<ProjectStore, StoreError> {
    let path = path.canonicalize().map_err(|error| path_error(&error))?;
    let mut conn = unlocked(&path, passphrase)?;
    validate_header_at(&conn, None, APPLICATION_ID)?;
    let mode: String =
        conn.pragma_update_and_check(None, "locking_mode", "EXCLUSIVE", |row| row.get(0))?;
    if mode != "exclusive" {
        return Err(StoreError::Storage);
    }
    let journal: String =
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    if journal != "wal" {
        return Err(StoreError::Storage);
    }
    let db = conn.transaction_with_behavior(TransactionBehavior::Exclusive)?;
    let schema = validate_header_at(&db, None, APPLICATION_ID)?;
    let (project, stored_key, seed, maintainer, authority_bytes) = db.query_row(
        "SELECT project, device, device_seed, maintainer, authority FROM project_identity WHERE singleton = 1",
        [],
        |row| {
            Ok((
                ProjectId::from_stored_bytes(fixed(row, 0)?),
                fixed::<32>(row, 1)?,
                Zeroizing::new(fixed::<32>(row, 2)?),
                row.get::<_, bool>(3)?,
                row.get::<_, Vec<u8>>(4)?,
            ))
        },
    )?;
    if expected.is_some_and(|wanted| wanted != project) {
        return Err(StoreError::WrongProject);
    }
    let device = ProjectDeviceKey::from_stored_seed(project, &seed)?;
    if device.public_key().as_bytes() != &stored_key {
        return Err(StoreError::BadPassphraseOrFormat);
    }
    let authority = PublicationAuthority::from_durable(project, &authority_bytes)
        .map_err(|_| StoreError::BadPassphraseOrFormat)?;
    if matches!(schema, SchemaVersion::Legacy) {
        backfill_paragraph_positions(&db, LegacyParagraphs::Project)?;
        db.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    }
    let mut instance = [0_u8; 32];
    rand::fill(&mut instance).map_err(|_| StoreError::Storage)?;
    let proof = duress::unlock_proof(&instance, passphrase);
    let file_proof = duress::target_fingerprint(&path);
    db.commit()?;
    Ok(ProjectStore {
        conn,
        authority,
        device,
        maintainer,
        usable: true,
        access: AuthorityAccess::CacheOnly,
        instance,
        unlock_proof: Zeroizing::new(*proof.as_bytes()),
        file_proof,
    })
}

pub(super) fn validate_header_at(
    conn: &Connection,
    schema: Option<&str>,
    application: i64,
) -> Result<SchemaVersion, StoreError> {
    let id: i64 = conn.pragma_query_value(schema, "application_id", |row| row.get(0))?;
    let version: i64 = conn.pragma_query_value(schema, "user_version", |row| row.get(0))?;
    match (id == application, version) {
        (true, 1) => Ok(SchemaVersion::Legacy),
        (true, SCHEMA_VERSION) => Ok(SchemaVersion::Current),
        _ => Err(StoreError::BadPassphraseOrFormat),
    }
}

pub(super) fn backfill_paragraph_positions(
    db: &Connection,
    source: LegacyParagraphs,
) -> Result<(), StoreError> {
    let paragraphs = match source {
        LegacyParagraphs::Project => "main.paragraphs",
        LegacyParagraphs::Archive => "archive_peer.paragraphs",
    };
    db.execute_batch(PARAGRAPH_POSITIONS)?;
    db.execute(
        &format!(
            "INSERT INTO paragraph_positions (page_id, id, position)
             SELECT page_id, id, ROW_NUMBER() OVER (PARTITION BY page_id ORDER BY MIN(rowid))
             FROM {paragraphs} GROUP BY page_id, id"
        ),
        [],
    )?;
    Ok(())
}

pub(super) fn passphrase_key(passphrase: &SecretString) -> Result<Zeroizing<String>, StoreError> {
    let passphrase = passphrase.expose_secret();
    if passphrase.is_empty() || passphrase.len() > 1024 || passphrase.contains('\0') {
        return Err(StoreError::InvalidPassphrase);
    }
    let mut key = Zeroizing::new(String::from(PASSPHRASE_DOMAIN));
    key.push_str(passphrase);
    Ok(key)
}

pub(super) fn unlocked(path: &Path, passphrase: &SecretString) -> Result<Connection, StoreError> {
    unlocked_with_flags(path, passphrase, OpenFlags::SQLITE_OPEN_READ_WRITE)
}

pub(super) fn unlocked_with_flags(
    path: &Path,
    passphrase: &SecretString,
    flags: OpenFlags,
) -> Result<Connection, StoreError> {
    let key = passphrase_key(passphrase)?;
    let conn = Connection::open_with_flags(path, flags | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
    conn.busy_timeout(Duration::ZERO)?;
    conn.key(None::<&str>, key.as_bytes(), false)?;
    conn.pragma_update(None, "cipher_compatibility", 4)?;
    conn.pragma_update(None, "kdf_iter", KDF_ITERATIONS)?;
    conn.pragma_update(None, "cipher_memory_security", "ON")?;
    let cipher: String = conn
        .pragma_query_value(None, "cipher_version", |row| row.get(0))
        .map_err(|_| StoreError::UnsupportedCipherBackend)?;
    if !cipher.starts_with("4.20.0 ") || rusqlite::version() != SQLITE_VERSION {
        return Err(StoreError::UnsupportedCipherBackend);
    }
    conn.pragma_update(None, "temp_store", "MEMORY")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "synchronous", "FULL")?;
    conn.pragma_update(None, "trusted_schema", "OFF")?;
    Ok(conn)
}

pub(super) fn fixed<const N: usize>(row: &Row<'_>, index: usize) -> rusqlite::Result<[u8; N]> {
    let value = row.get_ref(index)?.as_blob()?;
    value.try_into().map_err(|_| rusqlite::Error::InvalidQuery)
}

pub(super) fn id(row: &Row<'_>, index: usize) -> rusqlite::Result<u128> {
    fixed(row, index).map(u128::from_be_bytes)
}

pub(super) fn version(row: &Row<'_>, index: usize) -> rusqlite::Result<u64> {
    fixed(row, index).map(u64::from_be_bytes)
}

pub(super) fn random_id() -> Result<u128, StoreError> {
    let mut bytes = [0_u8; 16];
    rand::fill(&mut bytes).map_err(|_| StoreError::Storage)?;
    Ok(u128::from_be_bytes(bytes))
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "I/O error kinds are non-exhaustive; unmapped failures retain the storage operation at the desktop boundary"
)]
pub(super) fn path_error(error: &std::io::Error) -> StoreError {
    match error.kind() {
        ErrorKind::AlreadyExists => StoreError::Exists,
        ErrorKind::NotFound => StoreError::PathMissing,
        ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => StoreError::AccessDenied,
        _ => StoreError::Storage,
    }
}
