// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use aws_lc_rs::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, Nonce, UnboundKey};
use secrecy::{ExposeSecret, SecretString};
use zeroize::Zeroizing;

use super::{Bytes, LegacyError};

const ARCHIVE_CONTEXT: &str = "kusanagi 2026-01-01 backup archive";
const ARCHIVE_LIMIT: usize = 16 * 1024 * 1024;
pub(super) const PEER_KEY_LEN: usize = 2592;

pub(super) struct Channel {
    pub secret: Zeroizing<[u8; 32]>,
    pub peer_key: [u8; PEER_KEY_LEN],
    pub opened: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Head {
    pub id: [u8; 32],
    pub index: u64,
    pub commit: [u8; 32],
}

pub(super) struct Archive {
    pub channel: Channel,
    pub ward: u16,
    pub author: [u8; 32],
    pub head: Head,
}

pub(super) fn read(
    path: &Path,
    recovery: &SecretString,
    name: &str,
) -> Result<Archive, LegacyError> {
    let recovery = recovery_bytes(recovery)?;
    let stored = read_file(path, ARCHIVE_LIMIT)?;
    let sealed = stored
        .strip_prefix(b"KSNB\x04")
        .ok_or(LegacyError::Format)?;
    let mut archive = Bytes(sealed);
    let nonce = archive.array()?;
    let key = Zeroizing::new(blake3::derive_key(ARCHIVE_CONTEXT, recovery.as_slice()));
    let mut body = Zeroizing::new(archive.0.to_vec());
    let plain = open(&key, nonce, &mut body).map_err(|_| LegacyError::ArchiveAuthentication)?;
    decode(plain, name.as_bytes())
}

fn recovery_bytes(recovery: &SecretString) -> Result<Zeroizing<[u8; 32]>, LegacyError> {
    let text = recovery.expose_secret().trim().as_bytes();
    if text.len() != 64 {
        return Err(LegacyError::MissingUnlock);
    }
    let mut key = Zeroizing::new([0; 32]);
    let (pairs, []) = text.as_chunks::<2>() else {
        return Err(LegacyError::MissingUnlock);
    };
    for (byte, [high, low]) in key.iter_mut().zip(pairs) {
        let high = char::from(*high)
            .to_digit(16)
            .ok_or(LegacyError::MissingUnlock)?;
        let low = char::from(*low)
            .to_digit(16)
            .ok_or(LegacyError::MissingUnlock)?;
        *byte = u8::try_from((high << 4) | low).map_err(|_| LegacyError::MissingUnlock)?;
    }
    Ok(key)
}

fn decode(plain: &[u8], name: &[u8]) -> Result<Archive, LegacyError> {
    let mut records = Bytes(plain);
    let mut identity_ward = None;
    let mut found_channel = None;
    let mut checkpoints = Vec::new();
    while !records.0.is_empty() {
        let kind = records.byte()?;
        let mut record = Bytes(records.sized()?);
        match kind {
            1 => {
                record.take(32)?;
                let ward = u16::from_be_bytes(record.array()?);
                record.finish()?;
                set_once(&mut identity_ward, ward)?;
            }
            2 => {
                if record.byte()? != 7 {
                    return Err(LegacyError::Format);
                }
                if record.block()? == name {
                    set_once(&mut found_channel, channel(record)?)?;
                }
            }
            3 if record.block()? == name => {
                if record.byte()? != 1 {
                    return Err(LegacyError::Format);
                }
                let author = record.array()?;
                let id = record.array()?;
                let index = u64::from_be_bytes(record.array()?);
                let commit = record.array()?;
                record.finish()?;
                checkpoints.push((author, Head { id, index, commit }));
            }
            6 if record.block()? == name => return Err(LegacyError::UnsupportedChannel),
            3..=9 => {}
            _ => return Err(LegacyError::Format),
        }
    }

    let channel = found_channel.ok_or(LegacyError::UnsupportedChannel)?;
    let author = hashed(b"kusanagi.handle.v1", &channel.peer_key);
    let mut head = None;
    for (who, checkpoint) in checkpoints {
        if who == author {
            set_once(&mut head, checkpoint)?;
        }
    }
    Ok(Archive {
        channel,
        ward: identity_ward.ok_or(LegacyError::Format)?,
        author,
        head: head.ok_or(LegacyError::UnsupportedChannel)?,
    })
}

fn channel(mut record: Bytes<'_>) -> Result<Channel, LegacyError> {
    let secret = Zeroizing::new(record.array()?);
    record.take(32)?;
    record.take(PEER_KEY_LEN)?;
    record.block()?;
    standing(&mut record)?;
    match record.byte()? {
        0 => {}
        1 if u32::from_be_bytes(record.array()?) != 0 => {}
        _ => return Err(LegacyError::Format),
    }
    if record.byte()? != 0 {
        return Err(LegacyError::UnsupportedChannel);
    }
    let opened = u64::from_be_bytes(record.array()?);
    if record.byte()? != 1 {
        return Err(LegacyError::UnsupportedChannel);
    }
    let peer_key = record.array()?;
    record.take(2)?;
    standing(&mut record)?;
    let alias_size = usize::from(record.byte()?);
    let alias = record.take(32)?;
    let (alias, padding) = alias
        .split_at_checked(alias_size)
        .ok_or(LegacyError::Format)?;
    if std::str::from_utf8(alias).is_err() || padding.iter().any(|byte| *byte != 0) {
        return Err(LegacyError::Format);
    }
    record.finish()?;
    Ok(Channel {
        secret,
        peer_key,
        opened,
    })
}

fn standing(record: &mut Bytes<'_>) -> Result<(), LegacyError> {
    match (record.byte()?, record.block()?.is_empty()) {
        (0, true) | (1, false) => Ok(()),
        _ => Err(LegacyError::Format),
    }
}

fn set_once<T>(slot: &mut Option<T>, value: T) -> Result<(), LegacyError> {
    if slot.is_some() {
        return Err(LegacyError::Format);
    }
    *slot = Some(value);
    Ok(())
}

pub(super) fn read_file(path: &Path, limit: usize) -> Result<Vec<u8>, LegacyError> {
    let metadata = fs::symlink_metadata(path).map_err(|_| LegacyError::Input)?;
    if !metadata.is_file() {
        return Err(LegacyError::Input);
    }
    let bound = u64::try_from(limit.saturating_add(1)).map_err(|_| LegacyError::Limit)?;
    let mut body = Vec::new();
    File::open(path)
        .map_err(|_| LegacyError::Input)?
        .take(bound)
        .read_to_end(&mut body)
        .map_err(|_| LegacyError::Input)?;
    if body.len() > limit {
        return Err(LegacyError::Limit);
    }
    Ok(body)
}

pub(super) fn open<'a>(
    key: &[u8; 32],
    nonce: [u8; 12],
    bytes: &'a mut [u8],
) -> Result<&'a [u8], LegacyError> {
    let key = UnboundKey::new(&CHACHA20_POLY1305, key).map_err(|_| LegacyError::Verification)?;
    let opened = LessSafeKey::new(key)
        .open_in_place(Nonce::assume_unique_for_key(nonce), Aad::empty(), bytes)
        .map_err(|_| LegacyError::Verification)?;
    Ok(opened)
}

pub(super) fn hashed(domain: &[u8], bytes: &[u8]) -> [u8; 32] {
    let mut hash = blake3::Hasher::new();
    hash.update(domain).update(bytes);
    *hash.finalize().as_bytes()
}
