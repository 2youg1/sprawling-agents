// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeMap;
use std::path::Path;

use kernel::{Address, EventRecord, Seq};

use crate::error::{StorageError, io_err};
use crate::jsonl::{CheckedLine, complete_lines, read_line, segment_first_seq, segment_names};
use crate::vfs::Vfs;

type Row = (Seq, Vec<u8>);

#[derive(Default)]
pub(super) struct BatchHistory {
    pending: BTreeMap<Address, Prefix>,
    retained: usize,
    scanned: bool,
}

struct Prefix {
    through: Seq,
    rows: Option<Vec<Row>>,
    retained: usize,
}

const HISTORY_BUDGET_BYTES: usize = 8 * 1024 * 1024;

impl BatchHistory {
    pub(super) fn expect(&mut self, addr: &Address, through: Seq) {
        self.pending.entry(addr.clone()).or_insert_with(|| Prefix {
            through,
            rows: Some(Vec::new()),
            retained: 0,
        });
    }

    fn covers(&self, addr: &Address, through: Seq) -> bool {
        self.pending
            .get(addr)
            .is_some_and(|prefix| prefix.through == through)
    }

    pub(super) fn take(&mut self, addr: &Address, through: Seq) -> Option<Vec<Row>> {
        if !self.scanned || !self.covers(addr, through) {
            return None;
        }
        let prefix = self.pending.remove(addr)?;
        self.retained = self.retained.saturating_sub(prefix.retained);
        prefix.rows
    }

    fn discard(&mut self) {
        self.pending.clear();
        self.retained = 0;
    }

    fn collect(&mut self, record: &EventRecord, line: &[u8]) {
        let Some(prefix) = record.addr().and_then(|addr| self.pending.get_mut(addr)) else {
            return;
        };
        let Some(rows) = prefix
            .rows
            .as_mut()
            .filter(|_| record.seq() <= prefix.through)
        else {
            return;
        };
        let cost = line
            .len()
            .saturating_add(size_of::<Row>().saturating_mul(4));
        let used = self.retained.saturating_add(cost);
        if used > HISTORY_BUDGET_BYTES {
            prefix.rows = None;
            self.retained = self.retained.saturating_sub(prefix.retained);
            prefix.retained = 0;
            return;
        }
        rows.push((record.seq(), line.to_vec()));
        self.retained = used;
        prefix.retained = prefix.retained.saturating_add(cost);
    }
}

pub(super) struct Segments<'a> {
    pub(super) vfs: &'a dyn Vfs,
    pub(super) ledger: &'a Path,
}

impl Segments<'_> {
    pub(super) fn first_seen(
        &self,
        batch: &mut BatchHistory,
    ) -> Result<BTreeMap<Address, Seq>, StorageError> {
        let mut folded = BTreeMap::new();
        let collect = !batch.scanned;
        if let Err(error) = self.visit(Seq::FIRST, None, |record, line| {
            if let Some(addr) = record.addr() {
                folded.entry(addr.clone()).or_insert(record.seq());
            }
            if collect {
                batch.collect(&record, line);
            }
        }) {
            batch.discard();
            return Err(error);
        }
        batch.scanned = true;
        Ok(folded)
    }

    pub(super) fn prefix(
        &self,
        addr: &Address,
        through: Seq,
        batch: &mut BatchHistory,
    ) -> Result<Vec<Row>, StorageError> {
        if !batch.scanned && batch.pending.len() > 1 && batch.covers(addr, through) {
            batch.scanned = true;
            let stop = batch.pending.values().map(|prefix| prefix.through).max();
            match self.visit(Seq::FIRST, stop, |record, line| {
                batch.collect(&record, line)
            }) {
                Ok(()) => {}
                Err(_) => batch.discard(),
            }
        }
        match batch.take(addr, through) {
            Some(rows) => Ok(rows),
            None => self.lines_of(addr, None, through),
        }
    }

    pub(super) fn lines_of(
        &self,
        addr: &Address,
        after: Option<Seq>,
        through: Seq,
    ) -> Result<Vec<Row>, StorageError> {
        let from = match after {
            Some(seen) if seen >= through => return Ok(Vec::new()),
            Some(seen) => seen
                .next()
                .map_err(|source| StorageError::Draft { source })?,
            None => Seq::FIRST,
        };
        let range = from..=through;
        let mut found = Vec::new();
        self.visit(from, Some(through), |record, line| {
            if record.addr() == Some(addr) && range.contains(&record.seq()) {
                found.push((record.seq(), line.to_vec()));
            }
        })?;
        Ok(found)
    }

    fn visit(
        &self,
        from: Seq,
        through: Option<Seq>,
        mut accept: impl FnMut(EventRecord, &[u8]),
    ) -> Result<(), StorageError> {
        let (vfs, ledger) = (self.vfs, self.ledger);
        let names = segment_names(vfs, ledger)?;
        let suggested = (from > Seq::FIRST)
            .then(|| self.starting_at(&names, from))
            .flatten();
        let (start, mut opened) = match suggested {
            Some((start, bytes)) => (start, Some(bytes)),
            None => (0, None),
        };
        for name in names.iter().skip(start) {
            let bytes = match opened.take() {
                Some(bytes) => bytes,
                None => {
                    let path = ledger.join(name);
                    vfs.read(&path)
                        .map_err(io_err("read a ledger segment", &path))?
                }
            };
            let (lines, _) = complete_lines(&bytes);
            for line in lines {
                let Ok(record) = EventRecord::parse_line(line) else {
                    continue;
                };
                let stop = through == Some(record.seq());
                accept(record, line);
                if stop {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    fn starting_at(&self, names: &[String], from: Seq) -> Option<(usize, Vec<u8>)> {
        let (index, name) = names.iter().enumerate().rfind(|(index, name)| {
            *index > 0 && segment_first_seq(name).is_some_and(|seq| seq <= from)
        })?;
        let bytes = match self.vfs.read(&self.ledger.join(name)) {
            Ok(bytes) => bytes,
            Err(_) => return None,
        };
        let head = bytes
            .split_inclusive(|byte| *byte == b'\n')
            .next()?
            .strip_suffix(b"\n")?;
        let first = match read_line(head) {
            Ok(CheckedLine::Known(record)) => record.seq(),
            Ok(CheckedLine::IgnoredUnknown(seq)) => seq,
            Err(_) => return None,
        };
        (first <= from).then_some((index, bytes))
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]
mod tests {
    use super::*;
    use crate::fault_fs::{FaultFs, FaultPlan, TornTail};
    use crate::jsonl::{JsonlLedger, segment_file_name};
    use kernel::{EventDraft, EventKind, Payload, RunId, TimeMs};

    #[test]
    fn a_cold_wave_restores_all_its_rooms_from_the_durable_history() {
        let dir = tempfile::tempdir().unwrap();
        let layout = kernel::layout::CityLayout::new(dir.path());
        let path = layout.ledger();
        let (mut ledger, _) = JsonlLedger::open(&path, TimeMs::new(0)).unwrap();
        assert!(ledger.hand_off_session_slices().is_some());
        ledger.set_roll_bytes_for_test(1);
        let seats: Vec<_> = (0..32)
            .map(|seat| Address::parse(&format!("lab/room-{seat}")).unwrap())
            .collect();
        let wave = |t: u64| {
            seats
                .iter()
                .cloned()
                .map(|addr| EventDraft {
                    run: RunId::CITY,
                    t: TimeMs::new(t),
                    who: "city".to_owned(),
                    addr: Some(addr),
                    kind: EventKind::RunStarted,
                    data: Payload::empty(),
                    ig: false,
                })
                .collect()
        };
        for at in 0..4 {
            ledger.append_all(wave(at)).unwrap();
        }
        drop(ledger);
        let (mut reopened, _) = JsonlLedger::open(&path, TimeMs::new(4)).unwrap();
        reopened.set_roll_bytes_for_test(1);
        eprintln!("cold session wave begins");
        reopened.append_all(wave(4)).unwrap();
        eprintln!("cold session wave ends");
        let mut expected: BTreeMap<Address, Vec<u8>> = BTreeMap::new();
        for line in reopened.read_raw_lines().unwrap() {
            let record = EventRecord::parse_line(&line).unwrap();
            let addr = record.addr().unwrap();
            let bytes = expected
                .entry(addr.clone())
                .or_insert_with(|| format!("slices v1 {}\n", record.seq().value()).into_bytes());
            bytes.extend_from_slice(&line);
            bytes.push(b'\n');
        }
        for (addr, bytes) in expected {
            assert_eq!(
                std::fs::read(super::super::session_slice(&layout, &addr)).unwrap(),
                bytes,
                "{addr}",
            );
        }
    }

    #[test]
    fn two_cold_prefixes_share_one_bounded_read_and_keep_separate_tails() {
        let dir = tempfile::tempdir().unwrap();
        let fs = FaultFs::new(FaultPlan {
            cut_at_op: None,
            cut_on_write: None,
            torn_tail: TornTail::None,
        });
        let (mut ledger, _) =
            JsonlLedger::open_faulty(fs.clone(), dir.path(), TimeMs::new(0)).unwrap();
        ledger.set_roll_bytes_for_test(1);
        let first = Address::parse("lab/first").unwrap();
        let second = Address::parse("lab/second").unwrap();
        ledger
            .append_all(
                (0..8)
                    .map(|at| EventDraft {
                        run: RunId::CITY,
                        t: TimeMs::new(at),
                        who: "city".to_owned(),
                        addr: Some(if at % 2 == 0 {
                            first.clone()
                        } else {
                            second.clone()
                        }),
                        kind: EventKind::RunStarted,
                        data: Payload::empty(),
                        ig: false,
                    })
                    .collect(),
            )
            .unwrap();
        let lines = ledger.read_raw_lines().unwrap();
        let segments = Segments {
            vfs: &fs,
            ledger: dir.path(),
        };
        let mut batch = BatchHistory::default();
        batch.expect(&first, Seq::new(2));
        batch.expect(&second, Seq::new(5));
        let before = (fs.op_count(), fs.bytes_read());
        for (addr, tail, wanted) in [(&first, 2, vec![0, 2]), (&second, 5, vec![1, 3, 5])] {
            let found = segments.prefix(addr, Seq::new(tail), &mut batch).unwrap();
            let expected: Vec<_> = wanted
                .into_iter()
                .map(|i| {
                    (
                        Seq::new(i),
                        lines.get(usize::try_from(i).unwrap()).unwrap().clone(),
                    )
                })
                .collect();
            assert_eq!(found, expected);
        }
        let bytes = lines
            .iter()
            .take(6)
            .map(|line| u64::try_from(line.len()).unwrap() + 1)
            .sum();
        assert_eq!(
            (fs.op_count() - before.0, fs.bytes_read() - before.1),
            (7, bytes)
        );
    }

    #[test]
    fn a_session_prefix_reads_only_segments_overlapping_its_sequence_range() {
        let address = Address::parse("lab/history").unwrap();
        for length in [8, 16] {
            let dir = tempfile::tempdir().unwrap();
            let fs = FaultFs::new(FaultPlan {
                cut_at_op: None,
                cut_on_write: None,
                torn_tail: TornTail::None,
            });
            let (mut ledger, _) =
                JsonlLedger::open_faulty(fs.clone(), dir.path(), TimeMs::new(0)).unwrap();
            ledger.set_roll_bytes_for_test(1);
            ledger
                .append_all(
                    (0..length)
                        .map(|at| EventDraft {
                            run: RunId::CITY,
                            t: TimeMs::new(at),
                            who: "city".to_owned(),
                            addr: (at != 2).then(|| address.clone()),
                            kind: EventKind::RunStarted,
                            data: Payload::empty(),
                            ig: false,
                        })
                        .collect(),
                )
                .unwrap();
            let history = ledger.read_raw_lines().unwrap();
            let segments = Segments {
                vfs: &fs,
                ledger: dir.path(),
            };
            for (after, through) in [
                (None, 0),
                (None, 1),
                (Some(0), 1),
                (Some(1), 2),
                (Some(2), 2),
                (Some(4), 2),
                (Some(u64::MAX), u64::MAX),
            ] {
                let physical: Vec<_> = history
                    .iter()
                    .map(|line| (EventRecord::parse_line(line).unwrap(), line))
                    .filter(|(record, _)| {
                        let seq = record.seq().value();
                        after.is_none_or(|after| after < seq) && seq <= through
                    })
                    .collect();
                let expected: Vec<_> = physical
                    .iter()
                    .filter(|(record, _)| record.addr() == Some(&address))
                    .map(|(record, line)| (record.seq(), (*line).clone()))
                    .collect();
                let expected_bytes = physical
                    .iter()
                    .map(|(_, line)| u64::try_from(line.len()).unwrap() + 1)
                    .sum::<u64>();
                let expected_ops = u64::try_from(physical.len()).unwrap()
                    + u64::from(after.is_none_or(|after| after < through));
                let (before_ops, before_bytes) = (fs.op_count(), fs.bytes_read());
                let found = segments
                    .lines_of(&address, after.map(Seq::new), Seq::new(through))
                    .unwrap();
                assert_eq!(found, expected);
                assert_eq!(
                    (fs.op_count() - before_ops, fs.bytes_read() - before_bytes),
                    (expected_ops, expected_bytes),
                    "{length} segments, after {after:?}, through {through}",
                );
            }
            let canonical = segment_file_name(Seq::FIRST);
            for (from, to) in [
                (canonical.as_str(), "ledger-9.jsonl"),
                ("ledger-9.jsonl", "ledger-unplaced.jsonl"),
            ] {
                fs.clone()
                    .rename(&dir.path().join(from), &dir.path().join(to))
                    .unwrap();
                let first = history.first().unwrap();
                assert_eq!(
                    segments.lines_of(&address, None, Seq::FIRST).unwrap(),
                    [(Seq::FIRST, first.clone())],
                );
            }
            fs.clone()
                .rename(
                    &dir.path().join("ledger-unplaced.jsonl"),
                    &dir.path().join("ledger-+0.jsonl"),
                )
                .unwrap();
            for at in 1..length {
                fs.clone()
                    .rename(
                        &dir.path().join(segment_file_name(Seq::new(at))),
                        &dir.path().join(segment_file_name(Seq::new(at - 1))),
                    )
                    .unwrap();
            }
            let second = history.get(1).unwrap();
            assert_eq!(
                segments
                    .lines_of(&address, Some(Seq::FIRST), Seq::new(1))
                    .unwrap()
                    .as_slice(),
                [(Seq::new(1), second.clone())],
            );
            for at in 0..length {
                let old = if at == 0 {
                    "ledger-+0.jsonl".to_owned()
                } else {
                    segment_file_name(Seq::new(at - 1))
                };
                fs.clone()
                    .rename(
                        &dir.path().join(old),
                        &dir.path().join(segment_file_name(Seq::new(at + 999))),
                    )
                    .unwrap();
            }
            let (before_ops, before_bytes) = (fs.op_count(), fs.bytes_read());
            assert_eq!(
                segments.lines_of(&address, None, Seq::FIRST).unwrap(),
                [(Seq::FIRST, history.first().unwrap().clone())],
            );
            assert_eq!(
                (fs.op_count() - before_ops, fs.bytes_read() - before_bytes),
                (
                    2,
                    u64::try_from(history.first().unwrap().len()).unwrap() + 1
                ),
            );
        }
    }
}
