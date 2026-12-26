// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{AxCode, AxError, EventKind, EventRecord, RunId, Seq, UsdMicros};
use storage::{LedgerIndex, LineReader, StorageError};

use super::super::holding::Views;
use crate::views::lines::summarize;
use crate::views::prepared::{LedgerAsk, Prepared};

impl Views {
    pub(in crate::views) fn run_view_ask(&self, run: kernel::RunId) -> Prepared {
        match self.hot.get(&run) {
            Some(hot) => Prepared::Held(wire::Answer::Run(Some(Box::new(summarize(run, hot))))),
            None if self.hot.was_evicted(&run) => Prepared::Recalled {
                ledger: self.ledger_ask(),
                run,
            },
            None => Prepared::Held(wire::Answer::Run(None)),
        }
    }

    pub(in crate::views) fn history_ask(
        &self,
        before: Option<kernel::Seq>,
        limit: u32,
    ) -> Prepared {
        Prepared::History {
            ledger: self.ledger_ask(),
            before,
            limit,
        }
    }

    pub(in crate::views) fn history_range_ask(
        &self,
        from: kernel::Seq,
        to: kernel::Seq,
        limit: u32,
    ) -> Prepared {
        Prepared::HistoryRange {
            ledger: self.ledger_ask(),
            from,
            to,
            limit,
        }
    }

    pub(in crate::views) fn run_history_ask(
        &self,
        run: kernel::RunId,
        before: Option<kernel::Seq>,
        limit: u32,
    ) -> Prepared {
        Prepared::RunHistory {
            ledger: self.ledger_ask(),
            run,
            before,
            limit,
        }
    }
}

impl LedgerAsk {
    fn before(&self, requested: Option<kernel::Seq>) -> kernel::Seq {
        requested.map_or(self.as_of, |at| at.min(self.as_of))
    }

    pub(in crate::views) fn history(
        &self,
        before: Option<kernel::Seq>,
        limit: u32,
    ) -> wire::HistoryAnswer {
        let empty = wire::HistoryAnswer {
            records: Vec::new(),
            earlier: None,
        };
        let Ok((index, dir)) = self.indexed() else {
            return empty;
        };
        let Some(tail) = index.tail_seq() else {
            return empty;
        };
        let Some(last) = self.before(before).value().checked_sub(1) else {
            return empty;
        };
        let end = last.min(tail.value());
        let want = u64::from(limit.clamp(1, wire::HISTORY_MAX));
        let start = end.saturating_sub(want.saturating_sub(1));
        let mut records = Vec::new();
        let mut reader = index.reader(&dir);
        for value in start..=end {
            let Ok(record) = self.checked_line(&mut reader, kernel::Seq::new(value)) else {
                break;
            };
            records.push(record);
        }
        wire::HistoryAnswer {
            records,
            earlier: (start > kernel::Seq::FIRST.value()).then(|| kernel::Seq::new(start)),
        }
    }

    pub(in crate::views) fn history_range(
        &self,
        from: kernel::Seq,
        to: kernel::Seq,
        limit: u32,
    ) -> wire::HistoryRangeAnswer {
        let empty = wire::HistoryRangeAnswer {
            from,
            to,
            records: Vec::new(),
            next: None,
        };
        if to < from || from >= self.as_of {
            return empty;
        }
        let Ok((index, dir)) = self.indexed() else {
            return empty;
        };
        let want = u64::from(limit.clamp(1, wire::HISTORY_MAX));
        let end = to.value().min(self.as_of.value().saturating_sub(1));
        let last = from.value().saturating_add(want.saturating_sub(1)).min(end);
        let mut records = Vec::new();
        let mut reader = index.reader(&dir);

        let mut walked = true;
        for value in from.value()..=last {
            let Ok(record) = self.checked_line(&mut reader, kernel::Seq::new(value)) else {
                walked = false;
                break;
            };
            records.push(record);
        }
        wire::HistoryRangeAnswer {
            from,
            to,
            records,
            next: (walked && last < end).then(|| kernel::Seq::new(last.saturating_add(1))),
        }
    }

    pub(in crate::views) fn run_history(
        &self,
        run: kernel::RunId,
        before: Option<kernel::Seq>,
        limit: u32,
    ) -> Result<wire::HistoryAnswer, AxError> {
        let (index, dir) = self.indexed().map_err(storage::StorageError::into_ax)?;
        let want = usize::try_from(limit.clamp(1, wire::HISTORY_MAX)).unwrap_or(1);

        let mut newest: Vec<kernel::Seq> = index
            .run_seqs_before(run, Some(self.before(before)))
            .take(want.saturating_add(1))
            .collect();
        let has_older = newest.len() > want;
        newest.truncate(want);

        let earlier = has_older.then(|| newest.last().copied()).flatten();
        newest.reverse();
        let mut records = Vec::with_capacity(newest.len());
        let mut reader = index.reader(&dir);
        for seq in newest {
            let record = self.checked_run_line(&mut reader, seq, run)?;
            records.push(record);
        }
        Ok(wire::HistoryAnswer { records, earlier })
    }

    pub(in crate::views) fn past_runs(
        &self,
        before: Seq,
        limit: u32,
    ) -> Result<wire::PastRunsAnswer, AxError> {
        let (index, dir) = self.indexed().map_err(StorageError::into_ax)?;
        let mut reader = index.reader(&dir);
        let want = usize::try_from(limit.clamp(1, wire::PAST_RUNS_MAX)).unwrap_or(1);
        if self.as_of > Seq::FIRST
            && index
                .tail_seq()
                .is_none_or(|at| at.value().saturating_add(1) < self.as_of.value())
        {
            return Err(missing_history(self.as_of));
        }
        let mut freezes = index.freezes_before(self.before(Some(before)));
        let mut runs = Vec::with_capacity(want);
        let mut last = None;
        for seq in freezes.by_ref().take(want) {
            let record = self.checked_line(&mut reader, seq)?;
            if record.kind() != EventKind::RunFrozen || record.run() == RunId::CITY {
                return Err(missing_history(seq));
            }
            let summary = self.recall(&index, &mut reader, record.run())?;
            if !summary.frozen || summary.outcome.as_ref().map(|end| end.seq) != Some(seq) {
                return Err(missing_history(seq));
            }
            runs.push(summary);
            last = Some(seq);
        }
        let earlier = freezes.next().and(last);
        Ok(wire::PastRunsAnswer {
            before,
            runs,
            earlier,
        })
    }

    pub(in crate::views) fn recalled(&self, run: RunId) -> Result<wire::RunSummary, AxError> {
        let (index, dir) = self.indexed().map_err(StorageError::into_ax)?;
        self.recall(&index, &mut index.reader(&dir), run)
    }

    pub(in crate::views) fn recalled_bill(&self, run: RunId) -> Result<UsdMicros, AxError> {
        let (index, dir) = self.indexed().map_err(StorageError::into_ax)?;
        let mut alone = storage::Attribution::new();
        self.fold_recalled(&index, &mut index.reader(&dir), run, |record| {
            alone.apply(record)
        })?;
        Ok(alone.billed_to(&run).unwrap_or_default())
    }
    fn recall(
        &self,
        index: &LedgerIndex,
        reader: &mut LineReader<'_>,
        run: RunId,
    ) -> Result<wire::RunSummary, AxError> {
        let mut alone = storage::HotView::new();
        self.fold_recalled(index, reader, run, |record| alone.apply(record))?;
        alone
            .get(&run)
            .map(|hot| summarize(run, hot))
            .ok_or_else(|| {
                AxError::failure(
                    AxCode::PathNotFound,
                    "recall an evicted run",
                    run.to_string(),
                )
                .with_recovery(
                    "the ledger holds no record of this run; ask for the city view again",
                )
            })
    }

    fn fold_recalled(
        &self,
        index: &LedgerIndex,
        reader: &mut LineReader<'_>,
        run: RunId,
        mut apply: impl FnMut(&EventRecord) -> Result<(), StorageError>,
    ) -> Result<(), AxError> {
        for seq in index.run_seqs_before(run, Some(self.as_of)).rev() {
            let record = self.checked_run_line(reader, seq, run)?;
            apply(&record).map_err(StorageError::into_ax)?;
        }
        Ok(())
    }
}

fn missing_history(seq: Seq) -> AxError {
    AxError::failure(
        AxCode::WireMismatch,
        "read a past run",
        format!(
            "the ledger and its index disagree near record {}",
            seq.value()
        ),
    )
    .with_recovery("reload the ledger index before reading these runs again")
}
