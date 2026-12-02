// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use aws_lc_rs::signature::{ML_DSA_87, UnparsedPublicKey};
use zeroize::Zeroizing;

use super::archive::{self, Archive, Head, hashed};
use super::{Bytes, LegacyEntry, LegacyError};

const DROP_SIZE: usize = 131_072;
const MAX_HEIGHT: u64 = 1023;
const MAX_DIRECTORY_ENTRIES: usize = 65_536;
const MAX_BODY: usize = 16 * 1024 * 1024;
const STREAM_CONTEXT: &str = "kusanagi 2026-01-01 stream: one author's lane in a channel";
const ADDRESS_CONTEXT: &str = "kusanagi 2026-01-01 drop address";
const KEY_CONTEXT: &str = "kusanagi 2026-01-01 drop key and nonce";

pub(super) fn read(relay: &Path, archive: &Archive) -> Result<Vec<LegacyEntry>, LegacyError> {
    if archive.head.index > MAX_HEIGHT {
        return Err(LegacyError::Limit);
    }
    let mut hasher = blake3::Hasher::new_derive_key(STREAM_CONTEXT);
    hasher
        .update(archive.channel.secret.as_slice())
        .update(&archive.author);
    let stream = Zeroizing::new(*hasher.finalize().as_bytes());
    let wanted = (0..=archive.head.index)
        .map(|index| (address(&stream, index), index))
        .collect();
    let paths = drops(relay, archive, &wanted)?;
    let mut prior = None;
    let mut messages = Messages::default();
    for index in 0..=archive.head.index {
        let path = paths.get(&index).ok_or(LegacyError::IncompleteHistory)?;
        let mut sealed = Zeroizing::new(archive::read_file(path, DROP_SIZE)?);
        if sealed.len() != DROP_SIZE {
            return Err(LegacyError::Verification);
        }
        let body = open(&stream, index, &mut sealed)?;
        let segment = decode(body, archive, index, prior)?;
        prior = Some(segment.head);
        messages.push(segment)?;
    }
    if prior != Some(archive.head) {
        return Err(LegacyError::Verification);
    }
    if messages.pending.is_some() {
        return Err(LegacyError::IncompleteHistory);
    }
    Ok(messages.entries)
}

fn address(stream: &[u8; 32], index: u64) -> String {
    let mut hash = blake3::Hasher::new_derive_key(ADDRESS_CONTEXT);
    hash.update(stream).update(&index.to_be_bytes());
    let mut name = [0; 20];
    hash.finalize_xof().fill(&mut name);
    name.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn drops(
    root: &Path,
    archive: &Archive,
    wanted: &BTreeMap<String, u64>,
) -> Result<BTreeMap<u64, PathBuf>, LegacyError> {
    if !fs::symlink_metadata(root)
        .map_err(|_| LegacyError::Input)?
        .is_dir()
    {
        return Err(LegacyError::Input);
    }
    let mut found = BTreeMap::new();
    let mut visited = 0usize;
    let ward = format!("{:04x}", archive.ward);
    for period in fs::read_dir(root).map_err(|_| LegacyError::Input)? {
        visit(&mut visited)?;
        let period = period.map_err(|_| LegacyError::Input)?;
        let name = period.file_name();
        let Some(name) = name.to_str() else { continue };
        let Ok(count) = u64::from_str_radix(name, 16) else {
            continue;
        };
        if name != format!("{count:016x}") || count < archive.channel.opened {
            continue;
        }
        if !period.file_type().map_err(|_| LegacyError::Input)?.is_dir() {
            return Err(LegacyError::Input);
        }
        let ward = period.path().join(&ward);
        match fs::symlink_metadata(&ward) {
            Ok(metadata) if metadata.is_dir() => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            _ => return Err(LegacyError::Input),
        }
        for file in fs::read_dir(ward).map_err(|_| LegacyError::Input)? {
            visit(&mut visited)?;
            let file = file.map_err(|_| LegacyError::Input)?;
            let name = file.file_name();
            let Some(index) = name.to_str().and_then(|name| wanted.get(name)) else {
                continue;
            };
            if !file.file_type().map_err(|_| LegacyError::Input)?.is_file()
                || found.insert(*index, file.path()).is_some()
            {
                return Err(LegacyError::Verification);
            }
        }
    }
    Ok(found)
}

fn visit(visited: &mut usize) -> Result<(), LegacyError> {
    *visited = visited.saturating_add(1);
    if *visited > MAX_DIRECTORY_ENTRIES {
        Err(LegacyError::Limit)
    } else {
        Ok(())
    }
}

fn open<'a>(stream: &[u8; 32], index: u64, sealed: &'a mut [u8]) -> Result<&'a [u8], LegacyError> {
    let mut hasher = blake3::Hasher::new_derive_key(KEY_CONTEXT);
    hasher.update(stream).update(&index.to_be_bytes());
    let mut expanded = hasher.finalize_xof();
    let mut key = Zeroizing::new([0; 32]);
    let mut nonce = [0; 12];
    expanded.fill(key.as_mut());
    expanded.fill(&mut nonce);
    let mut plain = Bytes(archive::open(&key, nonce, sealed)?);
    let body = plain.sized()?;
    if plain.0.iter().any(|byte| *byte != 0) {
        return Err(LegacyError::Verification);
    }
    Ok(body)
}

struct Segment<'a> {
    head: Head,
    purpose: u8,
    payload: &'a [u8],
}

fn decode<'a>(
    body: &'a [u8],
    archive: &Archive,
    index: u64,
    prior: Option<Head>,
) -> Result<Segment<'a>, LegacyError> {
    let mut reader = Bytes(body);
    let tag = reader.byte()?;
    if u64::from_be_bytes(reader.array()?) != index {
        return Err(LegacyError::Verification);
    }
    let previous = match (tag, prior) {
        (0, None) => None,
        (1, Some(previous)) if reader.take(32)? == previous.id => Some(previous),
        _ => return Err(LegacyError::Verification),
    };
    if reader.take(32)? != archive.author {
        return Err(LegacyError::Verification);
    }
    if let Some(previous) = previous
        && hashed(b"kusanagi.trail.commit.v1", reader.take(32)?) != previous.commit
    {
        return Err(LegacyError::Verification);
    }
    let commit: [u8; 32] = reader.array()?;
    reader.take(8)?;
    let purpose = reader.byte()?;
    let payload = reader.sized()?;
    if previous.is_none() {
        let mut signed = b"kusanagi.segment.v4.sign".to_vec();
        signed.extend_from_slice(&archive.author);
        signed.extend_from_slice(&commit);
        signed.extend_from_slice(&0u64.to_be_bytes());
        UnparsedPublicKey::new(&ML_DSA_87, &archive.channel.peer_key)
            .verify(&signed, reader.take(4627)?)
            .map_err(|_| LegacyError::Verification)?;
    }
    reader.finish()?;
    let id = hashed(b"kusanagi.segment.v4", body);
    Ok(Segment {
        head: Head { id, index, commit },
        purpose,
        payload,
    })
}

#[derive(Default)]
struct Messages {
    entries: Vec<LegacyEntry>,
    pending: Option<Parts>,
    size: usize,
}

struct Parts {
    total: u16,
    next: u16,
    body: Vec<u8>,
}

impl Messages {
    fn push(&mut self, segment: Segment<'_>) -> Result<(), LegacyError> {
        self.size = self.size.saturating_add(segment.payload.len());
        if self.size > MAX_BODY {
            return Err(LegacyError::Limit);
        }
        let bytes = match (segment.purpose, &self.pending) {
            (0, None) => Some(segment.payload.to_vec()),
            (1, None) if segment.payload.is_empty() => None,
            (3, _) => self.part(segment.payload)?,
            _ => return Err(LegacyError::Format),
        };
        if let Some(bytes) = bytes {
            self.entries.push(LegacyEntry {
                height: segment.head.index,
                bytes,
                source: segment.head.id,
            });
        }
        Ok(())
    }

    fn part(&mut self, payload: &[u8]) -> Result<Option<Vec<u8>>, LegacyError> {
        let mut payload = Bytes(payload);
        let index = u16::from_be_bytes(payload.array()?);
        let total = u16::from_be_bytes(payload.array()?);
        if !(2..=32).contains(&total) || index >= total {
            return Err(LegacyError::Format);
        }
        let mut part = match self.pending.take() {
            Some(part) => part,
            None => Parts {
                total,
                next: 0,
                body: Vec::new(),
            },
        };
        if part.total != total || part.next != index {
            return Err(LegacyError::IncompleteHistory);
        }
        part.body.extend_from_slice(payload.0);
        part.next = index.saturating_add(1);
        if part.next == total {
            Ok(Some(part.body))
        } else {
            self.pending = Some(part);
            Ok(None)
        }
    }
}
