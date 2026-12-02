// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

use aws_lc_rs::{pbkdf2, rand};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};

use super::trust::sync_directory;
use super::{AuthorityAccess, LocalProjectTrust, ProjectStore, StoreError, database};
use crate::identity::{ProjectId, ProjectPublicKey};

const RECORD_LIMIT: u64 = 1024;
const MIN_CODE_BYTES: usize = 16;
const MAX_CODE_BYTES: usize = 1024;
const PBKDF2_ITERATIONS: NonZeroU32 = NonZeroU32::MIN.saturating_add(599_999);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DuressOutcome {
    NotMatched,
    Erased,
    CutoffOnly,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Enrollment {
    project: [u8; 32],
    device: [u8; 32],
    file: [u8; 32],
    salt: [u8; 32],
    verifier: [u8; 32],
}

impl Enrollment {
    fn device(&self) -> ProjectPublicKey {
        ProjectPublicKey::from_stored_bytes(ProjectId::from_stored_bytes(self.project), self.device)
    }

    fn matches(&self, code: &SecretString) -> bool {
        valid_code(code)
            && pbkdf2::verify(
                pbkdf2::PBKDF2_HMAC_SHA256,
                PBKDF2_ITERATIONS,
                &self.salt,
                code.expose_secret().as_bytes(),
                &self.verifier,
            )
            .is_ok()
    }
}

impl ProjectStore {
    pub fn enroll_duress(
        &self,
        trust: &LocalProjectTrust,
        normal: &SecretString,
        code: &SecretString,
    ) -> Result<(), StoreError> {
        self.require_current_authority()?;
        self.check_local_member()?;
        self.check_trust_path(trust)?;
        if !matches!(&self.access, AuthorityAccess::Anchored(anchor) if anchor.belongs_to(trust)) {
            return Err(StoreError::TrustUnavailable);
        }
        if !valid_code(code) || normal.expose_secret() == code.expose_secret() {
            return Err(StoreError::InvalidDuressPhrase);
        }
        if unlock_proof(&self.instance, normal) != *self.unlock_proof {
            return Err(StoreError::BadPassphraseOrFormat);
        }
        let path = Path::new(self.conn.path().ok_or(StoreError::TrustUnavailable)?);
        let path = scoped_path(path)?;
        let file = target_fingerprint(&path)?;
        if !matches!(&self.file_proof, Ok(bound) if *bound == file) {
            return Err(StoreError::DuressTargetChanged);
        }
        let record_path = record_path(trust, &path);
        if read_enrollment(&record_path)?.is_some_and(|old| old.device() != self.device()) {
            return Err(StoreError::DuressTargetChanged);
        }
        let mut enrollment = Enrollment {
            project: *self.project().as_bytes(),
            device: *self.device().as_bytes(),
            file,
            salt: [0; 32],
            verifier: [0; 32],
        };
        rand::fill(&mut enrollment.salt).map_err(|_| StoreError::Storage)?;
        pbkdf2::derive(
            pbkdf2::PBKDF2_HMAC_SHA256,
            PBKDF2_ITERATIONS,
            &enrollment.salt,
            code.expose_secret().as_bytes(),
            &mut enrollment.verifier,
        );
        let mut staged = tempfile::NamedTempFile::new_in(&trust.dir)
            .map_err(|_| StoreError::TrustUnavailable)?;
        serde_json::to_writer(&mut staged, &enrollment)
            .map_err(|_| StoreError::TrustUnavailable)?;
        staged
            .as_file()
            .sync_all()
            .map_err(|_| StoreError::TrustUnavailable)?;
        staged
            .persist(record_path)
            .map_err(|_| StoreError::TrustUnavailable)?;
        sync_directory(&trust.dir)
    }
}

impl LocalProjectTrust {
    pub fn apply_duress(
        &self,
        path: &Path,
        code: &SecretString,
    ) -> Result<DuressOutcome, StoreError> {
        if !valid_code(code) {
            return Ok(DuressOutcome::NotMatched);
        }
        let path = scoped_path(path)?;
        let entry = record_path(self, &path);
        let Some(initial) = read_enrollment(&entry)? else {
            return Ok(DuressOutcome::NotMatched);
        };
        if !initial.matches(code) {
            return Ok(DuressOutcome::NotMatched);
        }
        let mut anchor = self.read(initial.device())?;
        let enrollment = read_enrollment(&entry)?.ok_or(StoreError::TrustUnavailable)?;
        if enrollment.device() != initial.device() || enrollment.verifier != initial.verifier {
            return Err(StoreError::TrustUnavailable);
        }
        let (mut target, writable) = match verified_regular_file(&path, true) {
            Ok(file) => (file, true),
            Err(_) => (verified_regular_file(&path, false)?, false),
        };
        let empty = target.metadata().map_err(|_| StoreError::Storage)?.len() == 0;
        if !(empty && anchor.is_erased()) && file_fingerprint(&mut target)? != enrollment.file {
            return Err(StoreError::DuressTargetChanged);
        }
        anchor.erase()?;
        if (!empty && !writable)
            || (writable && target.set_len(0).and_then(|()| target.sync_all()).is_err())
            || !journals_absent(&path)
        {
            return Ok(DuressOutcome::CutoffOnly);
        }
        Ok(DuressOutcome::Erased)
    }
}

fn valid_code(code: &SecretString) -> bool {
    let phrase = code.expose_secret();
    (MIN_CODE_BYTES..=MAX_CODE_BYTES).contains(&phrase.len()) && !phrase.contains('\0')
}

pub(super) fn unlock_proof(instance: &[u8; 32], normal: &SecretString) -> blake3::Hash {
    blake3::keyed_hash(instance, normal.expose_secret().as_bytes())
}

pub(super) fn target_fingerprint(path: &Path) -> Result<[u8; 32], StoreError> {
    file_fingerprint(&mut verified_regular_file(path, false)?)
}

fn scoped_path(path: &Path) -> Result<PathBuf, StoreError> {
    let absolute = std::path::absolute(path).map_err(|error| database::path_error(&error))?;
    let name = absolute.file_name().ok_or(StoreError::PathMissing)?;
    let parent = absolute.parent().ok_or(StoreError::PathMissing)?;
    Ok(parent
        .canonicalize()
        .map_err(|error| database::path_error(&error))?
        .join(name))
}

fn record_path(trust: &LocalProjectTrust, database: &Path) -> PathBuf {
    let digest = blake3::derive_key(
        "Kasanagi duress Project path version 1",
        database.as_os_str().as_encoded_bytes(),
    );
    trust
        .dir
        .join(format!("{}.duress", blake3::Hash::from_bytes(digest)))
}

fn read_enrollment(path: &Path) -> Result<Option<Enrollment>, StoreError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() && meta.len() <= RECORD_LIMIT => (),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Ok(_) | Err(_) => return Err(StoreError::TrustUnavailable),
    }
    let file = File::open(path).map_err(|_| StoreError::TrustUnavailable)?;
    let mut bytes = Vec::new();
    file.take(RECORD_LIMIT)
        .read_to_end(&mut bytes)
        .map_err(|_| StoreError::TrustUnavailable)?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|_| StoreError::TrustUnavailable)
}

fn verified_regular_file(path: &Path, write: bool) -> Result<File, StoreError> {
    if !path
        .symlink_metadata()
        .is_ok_and(|metadata| metadata.is_file())
    {
        return Err(StoreError::DuressTargetChanged);
    }
    let file = OpenOptions::new()
        .read(true)
        .write(write)
        .open(path)
        .map_err(|_| StoreError::DuressTargetChanged)?;
    let meta = file
        .metadata()
        .map_err(|_| StoreError::DuressTargetChanged)?;
    if !meta.is_file() {
        return Err(StoreError::DuressTargetChanged);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.nlink() != 1 {
            return Err(StoreError::DuressTargetChanged);
        }
    }
    Ok(file)
}

fn file_fingerprint(file: &mut File) -> Result<[u8; 32], StoreError> {
    let mut salt = [0_u8; 16];
    file.read_exact(&mut salt)
        .map_err(|_| StoreError::DuressTargetChanged)?;
    let mut hash = blake3::Hasher::new_derive_key("Kasanagi duress SQLCipher file version 1");
    hash.update(&salt);
    let meta = file
        .metadata()
        .map_err(|_| StoreError::DuressTargetChanged)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        hash.update(&meta.dev().to_be_bytes());
        hash.update(&meta.ino().to_be_bytes());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        hash.update(&meta.creation_time().to_be_bytes());
    }
    Ok(*hash.finalize().as_bytes())
}

fn journals_absent(path: &Path) -> bool {
    ["-wal", "-shm", "-journal"].iter().all(|suffix| {
        let mut journal = path.as_os_str().to_owned();
        journal.push(suffix);
        matches!(fs::symlink_metadata(journal), Err(error) if error.kind() == ErrorKind::NotFound)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project_store::BackupNotes;

    #[test]
    fn enrolled_code_erases_only_the_bound_store_and_revokes_older_local_copies()
    -> Result<(), StoreError> {
        let directory = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
        let trust = LocalProjectTrust::in_test_directory(&directory.path().join("trust"))?;
        let original = directory.path().join("project.db");
        let copied = directory.path().join("old-copy.db");
        let neighbor = directory.path().join("other.db");
        let backup = directory.path().join("original.backup");
        let restore = directory.path().join("restored.db");
        let normal = SecretString::from("a synthetic fixture normal phrase");
        let code = SecretString::from("a synthetic fixture emergency phrase");
        let backup_passphrase = SecretString::from("a synthetic fixture backup phrase");

        let mut project = ProjectStore::create_with_trust(&original, &normal, &trust)?;
        let other = ProjectStore::create_with_trust(&neighbor, &normal, &trust)?;
        let other_device = other.device();
        drop(other);
        project.create_plan("Encrypted before cut-off")?;
        project.export_backup(&backup, &backup_passphrase, BackupNotes::Exclude)?;
        assert!(matches!(
            project.enroll_duress(&trust, &normal, &normal),
            Err(StoreError::InvalidDuressPhrase),
        ));
        project.enroll_duress(&trust, &normal, &code)?;
        assert!(matches!(
            trust.apply_duress(&original, &code),
            Err(StoreError::Busy)
        ));
        drop(project);
        fs::copy(&original, &copied).map_err(|_| StoreError::Storage)?;
        let before = fs::read(&original).map_err(|_| StoreError::Storage)?;
        assert_eq!(
            trust.apply_duress(&neighbor, &code)?,
            DuressOutcome::NotMatched
        );
        assert_eq!(
            trust.apply_duress(&copied, &code)?,
            DuressOutcome::NotMatched
        );
        assert_eq!(
            trust.apply_duress(&original, &normal)?,
            DuressOutcome::NotMatched
        );
        assert_eq!(
            fs::read(&original).map_err(|_| StoreError::Storage)?,
            before
        );

        fs::rename(&original, &restore).map_err(|_| StoreError::Storage)?;
        fs::copy(&neighbor, &original).map_err(|_| StoreError::Storage)?;
        assert!(matches!(
            trust.apply_duress(&original, &code),
            Err(StoreError::DuressTargetChanged)
        ));
        let replacement = ProjectStore::open_with_trust(&original, &normal, &trust)?;
        assert_eq!(replacement.device(), other_device);
        drop(replacement);
        fs::remove_file(&original).map_err(|_| StoreError::Storage)?;
        fs::rename(&restore, &original).map_err(|_| StoreError::Storage)?;

        assert_eq!(trust.apply_duress(&original, &code)?, DuressOutcome::Erased);
        assert_eq!(
            fs::metadata(&original)
                .map_err(|_| StoreError::Storage)?
                .len(),
            0
        );
        assert_eq!(trust.apply_duress(&original, &code)?, DuressOutcome::Erased);
        assert!(matches!(
            ProjectStore::open_with_trust(&copied, &normal, &trust),
            Err(StoreError::TrustErased)
        ));
        assert!(matches!(
            ProjectStore::open_cached_with_trust(&copied, &normal, &trust),
            Err(StoreError::TrustErased)
        ));
        assert!(matches!(
            trust.restore_backup(&backup, &restore, &backup_passphrase, &normal),
            Err(StoreError::TrustErased)
        ));
        assert!(!restore.exists());
        assert_eq!(
            ProjectStore::open_with_trust(&neighbor, &normal, &trust)?.device(),
            other_device
        );

        let independent =
            LocalProjectTrust::in_test_directory(&directory.path().join("independent"))?;
        let recovered =
            independent.restore_backup(&backup, &restore, &backup_passphrase, &normal)?;
        let plans = recovered.list_plans()?;
        let [plan] = plans.as_slice() else {
            return Err(StoreError::Storage);
        };
        assert_eq!(plan.title, "Encrypted before cut-off");
        Ok(())
    }

    #[test]
    fn unexpected_journal_is_preserved_and_cutoff_remains_permanent() -> Result<(), StoreError> {
        let directory = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
        let trust = LocalProjectTrust::in_test_directory(&directory.path().join("trust"))?;
        let path = directory.path().join("project.db");
        let journal = directory.path().join("project.db-wal");
        let normal = SecretString::from("a separate synthetic normal phrase");
        let code = SecretString::from("a separate synthetic emergency phrase");
        let project = ProjectStore::create_with_trust(&path, &normal, &trust)?;
        let device = project.device();
        project.enroll_duress(&trust, &normal, &code)?;
        drop(project);
        fs::write(&journal, b"unrelated bytes").map_err(|_| StoreError::Storage)?;
        assert_eq!(trust.apply_duress(&path, &code)?, DuressOutcome::CutoffOnly);
        assert_eq!(
            fs::read(&journal).map_err(|_| StoreError::Storage)?,
            b"unrelated bytes"
        );
        assert!(matches!(
            trust.hold_cache(device),
            Err(StoreError::TrustErased)
        ));
        Ok(())
    }
}
