// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use secrecy::SecretString;
use thiserror::Error;

mod archive;
mod lane;

#[cfg(test)]
mod tests;

pub const LEGACY_VERSION: &str = "0.0.1-Pre-alpha-260913";

pub struct LegacyPreview {
    entries: Vec<LegacyEntry>,
    author: [u8; 32],
}

pub struct LegacyEntry {
    height: u64,
    bytes: Vec<u8>,
    source: [u8; 32],
}

impl LegacyEntry {
    #[must_use]
    pub fn height(&self) -> u64 {
        self.height
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub(crate) fn source(&self) -> &[u8; 32] {
        &self.source
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LegacyError {
    #[error("legacy.unlock: enter the 64-digit hexadecimal key from the old export")]
    MissingUnlock,
    #[error("legacy.archive_auth: the old export and its recovery key do not authenticate")]
    ArchiveAuthentication,
    #[error("legacy.format: use a version 4 export from the supported standalone release")]
    Format,
    #[error(
        "legacy.inputs: select the old export and a readable local copy of its relay directory"
    )]
    Input,
    #[error(
        "legacy.channel: select a retained channel with a verified reader checkpoint in the old export"
    )]
    UnsupportedChannel,
    #[error("legacy.limit: the legacy source exceeds the offline import limit")]
    Limit,
    #[error(
        "legacy.history: the relay copy lacks a complete history through the old reader checkpoint"
    )]
    IncompleteHistory,
    #[error("legacy.proof: the old stream fails authentication against its preserved checkpoint")]
    Verification,
}

impl LegacyPreview {
    pub fn read_backup(
        backup: &Path,
        recovery: &SecretString,
        channel: &str,
        relay_copy: &Path,
    ) -> Result<Self, LegacyError> {
        let archived = archive::read(backup, recovery, channel)?;
        let entries = lane::read(relay_copy, &archived)?;
        Ok(Self {
            entries,
            author: archived.author,
        })
    }

    #[must_use]
    pub fn entries(&self) -> &[LegacyEntry] {
        &self.entries
    }

    pub(crate) fn author(&self) -> &[u8; 32] {
        &self.author
    }
}

struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, size: usize) -> Result<&'a [u8], LegacyError> {
        let (head, tail) = self.0.split_at_checked(size).ok_or(LegacyError::Format)?;
        self.0 = tail;
        Ok(head)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], LegacyError> {
        self.take(N)?.try_into().map_err(|_| LegacyError::Format)
    }

    fn byte(&mut self) -> Result<u8, LegacyError> {
        let [value] = self.array()?;
        Ok(value)
    }

    fn block(&mut self) -> Result<&'a [u8], LegacyError> {
        let size = usize::from(u16::from_be_bytes(self.array()?));
        self.take(size)
    }

    fn sized(&mut self) -> Result<&'a [u8], LegacyError> {
        let size =
            usize::try_from(u32::from_be_bytes(self.array()?)).map_err(|_| LegacyError::Limit)?;
        self.take(size)
    }

    fn finish(self) -> Result<(), LegacyError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(LegacyError::Format)
        }
    }
}
