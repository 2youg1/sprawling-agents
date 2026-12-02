// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::io::{self, Read};
use std::path::{Path, PathBuf};

use cap_fs_ext::{DirExt, FollowSymlinks, MetadataExt, OpenOptionsFollowExt};
use cap_std::ambient_authority;
use cap_std::fs::{Dir, Metadata, OpenOptions};

use super::RepositoryError;

const REF_BYTES: u64 = 512;
const PACKED_REF_BYTES: u64 = 4 * 1024 * 1024;
const LOCAL_HEADS: &str = "refs/heads/";

pub(super) struct Checkout {
    root: PathBuf,
    git: Dir,
    device: u64,
    git_inode: u64,
}

#[derive(PartialEq, Eq)]
pub(super) struct Revision {
    pub(super) commit: Option<String>,
    reference: Option<String>,
    operation: &'static str,
}

impl Revision {
    pub(super) fn summary(&self) -> String {
        let state = match (&self.commit, &self.reference) {
            (None, _) => "No commit yet",
            (Some(_), None) => "Detached HEAD",
            (Some(_), Some(_)) => "Local branch",
        };
        let commit = self.commit.as_deref().unwrap_or("None");
        format!(
            "Git checkout\nRevision: {commit}\nCheckout state: {state}\nGit operation: {}",
            self.operation
        )
    }
}

impl Checkout {
    pub(super) fn open(path: &Path) -> Result<Self, RepositoryError> {
        if !path.is_absolute() {
            return Err(RepositoryError::Unavailable);
        }
        let root = path.canonicalize().map_err(unavailable)?;
        let directory = Dir::open_ambient_dir(&root, ambient_authority()).map_err(unavailable)?;
        let device = directory.dir_metadata().map_err(unavailable)?.dev();
        let git = scoped_dir(&directory, ".git", device).map_err(unavailable)?;
        let git_inode = git.dir_metadata().map_err(unavailable)?.ino();
        if marker(&git, "reftable", device)? {
            return Err(RepositoryError::Unavailable);
        }
        Ok(Self {
            root,
            git,
            device,
            git_inode,
        })
    }

    pub(super) fn fingerprint(&self, salt: &[u8; 32]) -> [u8; 32] {
        let mut hash = blake3::Hasher::new_keyed(salt);
        hash.update(&self.device.to_be_bytes());
        hash.update(&self.git_inode.to_be_bytes());
        hash.update(self.root.as_os_str().as_encoded_bytes());
        *hash.finalize().as_bytes()
    }

    pub(super) fn revision(&self) -> Result<Revision, RepositoryError> {
        let head = bounded_file(&self.git, "HEAD", self.device, REF_BYTES).map_err(unavailable)?;
        let head = head.trim_end_matches(['\r', '\n']);
        let (commit, reference) = match head.strip_prefix("ref: ") {
            Some(reference) if local_reference(reference) => {
                (self.resolve(reference)?, Some(reference.to_owned()))
            }
            Some(_) => return Err(RepositoryError::Unavailable),
            None => (Some(oid(head)?), None),
        };
        let operation = self.operation()?;
        Ok(Revision {
            commit,
            reference,
            operation,
        })
    }

    fn resolve(&self, reference: &str) -> Result<Option<String>, RepositoryError> {
        match self.loose_reference(reference) {
            Ok(raw) => oid(raw.trim_end_matches(['\r', '\n'])).map(Some),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                self.packed_reference(reference)
            }
            Err(error) => Err(unavailable(error)),
        }
    }

    fn loose_reference(&self, reference: &str) -> io::Result<String> {
        let (parent, leaf) = reference.rsplit_once('/').ok_or_else(invalid_metadata)?;
        let mut directory = self.git.try_clone()?;
        for part in parent.split('/') {
            directory = scoped_dir(&directory, part, self.device)?;
        }
        bounded_file(&directory, leaf, self.device, REF_BYTES)
    }

    fn packed_reference(&self, reference: &str) -> Result<Option<String>, RepositoryError> {
        let packed = match bounded_file(&self.git, "packed-refs", self.device, PACKED_REF_BYTES) {
            Ok(raw) => raw,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(unavailable(error)),
        };
        packed
            .lines()
            .filter(|line| !line.starts_with(['#', '^']))
            .filter_map(|line| line.split_once(' '))
            .find(|(_, name)| *name == reference)
            .map(|(value, _)| oid(value))
            .transpose()
    }

    fn operation(&self) -> Result<&'static str, RepositoryError> {
        let known = [
            ("rebase-apply", "Rebase or patch application"),
            ("rebase-merge", "Rebase"),
            ("MERGE_HEAD", "Merge"),
            ("CHERRY_PICK_HEAD", "Cherry-pick"),
            ("REVERT_HEAD", "Revert"),
            ("BISECT_START", "Bisect"),
        ];
        for (name, label) in known {
            if marker(&self.git, name, self.device)? {
                return Ok(label);
            }
        }
        Ok("None recorded")
    }
}

fn local_reference(reference: &str) -> bool {
    reference.len() <= 256
        && reference.starts_with(LOCAL_HEADS)
        && !reference.contains("..")
        && !reference.contains("@{")
        && reference.split('/').all(|part| {
            !part.is_empty()
                && !part.starts_with('.')
                && !part.ends_with('.')
                && !part.ends_with(".lock")
                && part.chars().all(|character| {
                    !character.is_control()
                        && !character.is_whitespace()
                        && !"~^:?*[\\<>\"|".contains(character)
                })
        })
}

fn oid(value: &str) -> Result<String, RepositoryError> {
    if !matches!(value.len(), 40 | 64) || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(RepositoryError::Unavailable);
    }
    Ok(value.to_ascii_lowercase())
}

fn scoped_dir(directory: &Dir, name: &str, device: u64) -> io::Result<Dir> {
    let directory = directory.open_dir_nofollow(name)?;
    if !local_entry(&directory.dir_metadata()?, device) {
        return Err(invalid_metadata());
    }
    Ok(directory)
}

fn bounded_file(directory: &Dir, name: &str, device: u64, limit: u64) -> io::Result<String> {
    let mut options = OpenOptions::new();
    options.read(true).follow(FollowSymlinks::No);
    #[cfg(unix)]
    {
        use cap_std::fs::OpenOptionsExt as _;
        options.custom_flags(rustix::fs::OFlags::NONBLOCK.bits().cast_signed());
    }
    let listed = directory.symlink_metadata(name)?;
    if !listed.is_file() || !local_entry(&listed, device) {
        return Err(invalid_metadata());
    }
    let file = directory.open_with(name, &options)?;
    let meta = file.metadata()?;
    if !meta.is_file() || !local_entry(&meta, device) || meta.nlink() != 1 || meta.len() > limit {
        return Err(invalid_metadata());
    }
    let mut text = String::new();
    let read = file
        .take(limit.saturating_add(1))
        .read_to_string(&mut text)?;
    if u64::try_from(read).map_or(true, |size| size > limit) {
        return Err(invalid_metadata());
    }
    Ok(text)
}

fn marker(directory: &Dir, name: &str, device: u64) -> Result<bool, RepositoryError> {
    match directory.symlink_metadata(name) {
        Ok(meta) if local_entry(&meta, device) && (meta.is_file() || meta.is_dir()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        _ => Err(RepositoryError::Unavailable),
    }
}

fn local_entry(metadata: &Metadata, device: u64) -> bool {
    #[cfg(windows)]
    {
        use cap_std::fs::MetadataExt as _;
        if metadata.file_attributes() & 0x0400 != 0 {
            return false;
        }
    }
    !metadata.file_type().is_symlink() && metadata.dev() == device
}

fn unavailable(_: io::Error) -> RepositoryError {
    RepositoryError::Unavailable
}

fn invalid_metadata() -> io::Error {
    io::Error::from(io::ErrorKind::InvalidData)
}
