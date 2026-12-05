// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};

use kernel::{EventKind, EventRecord, RunId};
use wire::LiveOutput;

const KEPT_BYTES_PER_RUN: usize = 64 * 1024;

#[derive(Default)]
pub(crate) struct OutputRing {
    runs: Mutex<BTreeMap<RunId, Kept>>,
}

#[derive(Default)]
struct Kept {
    pieces: VecDeque<LiveOutput>,
    bytes: usize,
}

impl OutputRing {
    pub(crate) fn keep(&self, piece: &LiveOutput) {
        let mut runs = self.runs();
        let kept = runs.entry(piece.run).or_default();
        kept.bytes = kept.bytes.saturating_add(piece.text.len());
        kept.pieces.push_back(piece.clone());
        while kept.bytes > KEPT_BYTES_PER_RUN && kept.pieces.len() > 1 {
            let Some(oldest) = kept.pieces.pop_front() else {
                break;
            };
            kept.bytes = kept.bytes.saturating_sub(oldest.text.len());
        }
    }

    pub(crate) fn settle(&self, record: &EventRecord) {
        if record.kind() == EventKind::ToolResult {
            self.runs().remove(&record.run());
        }
    }

    pub(crate) fn so_far(&self) -> Vec<LiveOutput> {
        self.runs()
            .values()
            .flat_map(|kept| kept.pieces.iter().cloned())
            .collect()
    }

    fn runs(&self) -> MutexGuard<'_, BTreeMap<RunId, Kept>> {
        self.runs.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
