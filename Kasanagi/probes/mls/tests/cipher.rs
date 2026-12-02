// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::error::Error;
use std::fmt::Write;
use std::fs;
use std::path::Path;

use openmls::prelude::{
    BasicCredential, Ciphersuite, CredentialWithKey, GroupId, MlsGroup, MlsGroupCreateConfig,
};
use openmls_libcrux_crypto::{CryptoProvider, Provider};
use openmls_traits::{OpenMlsProvider, random::OpenMlsRand};
use rusqlite::{Connection, ErrorCode, OptionalExtension, params};

mod support;
use support::TestSigner;

const RFC_9420_SUITE: u16 = 0x0001;
const MAIN_MARKER: &[u8] = "初次登记的本地草稿标记".as_bytes();
const WAL_MARKER: &[u8] = "写入日志的另一份草稿标记".as_bytes();
const OTHER_MARKER: &[u8] = "另一个项目的独立草稿标记".as_bytes();
const WAL_HEADER_BYTES: u64 = 32;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

fn load_provider(conn: &Connection) -> rusqlite::Result<Provider> {
    let provider = Provider::new().map_err(|_| rusqlite::Error::InvalidQuery)?;
    let mut statement = conn.prepare("SELECT key, value FROM mls_storage ORDER BY key")?;
    let entries = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    *provider
        .storage()
        .values
        .write()
        .map_err(|_| rusqlite::Error::InvalidQuery)? = entries;
    Ok(provider)
}

fn save_provider(conn: &Connection, provider: &Provider) -> TestResult {
    let storage = provider
        .storage()
        .values
        .read()
        .map_err(|_| "lock MLS test provider")?;
    conn.execute("DELETE FROM mls_storage", [])?;
    let mut insert = conn.prepare("INSERT INTO mls_storage (key, value) VALUES (?1, ?2)")?;
    for (key, value) in storage.iter() {
        insert.execute(params![key, value])?;
    }
    Ok(())
}

fn storage_key(crypto: &CryptoProvider) -> TestResult<String> {
    let random = crypto.random_array::<32>()?;
    let mut key = String::from("x'");
    for byte in random {
        write!(&mut key, "{byte:02x}")?;
    }
    key.push('\'');
    Ok(key)
}

fn keyed(path: &Path, key: &str) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.key(None::<&str>, key.as_bytes(), false)?;
    Ok(conn)
}

fn setup(conn: &mut Connection) -> TestResult {
    conn.execute(
        "CREATE TABLE mls_storage (key BLOB PRIMARY KEY, value BLOB NOT NULL)",
        [],
    )?;
    conn.execute(
        "CREATE TABLE drafts (group_id BLOB PRIMARY KEY, body BLOB NOT NULL)",
        [],
    )?;
    let journal: String =
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    assert_eq!(journal, "wal");
    conn.pragma_update(None, "wal_autocheckpoint", 0)?;
    Ok(())
}

fn draft_with_group(conn: &Connection, id: &GroupId, marker: &[u8]) -> TestResult {
    let provider = load_provider(conn)?;
    let suite = Ciphersuite::try_from(RFC_9420_SUITE)?;
    let signer = TestSigner::new()?;
    let credential = CredentialWithKey {
        credential: BasicCredential::new(marker.to_vec()).into(),
        signature_key: signer.to_public_vec().into(),
    };
    MlsGroup::new_with_group_id(
        &provider,
        &signer,
        &MlsGroupCreateConfig::builder().ciphersuite(suite).build(),
        id.clone(),
        credential,
    )?;
    save_provider(conn, &provider)?;
    conn.execute(
        "INSERT INTO drafts VALUES (?1, ?2)",
        params![id.as_slice(), marker],
    )?;
    Ok(())
}

fn stored_draft(conn: &Connection, id: &GroupId) -> rusqlite::Result<Option<Vec<u8>>> {
    conn.query_row(
        "SELECT body FROM drafts WHERE group_id = ?1",
        [id.as_slice()],
        |row| row.get(0),
    )
    .optional()
}

fn stored_group(conn: &Connection, id: &GroupId) -> rusqlite::Result<Option<MlsGroup>> {
    let provider = load_provider(conn)?;
    MlsGroup::load(provider.storage(), id).map_err(|_| rusqlite::Error::InvalidQuery)
}

fn assert_record(conn: &Connection, id: &GroupId, marker: &[u8]) -> TestResult {
    let group = stored_group(conn, id)?.expect("reload OpenMLS state from the keyed database");
    assert_eq!(group.credential()?.serialized_content(), marker);
    assert_eq!(stored_draft(conn, id)?.as_deref(), Some(marker));
    Ok(())
}

fn assert_wrong_key(path: &Path, wrong_key: &str, id: &GroupId) -> TestResult {
    let wrong = keyed(path, wrong_key)?;
    assert!(
        matches!(stored_group(&wrong, id), Err(error) if error.sqlite_error_code() == Some(ErrorCode::NotADatabase))
    );
    Ok(())
}

fn assert_encrypted(path: &Path) -> TestResult {
    let bytes = fs::read(path)?;
    assert!(
        !bytes.is_empty(),
        "{} must contain stored bytes",
        path.display()
    );
    for marker in [
        b"SQLite format 3\0".as_slice(),
        MAIN_MARKER,
        WAL_MARKER,
        OTHER_MARKER,
    ] {
        assert!(
            !bytes.windows(marker.len()).any(|window| window == marker),
            "unexpected cleartext in {}",
            path.display()
        );
    }
    Ok(())
}

#[test]
fn encrypted_projects_use_the_mls_provider_and_share_a_transaction() -> TestResult {
    let dir = tempfile::tempdir()?;
    let first_path = dir.path().join("first.db");
    let other_path = dir.path().join("other.db");
    let backup_path = dir.path().join("backup.db");
    let crypto = CryptoProvider::new()?;
    let first_key = storage_key(&crypto)?;
    let other_key = storage_key(&crypto)?;
    let backup_key = storage_key(&crypto)?;
    assert!(first_key != other_key && first_key != backup_key && other_key != backup_key);
    let mut first = keyed(&first_path, &first_key)?;
    let mut other = keyed(&other_path, &other_key)?;
    let version: String = first.pragma_query_value(None, "cipher_version", |row| row.get(0))?;
    assert!(
        version.starts_with("4."),
        "unexpected SQLCipher version {version}"
    );
    assert!(rusqlite::version_number() >= 3_054_000);
    println!("SQLCipher {version}, SQLite {}", rusqlite::version());
    setup(&mut first)?;
    setup(&mut other)?;

    let main_id = GroupId::random(&crypto);
    let first_tx = first.transaction()?;
    draft_with_group(&first_tx, &main_id, MAIN_MARKER)?;
    first_tx.commit()?;
    let checkpoint: (i64, i64, i64) =
        first.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
    assert_eq!(checkpoint, (0, 0, 0));

    let wal_id = GroupId::random(&crypto);
    let wal_tx = first.transaction()?;
    draft_with_group(&wal_tx, &wal_id, WAL_MARKER)?;
    wal_tx.commit()?;

    let rolled_back = GroupId::random(&crypto);
    let rolled_back_tx = first.transaction()?;
    draft_with_group(&rolled_back_tx, &rolled_back, WAL_MARKER)?;
    rolled_back_tx.rollback()?;
    assert!(stored_group(&first, &rolled_back)?.is_none());
    assert!(stored_draft(&first, &rolled_back)?.is_none());

    let other_id = GroupId::random(&crypto);
    let other_tx = other.transaction()?;
    draft_with_group(&other_tx, &other_id, OTHER_MARKER)?;
    other_tx.commit()?;

    assert_record(&keyed(&first_path, &first_key)?, &main_id, MAIN_MARKER)?;
    assert_record(&keyed(&first_path, &first_key)?, &wal_id, WAL_MARKER)?;
    assert_record(&keyed(&other_path, &other_key)?, &other_id, OTHER_MARKER)?;
    assert!(stored_group(&first, &other_id)?.is_none());
    assert!(stored_group(&other, &main_id)?.is_none());
    assert_wrong_key(&first_path, &other_key, &main_id)?;
    assert_wrong_key(&other_path, &first_key, &other_id)?;

    first.execute(
        "ATTACH DATABASE ?1 AS backup KEY ?2",
        params![
            backup_path.to_str().expect("UTF-8 backup path"),
            &backup_key
        ],
    )?;
    first.query_row("SELECT sqlcipher_export('backup')", [], |_| Ok(()))?;
    first.execute_batch("DETACH DATABASE backup")?;
    let backup = keyed(&backup_path, &backup_key)?;
    assert_record(&backup, &main_id, MAIN_MARKER)?;
    assert_record(&backup, &wal_id, WAL_MARKER)?;
    assert!(stored_group(&backup, &other_id)?.is_none());
    assert_wrong_key(&backup_path, &first_key, &main_id)?;

    let first_wal = dir.path().join("first.db-wal");
    let other_wal = dir.path().join("other.db-wal");
    assert!(first_wal.metadata()?.len() > WAL_HEADER_BYTES);
    assert!(other_wal.metadata()?.len() > WAL_HEADER_BYTES);
    assert_encrypted(&first_path)?;
    assert_encrypted(&first_wal)?;
    assert_encrypted(&other_path)?;
    assert_encrypted(&other_wal)?;
    assert_encrypted(&backup_path)?;
    Ok(())
}
