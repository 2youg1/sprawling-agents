// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::fs::File;
use std::io::{self, ErrorKind, Read};
use std::path::Path;

use super::{MAX_CIPHERTEXT, MAX_MAILBOX_BYTES, Mailbox, Request, invalid};

const MAGIC: &[u8] = b"KSNMAIL\x01";
const MAX_RECORDS: usize = 1024;
const MAX_SNAPSHOT: usize = MAX_MAILBOX_BYTES + MAX_RECORDS * 36 + 16;

#[derive(Default)]
struct Snapshot {
    sequence: u64,
    records: Vec<Record>,
}

struct Record {
    sequence: u64,
    expires: u64,
    key: [u8; 16],
    ciphertext: Vec<u8>,
}

pub(super) fn respond(mailbox: &Mailbox, operation: Request<'_>, now: u64) -> io::Result<Vec<u8>> {
    let mut state = Snapshot::load(&mailbox.path)?;
    let expired = state.prune(now);
    match operation {
        Request::Get { cursor } => {
            if expired {
                state.save(&mailbox.path)?;
            }
            Ok(state.response_after(cursor))
        }
        Request::Put { key, ciphertext } => {
            let outcome = state.put(key, ciphertext, mailbox, now)?;
            let (response, changed) = match outcome {
                Put::Inserted => (0, true),
                Put::Repeated => (0, false),
                Put::Conflict => (1, false),
                Put::Full => (2, false),
            };
            if expired || changed {
                state.save(&mailbox.path)?;
            }
            Ok(vec![response])
        }
    }
}

pub(super) fn expire(mailbox: &Mailbox, now: u64) -> io::Result<Option<u64>> {
    let mut state = Snapshot::load(&mailbox.path)?;
    if state.prune(now) {
        state.save(&mailbox.path)?;
    }
    Ok(state.records.iter().map(|record| record.expires).min())
}

enum Put {
    Inserted,
    Repeated,
    Conflict,
    Full,
}

impl Snapshot {
    fn prune(&mut self, now: u64) -> bool {
        let previous = self.records.len();
        self.records.retain(|record| record.expires > now);
        self.records.len() != previous
    }

    fn load(path: &Path) -> io::Result<Self> {
        match std::fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_file() => {}
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Ok(_) | Err(_) => return Err(invalid()),
        }
        let bound = u64::try_from(MAX_SNAPSHOT)
            .map_err(|_| invalid())?
            .saturating_add(1);
        let mut bytes = Vec::new();
        File::open(path)?.take(bound).read_to_end(&mut bytes)?;
        Self::decode(&bytes)
    }

    fn decode(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() > MAX_SNAPSHOT {
            return Err(invalid());
        }
        let mut bytes = bytes.strip_prefix(MAGIC).ok_or_else(invalid)?;
        let sequence = u64::from_be_bytes(take_array(&mut bytes)?);
        let mut records: Vec<Record> = Vec::new();
        let mut total = 0usize;
        while !bytes.is_empty() {
            let index = u64::from_be_bytes(take_array(&mut bytes)?);
            let expires = u64::from_be_bytes(take_array(&mut bytes)?);
            let key = take_array(&mut bytes)?;
            let size = usize::try_from(u32::from_be_bytes(take_array(&mut bytes)?))
                .map_err(|_| invalid())?;
            total = total.saturating_add(size);
            if records.len() >= MAX_RECORDS
                || total > MAX_MAILBOX_BYTES
                || !(1..=MAX_CIPHERTEXT).contains(&size)
                || !(1..=sequence).contains(&index)
                || records
                    .last()
                    .is_some_and(|previous| previous.sequence >= index)
                || records.iter().any(|prior| prior.key == key)
            {
                return Err(invalid());
            }
            let (ciphertext, remaining) = bytes.split_at_checked(size).ok_or_else(invalid)?;
            bytes = remaining;
            records.push(Record {
                sequence: index,
                expires,
                key,
                ciphertext: ciphertext.to_vec(),
            });
        }
        Ok(Self { sequence, records })
    }

    fn save(&self, path: &Path) -> io::Result<()> {
        let mut bytes = Vec::from(MAGIC);
        bytes.extend_from_slice(&self.sequence.to_be_bytes());
        for record in &self.records {
            bytes.extend_from_slice(&record.sequence.to_be_bytes());
            bytes.extend_from_slice(&record.expires.to_be_bytes());
            bytes.extend_from_slice(&record.key);
            let size = u32::try_from(record.ciphertext.len()).map_err(|_| invalid())?;
            bytes.extend_from_slice(&size.to_be_bytes());
            bytes.extend_from_slice(&record.ciphertext);
        }
        let target =
            storage::WriteTarget::at("commit Kasanagi mailbox", path).map_err(|_| invalid())?;
        if path.try_exists()? {
            target.replace(&bytes).map_err(|_| invalid())
        } else {
            target.create(&bytes).map_err(|_| invalid())
        }
    }

    fn put(
        &mut self,
        key: [u8; 16],
        ciphertext: &[u8],
        mailbox: &Mailbox,
        now: u64,
    ) -> io::Result<Put> {
        if let Some(prior) = self.records.iter().find(|previous| previous.key == key) {
            return Ok(if prior.ciphertext == ciphertext {
                Put::Repeated
            } else {
                Put::Conflict
            });
        }
        let used = self.records.iter().fold(ciphertext.len(), |bytes, record| {
            bytes.saturating_add(record.ciphertext.len())
        });
        if self.records.len() >= MAX_RECORDS || used > mailbox.max_bytes {
            return Ok(Put::Full);
        }
        let expires = now.checked_add(mailbox.ttl_seconds).ok_or_else(invalid)?;
        let sequence = self.sequence.checked_add(1).ok_or_else(invalid)?;
        self.records.push(Record {
            sequence,
            expires,
            key,
            ciphertext: ciphertext.to_vec(),
        });
        self.sequence = sequence;
        Ok(Put::Inserted)
    }

    fn response_after(&self, cursor: u64) -> Vec<u8> {
        let Some(record) = self.records.iter().find(|record| record.sequence > cursor) else {
            return vec![3];
        };
        let mut response = vec![0];
        response.extend_from_slice(&record.sequence.to_be_bytes());
        response.extend_from_slice(&record.key);
        response.extend_from_slice(&record.ciphertext);
        response
    }
}

fn take_array<const N: usize>(bytes: &mut &[u8]) -> io::Result<[u8; N]> {
    let (prefix, remainder) = bytes.split_at_checked(N).ok_or_else(invalid)?;
    *bytes = remainder;
    prefix.try_into().map_err(|_| invalid())
}

#[cfg(test)]
mod tests;
