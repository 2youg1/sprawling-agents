// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::ops::Deref;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};

use super::{ProjectStore, StoreError, database};
use crate::identity::ProjectPublicKey;

const ANCHOR_LIMIT: u64 = 1024;

pub struct LocalProjectTrust {
    pub(super) dir: PathBuf,
}

impl LocalProjectTrust {
    pub fn open_default() -> Result<Self, StoreError> {
        Self::in_directory(state_base()?.join("kasanagi").join("project-authority"))
    }

    fn in_directory(dir: PathBuf) -> Result<Self, StoreError> {
        if !dir.is_absolute() {
            return Err(StoreError::TrustUnavailable);
        }
        private_directory(&dir)?;
        let dir = dir
            .canonicalize()
            .map_err(|_| StoreError::TrustUnavailable)?;
        Ok(Self { dir })
    }

    #[cfg(test)]
    pub(crate) fn in_test_directory(dir: &Path) -> Result<Self, StoreError> {
        Self::in_directory(dir.to_path_buf())
    }

    pub(super) fn check_separate(&self, path: &Path) -> Result<(), StoreError> {
        let database = path
            .canonicalize()
            .map_err(|_| StoreError::TrustUnavailable)?;
        if database.starts_with(&self.dir) {
            return Err(StoreError::TrustUnavailable);
        }
        Ok(())
    }

    pub(super) fn bind(
        &self,
        device: ProjectPublicKey,
        current: Checkpoint,
    ) -> Result<Anchor, StoreError> {
        let (path, lock) = self.lock(device)?;
        if path.symlink_metadata().is_ok() {
            return Err(StoreError::TrustUnavailable);
        }
        let mut anchor = Anchor {
            path,
            _lock: lock,
            state: AnchorState {
                committed: current,
                prepared: None,
                erased: false,
            },
        };
        anchor.persist()?;
        Ok(anchor)
    }

    pub(super) fn load(
        &self,
        device: ProjectPublicKey,
        current: Checkpoint,
    ) -> Result<Anchor, StoreError> {
        let mut anchor = self.read(device)?;
        if anchor.state.erased {
            return Err(StoreError::TrustErased);
        }
        if current != anchor.state.prepared.unwrap_or(anchor.state.committed) {
            return Err(StoreError::TrustMismatch);
        }
        if anchor.state.prepared.is_some() {
            anchor.finish(current)?;
        }
        Ok(anchor)
    }

    pub(super) fn load_erased(&self, device: ProjectPublicKey) -> Result<Anchor, StoreError> {
        let anchor = self.read(device)?;
        if !anchor.state.erased {
            return Err(StoreError::TrustUnavailable);
        }
        Ok(anchor)
    }

    pub(super) fn hold_cache(&self, device: ProjectPublicKey) -> Result<File, StoreError> {
        let (path, lock) = self.lock(device)?;
        match fs::symlink_metadata(&path) {
            Ok(_) if read_state(&path)?.erased => Err(StoreError::TrustErased),
            Ok(_) => Ok(lock),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(lock),
            Err(_) => Err(StoreError::TrustUnavailable),
        }
    }

    pub(super) fn read(&self, device: ProjectPublicKey) -> Result<Anchor, StoreError> {
        let (path, lock) = self.lock(device)?;
        let state = read_state(&path)?;
        Ok(Anchor {
            path,
            _lock: lock,
            state,
        })
    }

    fn lock(&self, device: ProjectPublicKey) -> Result<(PathBuf, File), StoreError> {
        let name = device.fingerprint();
        let mut path = self.dir.join(name);
        let lock_path = path.with_extension("lock");
        if lock_path
            .symlink_metadata()
            .is_ok_and(|found| !found.is_file())
        {
            return Err(StoreError::TrustUnavailable);
        }
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)
            .map_err(|_| StoreError::TrustUnavailable)?;
        lock.try_lock().map_err(|_| StoreError::Busy)?;
        path.set_extension("anchor");
        Ok((path, lock))
    }
}

fn read_state(path: &Path) -> Result<AnchorState, StoreError> {
    let metadata = path
        .symlink_metadata()
        .map_err(|_| StoreError::TrustUnavailable)?;
    if !metadata.is_file() || metadata.len() > ANCHOR_LIMIT {
        return Err(StoreError::TrustUnavailable);
    }
    let bytes = fs::read(path).map_err(|_| StoreError::TrustUnavailable)?;
    serde_json::from_slice(&bytes).map_err(|_| StoreError::TrustUnavailable)
}

pub(super) enum AuthorityAccess {
    CacheOnly,
    GuardedCache { _lock: File },
    Live,
    Anchored(Anchor),
    Erasing(Anchor),
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Checkpoint {
    generation: u64,
    nonce: [u8; 16],
}

impl Checkpoint {
    pub(super) fn initial() -> Result<Self, StoreError> {
        Ok(Self {
            generation: 0,
            nonce: database::random_id()?.to_be_bytes(),
        })
    }

    pub(super) fn read(db: &Connection) -> Result<Self, StoreError> {
        Ok(db.query_row(
            "SELECT generation, nonce FROM independent_checkpoint WHERE singleton=1",
            [],
            |row| {
                Ok(Self {
                    generation: database::version(row, 0)?,
                    nonce: database::fixed(row, 1)?,
                })
            },
        )?)
    }

    pub(super) fn install(self, db: &Connection) -> Result<(), StoreError> {
        db.execute(
            "INSERT INTO independent_checkpoint VALUES (1, ?1, ?2)",
            params![self.generation.to_be_bytes(), self.nonce],
        )?;
        Ok(())
    }

    fn next(self) -> Result<Self, StoreError> {
        Ok(Self {
            generation: self
                .generation
                .checked_add(1)
                .ok_or(StoreError::RevisionExhausted)?,
            nonce: database::random_id()?.to_be_bytes(),
        })
    }

    fn write(self, db: &Connection) -> Result<(), StoreError> {
        if db.execute(
            "UPDATE independent_checkpoint SET generation=?1, nonce=?2 WHERE singleton=1",
            params![self.generation.to_be_bytes(), self.nonce],
        )? != 1
        {
            return Err(StoreError::TrustMismatch);
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AnchorState {
    committed: Checkpoint,
    prepared: Option<Checkpoint>,
    erased: bool,
}

pub(super) struct Anchor {
    path: PathBuf,
    _lock: File,
    state: AnchorState,
}

impl Anchor {
    pub(super) fn belongs_to(&self, trust: &LocalProjectTrust) -> bool {
        self.path.parent() == Some(trust.dir.as_path())
    }

    pub(super) fn is_erased(&self) -> bool {
        self.state.erased
    }

    fn prepare(&mut self, next: Checkpoint) -> Result<(), StoreError> {
        if self.state.erased || self.state.prepared.is_some() {
            return Err(StoreError::TrustUnavailable);
        }
        self.state.prepared = Some(next);
        self.persist()
    }

    fn finish(&mut self, next: Checkpoint) -> Result<(), StoreError> {
        self.state.committed = next;
        self.state.prepared = None;
        self.persist()
    }

    pub(super) fn erase(&mut self) -> Result<(), StoreError> {
        self.state.erased = true;
        self.persist()
    }

    fn persist(&mut self) -> Result<(), StoreError> {
        let dir = self.path.parent().ok_or(StoreError::TrustUnavailable)?;
        let mut staged =
            tempfile::NamedTempFile::new_in(dir).map_err(|_| StoreError::TrustUnavailable)?;
        serde_json::to_writer(&mut staged, &self.state)
            .map_err(|_| StoreError::TrustUnavailable)?;
        staged
            .as_file_mut()
            .flush()
            .map_err(|_| StoreError::TrustUnavailable)?;
        staged
            .as_file()
            .sync_all()
            .map_err(|_| StoreError::TrustUnavailable)?;
        staged
            .persist(&self.path)
            .map_err(|_| StoreError::TrustUnavailable)?;
        sync_directory(dir)
    }
}

pub(crate) struct TrustedTransaction<'a> {
    pub(super) db: Transaction<'a>,
    pub(super) access: &'a mut AuthorityAccess,
    pub(super) usable: &'a mut bool,
}

impl<'a> Deref for TrustedTransaction<'a> {
    type Target = Transaction<'a>;

    fn deref(&self) -> &Self::Target {
        &self.db
    }
}

impl TrustedTransaction<'_> {
    pub(crate) fn require_anchored(&self) -> Result<(), StoreError> {
        if matches!(self.access, AuthorityAccess::Anchored(_)) {
            Ok(())
        } else {
            Err(StoreError::AuthorityRequired)
        }
    }

    pub(crate) fn commit(self) -> Result<(), StoreError> {
        let Self { db, access, usable } = self;
        let result = match access {
            AuthorityAccess::Anchored(anchor) => anchored_commit(db, anchor),
            AuthorityAccess::Live => live_commit(db),
            AuthorityAccess::CacheOnly
            | AuthorityAccess::GuardedCache { .. }
            | AuthorityAccess::Erasing(_) => {
                return Err(StoreError::AuthorityRequired);
            }
        };
        if result.is_err() {
            *usable = false;
            return Err(StoreError::ReopenRequired);
        }
        Ok(())
    }
}

fn live_commit(db: Transaction<'_>) -> Result<(), StoreError> {
    Checkpoint::read(&db)?.next()?.write(&db)?;
    Ok(db.commit()?)
}

fn anchored_commit(db: Transaction<'_>, anchor: &mut Anchor) -> Result<(), StoreError> {
    let checkpoint = Checkpoint::read(&db)?;
    if checkpoint != anchor.state.committed {
        return Err(StoreError::TrustMismatch);
    }
    let next = checkpoint.next()?;
    next.write(&db)?;
    anchor.prepare(next)?;
    db.commit()?;
    anchor.finish(next)
}

impl ProjectStore {
    pub fn establish_trust(&mut self, trust: &LocalProjectTrust) -> Result<(), StoreError> {
        self.ready()?;
        if !matches!(self.access, AuthorityAccess::Live) {
            return Err(StoreError::AuthorityRequired);
        }
        self.check_trust_path(trust)?;
        let checkpoint = Checkpoint::read(&self.conn)?;
        self.access = AuthorityAccess::Anchored(trust.bind(self.device(), checkpoint)?);
        Ok(())
    }

    pub(super) fn check_trust_path(&self, trust: &LocalProjectTrust) -> Result<(), StoreError> {
        let path = self.conn.path().ok_or(StoreError::TrustUnavailable)?;
        trust.check_separate(Path::new(path))
    }

    pub(super) fn revoke_trust_for_erase(&mut self) -> Result<(), StoreError> {
        match &mut self.access {
            AuthorityAccess::Anchored(anchor) | AuthorityAccess::Erasing(anchor) => anchor.erase(),
            AuthorityAccess::Live => Ok(()),
            AuthorityAccess::CacheOnly | AuthorityAccess::GuardedCache { .. } => {
                Err(StoreError::AuthorityRequired)
            }
        }
    }
}

#[cfg(windows)]
fn state_base() -> Result<PathBuf, StoreError> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or(StoreError::TrustUnavailable)
}

#[cfg(target_os = "macos")]
fn state_base() -> Result<PathBuf, StoreError> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join("Library/Application Support"))
        .ok_or(StoreError::TrustUnavailable)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn state_base() -> Result<PathBuf, StoreError> {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .map(|home| home.join(".local").join("state"))
        })
        .ok_or(StoreError::TrustUnavailable)
}

#[cfg(unix)]
fn private_directory(path: &Path) -> Result<(), StoreError> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
        .map_err(|_| StoreError::TrustUnavailable)?;
    let meta = path
        .symlink_metadata()
        .map_err(|_| StoreError::TrustUnavailable)?;
    if !meta.is_dir() || meta.permissions().mode() & 0o077 != 0 {
        return Err(StoreError::TrustUnavailable);
    }
    Ok(())
}

#[cfg(windows)]
fn private_directory(path: &Path) -> Result<(), StoreError> {
    fs::create_dir_all(path).map_err(|_| StoreError::TrustUnavailable)?;
    let meta = path
        .symlink_metadata()
        .map_err(|_| StoreError::TrustUnavailable)?;
    if !meta.is_dir() {
        return Err(StoreError::TrustUnavailable);
    }
    Ok(())
}

#[cfg(unix)]
pub(super) fn sync_directory(path: &Path) -> Result<(), StoreError> {
    File::open(path)
        .and_then(|directory| directory.sync_all())
        .map_err(|_| StoreError::TrustUnavailable)
}

#[cfg(windows)]
pub(super) fn sync_directory(_path: &Path) -> Result<(), StoreError> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use secrecy::SecretString;

    #[test]
    fn recovery_accepts_only_the_database_that_committed_a_prepared_checkpoint()
    -> Result<(), StoreError> {
        let dir = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
        let trust = LocalProjectTrust::in_test_directory(&dir.path().join("authority"))?;
        let passphrase = SecretString::from("提交检查点用的测试口令");
        for sqlite_commits in [true, false] {
            let path = dir.path().join(sqlite_commits.to_string());
            let mut store = ProjectStore::create_with_trust(&path, &passphrase, &trust)?;
            let AuthorityAccess::Anchored(anchor) = &mut store.access else {
                return Err(StoreError::TrustUnavailable);
            };
            let tx = store.conn.transaction()?;
            let next = Checkpoint::read(&tx)?.next()?;
            next.write(&tx)?;
            anchor.prepare(next)?;
            if sqlite_commits {
                tx.commit()?;
            } else {
                tx.rollback()?;
            }
            drop(store);
            if sqlite_commits {
                let reopened = ProjectStore::open_with_trust(&path, &passphrase, &trust)?;
                assert!(!reopened.is_cache_only());
            } else {
                assert!(matches!(
                    ProjectStore::open_with_trust(&path, &passphrase, &trust),
                    Err(StoreError::TrustMismatch),
                ));
                assert!(ProjectStore::open(&path, &passphrase)?.is_cache_only());
            }
        }
        Ok(())
    }
}
