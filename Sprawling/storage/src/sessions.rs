// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use kernel::layout::CityLayout;
use kernel::{Address, B3Hash, EventRecord, RESERVED_PREFIX, Seq};

use crate::alias::WriteTarget;
use crate::error::{StorageError, io_err};
use crate::jsonl::{CheckedLine, complete_lines, read_line};
use crate::real_fs::RealFs;
use crate::vfs::Vfs;
use from_ledger::BatchHistory;

mod from_ledger;

pub(crate) const SLICE_MAGIC: &str = "slices v1";
const SESSION_BATCH_RECORDS: usize = 64;

pub struct Sessions {
    layout: CityLayout,
    ledger: PathBuf,
    vfs: RealFs,

    open: BTreeMap<Address, Open>,

    city: Option<Address>,

    first_seen: Option<BTreeMap<Address, Seq>>,
}

struct Open {
    path: PathBuf,
    last: Seq,
}

enum Candidate {
    Vacant(WriteTarget),
    Owned(OwnedSlice),
    Occupied,
}

struct OwnedSlice {
    target: WriteTarget,
    standing: Standing,
}

enum Standing {
    Continue { last: Seq, torn_at: Option<u64> },
    Rebuild,
}

impl Sessions {
    pub(crate) fn for_ledger(dir: &Path) -> Option<Sessions> {
        let layout = CityLayout::of_ledger(dir)?;
        let city = layout.city_address();
        Some(Sessions {
            layout,
            ledger: dir.to_path_buf(),
            vfs: RealFs::new(),
            open: BTreeMap::new(),
            city,
            first_seen: None,
        })
    }

    pub fn absorb(&mut self, record: &EventRecord) -> Result<(), StorageError> {
        self.absorb_record(record, &mut BatchHistory::default())
    }

    pub fn absorb_batch<'a>(
        &mut self,
        records: impl IntoIterator<Item = &'a EventRecord>,
        mut refused: impl FnMut(StorageError),
    ) {
        let mut records = records.into_iter();
        let mut chunk = Vec::new();
        loop {
            chunk.extend(records.by_ref().take(SESSION_BATCH_RECORDS));
            if chunk.is_empty() {
                return;
            }
            let mut batch = BatchHistory::default();
            for record in &chunk {
                if let Some(addr) = self
                    .projected(record)
                    .filter(|addr| !self.open.contains_key(*addr))
                {
                    batch.expect(addr, record.seq());
                }
            }
            for record in chunk.drain(..) {
                if let Err(error) = self.absorb_record(record, &mut batch) {
                    refused(error);
                }
            }
        }
    }

    fn projected<'a>(&self, record: &'a EventRecord) -> Option<&'a Address> {
        record
            .addr()
            .filter(|addr| !addr.is_reserved() && self.city.as_ref() != Some(*addr))
    }

    fn absorb_record(
        &mut self,
        record: &EventRecord,
        batch: &mut BatchHistory,
    ) -> Result<(), StorageError> {
        let Some(addr) = self.projected(record) else {
            return Ok(());
        };
        if let Some(first_seen) = self.first_seen.as_mut() {
            first_seen.entry(addr.clone()).or_insert(record.seq());
        }
        if !self.open.contains_key(addr) {
            let open = self.attach(addr, record, batch)?;
            self.open.insert(addr.clone(), open);
        }
        let open = self
            .open
            .get_mut(addr)
            .ok_or_else(|| vanished(&self.layout.scope(addr)))?;
        if open.last >= record.seq() {
            return Ok(());
        }
        let mut line = record
            .canonical_line()
            .map_err(|source| StorageError::Draft { source })?;
        line.push(b'\n');
        self.vfs
            .append(&open.path, &line)
            .map_err(io_err("append a session slice", &open.path))?;
        open.last = record.seq();
        Ok(())
    }

    fn attach(
        &mut self,
        addr: &Address,
        record: &EventRecord,
        batch: &mut BatchHistory,
    ) -> Result<Open, StorageError> {
        let protected = protected_slice(&self.layout, addr);
        let fallback = match self.candidate(addr, &protected, record.seq(), batch)? {
            Candidate::Owned(owned) => {
                return self.keep(addr, owned, record.seq(), batch);
            }
            Candidate::Vacant(target) => Some(target),
            Candidate::Occupied => None,
        };
        let legacy = session_slice(&self.layout, addr);
        match self.candidate(addr, &legacy, record.seq(), batch)? {
            Candidate::Owned(owned) => {
                return self.keep(addr, owned, record.seq(), batch);
            }
            Candidate::Vacant(target) if ordinary_path(addr) => {
                return self.start(addr, target, record, batch);
            }
            Candidate::Vacant(_) | Candidate::Occupied => {}
        }
        let target = fallback.ok_or_else(|| {
            io_err("place a session slice", &protected)(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "move the existing item aside to let the city rebuild this projection",
            ))
        })?;
        self.start(addr, target, record, batch)
    }

    fn candidate(
        &mut self,
        addr: &Address,
        path: &Path,
        tail: Seq,
        batch: &mut BatchHistory,
    ) -> Result<Candidate, StorageError> {
        let present = match std::fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_file() => true,
            Ok(_) => return Ok(Candidate::Occupied),
            Err(err) if err.kind() == io::ErrorKind::NotFound => false,
            Err(err) if err.kind() == io::ErrorKind::NotADirectory => {
                return Ok(Candidate::Occupied);
            }
            Err(err) => return Err(io_err("inspect a session slice", path)(err)),
        };
        let target = match WriteTarget::within("place a session slice", self.layout.root(), path) {
            Ok(target) => target,
            Err(StorageError::Alias { .. }) => return Ok(Candidate::Occupied),
            Err(err) => return Err(err),
        };
        if !present {
            return Ok(Candidate::Vacant(target));
        }
        let bytes = self
            .vfs
            .read(path)
            .map_err(io_err("read a session slice", path))?;
        let complete = complete_lines(&bytes);
        let torn_at =
            (complete.1 < bytes.len()).then(|| u64::try_from(complete.1).unwrap_or(u64::MAX));
        let standing = match resume(addr, &complete.0, torn_at) {
            Identity::Proven(standing) => standing,
            Identity::HeaderOnly(first) if self.first_seq_of(addr, tail, batch)? == Some(first) => {
                Standing::Rebuild
            }
            Identity::HeaderOnly(_) | Identity::Other => return Ok(Candidate::Occupied),
        };
        Ok(Candidate::Owned(OwnedSlice { target, standing }))
    }

    fn start(
        &mut self,
        addr: &Address,
        target: WriteTarget,
        record: &EventRecord,
        batch: &mut BatchHistory,
    ) -> Result<Open, StorageError> {
        let tail = record.seq();
        let found = match self.first_seq_of(addr, tail, batch)? {
            Some(first) if first < tail => self.segments().prefix(addr, tail, batch)?,
            Some(_) | None => {
                let bytes = record
                    .canonical_line()
                    .map_err(|source| StorageError::Draft { source })?;
                vec![(tail, bytes)]
            }
        };
        self.write_slice(target, &found, Landing::New)
    }

    fn keep(
        &mut self,
        addr: &Address,
        owned: OwnedSlice,
        tail: Seq,
        batch: &mut BatchHistory,
    ) -> Result<Open, StorageError> {
        let OwnedSlice { target, standing } = owned;
        match standing {
            Standing::Continue { last, torn_at } => {
                let path = target.as_path();
                if let Some(len) = torn_at {
                    self.vfs
                        .truncate(path, len)
                        .map_err(io_err("trim a torn session slice", path))?;
                }
                self.catch_up(addr, path, last, tail)
            }
            Standing::Rebuild => {
                let found = self.segments().prefix(addr, tail, batch)?;
                self.write_slice(target, &found, Landing::Replace)
            }
        }
    }

    fn catch_up(
        &mut self,
        addr: &Address,
        path: &Path,
        last: Seq,
        tail: Seq,
    ) -> Result<Open, StorageError> {
        let found = self.segments().lines_of(addr, Some(last), tail)?;
        let mut open = Open {
            path: path.to_path_buf(),
            last,
        };
        for (seq, line) in &found {
            let mut terminated = Vec::with_capacity(line.len().saturating_add(1));
            terminated.extend_from_slice(line);
            terminated.push(b'\n');
            self.vfs
                .append(path, &terminated)
                .map_err(io_err("catch up a session slice", path))?;
            open.last = *seq;
        }
        if !found.is_empty() {
            self.vfs
                .sync_data(path)
                .map_err(io_err("flush a session slice", path))?;
        }
        Ok(open)
    }

    fn first_seq_of(
        &mut self,
        addr: &Address,
        tail: Seq,
        batch: &mut BatchHistory,
    ) -> Result<Option<Seq>, StorageError> {
        if self.first_seen.is_none() {
            let mut folded = self.segments().first_seen(batch)?;
            folded.entry(addr.clone()).or_insert(tail);
            self.first_seen = Some(folded);
        }
        Ok(self
            .first_seen
            .as_ref()
            .and_then(|folded| folded.get(addr))
            .copied())
    }

    fn segments(&self) -> from_ledger::Segments<'_> {
        from_ledger::Segments {
            vfs: &self.vfs,
            ledger: &self.ledger,
        }
    }

    fn write_slice(
        &mut self,
        target: WriteTarget,
        found: &[(Seq, Vec<u8>)],
        landing: Landing,
    ) -> Result<Open, StorageError> {
        let path = target.as_path().to_path_buf();
        let Some((first_seq, _)) = found.first() else {
            return Err(io_err("lay a session slice", &path)(io::Error::other(
                "the committed record that started the slice is missing from the Ledger",
            )));
        };
        let mut body = format!("{SLICE_MAGIC} {}\n", first_seq.value()).into_bytes();
        let mut last = *first_seq;
        for (seq, line) in found {
            body.extend_from_slice(line);
            body.push(b'\n');
            last = *seq;
        }
        let Some(dir) = path.parent() else {
            return Err(no_parent(&path));
        };
        self.vfs
            .create_dir_all(dir)
            .map_err(io_err("create the sessions directory", dir))?;
        match landing {
            Landing::New => target.create(&body)?,
            Landing::Replace => target.replace(&body)?,
        }
        Ok(Open { path, last })
    }
}

enum Landing {
    New,
    Replace,
}

enum Identity {
    Proven(Standing),
    HeaderOnly(Seq),
    Other,
}

fn resume(addr: &Address, lines: &[&[u8]], torn_at: Option<u64>) -> Identity {
    let Some((header, rows)) = lines.split_first() else {
        return Identity::Other;
    };
    if !header.starts_with(b"slices v") {
        return Identity::Other;
    }
    let header_seq = parse_header(header);
    let mut ordered = true;
    let mut first = None;
    let mut last = None;
    for line in rows {
        let Ok(CheckedLine::Known(record)) = read_line(line) else {
            return Identity::Other;
        };
        if record.addr() != Some(addr) {
            return Identity::Other;
        }
        first.get_or_insert(record.seq());
        if last.is_some_and(|seen| record.seq() <= seen) {
            ordered = false;
        }
        last = Some(record.seq());
    }
    match last {
        Some(last) if ordered && header_seq == first => {
            Identity::Proven(Standing::Continue { last, torn_at })
        }
        Some(_) => Identity::Proven(Standing::Rebuild),
        None => header_seq.map_or(Identity::Other, Identity::HeaderOnly),
    }
}

fn parse_header(line: &[u8]) -> Option<Seq> {
    let text = std::str::from_utf8(line).ok()?;
    let digits = text.strip_prefix(SLICE_MAGIC)?.strip_prefix(' ')?;
    if digits.contains(' ') {
        return None;
    }
    digits.parse::<u64>().ok().map(Seq::new)
}

const SESSIONS_DIR: &str = "sessions";
const SLICE_EXT: &str = ".jsonl";

fn session_slice(layout: &CityLayout, room: &Address) -> PathBuf {
    let raw = room.as_str();
    let (building, name) = raw.split_once('/').unwrap_or((raw, raw));
    sessions_dir(layout, building).join(format!("{name}{SLICE_EXT}"))
}

fn protected_slice(layout: &CityLayout, addr: &Address) -> PathBuf {
    let raw = addr.as_str();
    let building = raw.split_once('/').map_or(raw, |(building, _)| building);
    let name = B3Hash::digest(raw.as_bytes());
    sessions_dir(layout, building)
        .join(RESERVED_PREFIX)
        .join(format!("{name}{SLICE_EXT}"))
}

fn sessions_dir(layout: &CityLayout, building: &str) -> PathBuf {
    layout
        .root()
        .join(building)
        .join(RESERVED_PREFIX)
        .join(SESSIONS_DIR)
}

fn ordinary_path(addr: &Address) -> bool {
    let Some((_, room)) = addr.as_str().split_once('/') else {
        return false;
    };
    room.rsplit_once('/').is_none_or(|(below, _)| {
        below
            .split('/')
            .all(|part| !part.to_ascii_lowercase().ends_with(SLICE_EXT))
    })
}

pub(crate) fn is_session_projection(relative: &Path) -> bool {
    let mut held = false;
    for component in relative.components() {
        let Some(name) = component.as_os_str().to_str() else {
            held = false;
            continue;
        };
        if name.eq_ignore_ascii_case(SESSIONS_DIR) {
            return held;
        }
        held = name.eq_ignore_ascii_case(RESERVED_PREFIX);
    }
    false
}

fn no_parent(path: &Path) -> StorageError {
    StorageError::Io {
        op: "lay a session slice",
        path: path.to_path_buf(),
        source: io::Error::other("the slice path has no parent directory"),
    }
}

fn vanished(path: &Path) -> StorageError {
    StorageError::Io {
        op: "continue a session slice",
        path: path.to_path_buf(),
        source: io::Error::other("the slice state vanished after it was read"),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests;
