// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::{BTreeSet, VecDeque};

use kernel::event::record::{CheckpointCommitted, EvidenceCite};
use kernel::tool::CheckTarget;
use kernel::{B3Hash, EventKind, EventRecord, GitOid, Seq, ToolName};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::RunPhase;

const RECENT: usize = 32;
const REFERENCES: usize = 8;
const CALL_IDS: usize = 256;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct RunProof {
    pub first: Option<RecordedCommit>,
    pub last: Option<RecordedCommit>,
    pub evidence: Vec<EvidenceCite>,
    pub incomplete: bool,
    pub check: Option<CheckReceipt>,
    uncertain: bool,
    trace: Option<Box<Trace>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordedCommit {
    pub seq: Seq,
    pub oid: GitOid,
    tree: Option<GitOid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckReceipt {
    pub called: Seq,
    pub target: Option<String>,
    pub answered: Option<Seq>,
    pub exit_code: Option<i32>,
    pub changed_after: bool,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct Trace {
    recent: VecDeque<EvidenceCite>,
    seen: BTreeSet<B3Hash>,
    current: Option<B3Hash>,
    full: bool,
}

impl RunProof {
    pub(super) fn absorb(&mut self, record: &EventRecord, phase: RunPhase) {
        let kind = record.kind();
        if kind == EventKind::CheckpointCommitted {
            self.commit(record);
            return;
        }
        if phase == RunPhase::Frozen {
            return;
        }
        if kind == EventKind::RunFrozen {
            if let Some(rows) = record.data().as_map().get("evidence") {
                self.finish(rows);
            }
            self.trace = None;
            return;
        }
        if matches!(kind, EventKind::ToolCalled | EventKind::ToolResult) {
            self.tool(record);
        }
        if kernel::Evidence::can_cite(kind) {
            let trace = self.trace.get_or_insert_with(Box::default);
            if trace.recent.len() >= RECENT {
                trace.recent.pop_front();
            }
            trace.recent.push_back(EvidenceCite {
                kind,
                seq: record.seq(),
            });
        }
    }

    fn finish(&mut self, rows: &Value) {
        let Some(entries) = rows.as_array() else {
            self.incomplete = !rows.is_null();
            return;
        };
        self.incomplete = entries.len() > REFERENCES;
        for row in entries.iter().take(REFERENCES) {
            let Ok(cite) = EvidenceCite::deserialize(row) else {
                self.incomplete = true;
                continue;
            };
            if self
                .trace
                .as_ref()
                .is_some_and(|trace| trace.recent.contains(&cite))
            {
                if !self.evidence.contains(&cite) {
                    self.evidence.push(cite);
                }
            } else {
                self.incomplete = true;
            }
        }
    }

    fn commit(&mut self, record: &EventRecord) {
        let commit = match CheckpointCommitted::for_comparison(record.data()) {
            Ok(CheckpointCommitted::JobPinned { .. }) => return,
            Ok(CheckpointCommitted::Committed(commit)) => Some(commit),
            Err(_) => None,
        };
        let Some(commit) = commit else {
            self.uncertain = true;
            self.first = None;
            self.last = None;
            if let Some(check) = &mut self.check {
                check.changed_after = true;
            }
            return;
        };
        let oid = commit.oid;
        if let Some(check) = &mut self.check {
            let changed = match self.last.and_then(|last| last.tree).zip(commit.tree) {
                Some((before, after)) => before != after,
                None => !commit.files.is_empty() || self.last.is_some_and(|last| last.oid != oid),
            };
            check.changed_after |= changed || self.uncertain || !commit.withheld.is_empty();
        }
        if !self.uncertain {
            let stamp = RecordedCommit {
                seq: record.seq(),
                oid,
                tree: commit.tree,
            };
            self.first.get_or_insert(stamp);
            self.last = Some(stamp);
        }
    }

    fn tool(&mut self, record: &EventRecord) {
        let fields = record.data().as_map();
        let call = record.kind() == EventKind::ToolCalled;
        let trace = self.trace.get_or_insert_with(Box::default);
        let name = fields.get("name").and_then(Value::as_str);
        let id = fields
            .get(if call { "id" } else { "tool_use_id" })
            .and_then(Value::as_str)
            .filter(|value| !value.trim().is_empty())
            .map(|value| B3Hash::digest(value.as_bytes()));
        let matching = id.is_some() && id == trace.current;
        let fresh = id.is_some_and(|token| trace.remember(token));
        if matching && let Some(held) = &mut self.check {
            if call || held.answered.is_some() || name != Some(ToolName::EXEC) {
                held.answered = None;
                held.exit_code = None;
                trace.current = None;
            } else {
                held.answered = Some(record.seq());
                held.exit_code = matched_exit(record, held.target.as_deref());
            }
        }
        if !call || name != Some(ToolName::EXEC) {
            return;
        }
        let Some(declared) = fields.get("args").and_then(|args| args.get("check")) else {
            return;
        };
        let target = declared
            .as_str()
            .and_then(CheckTarget::parse)
            .map(|target| target.to_string());
        trace.current = if fresh && target.is_some() { id } else { None };
        self.check = Some(CheckReceipt {
            called: record.seq(),
            target,
            answered: None,
            exit_code: None,
            changed_after: false,
        });
    }
}

impl Trace {
    fn remember(&mut self, id: B3Hash) -> bool {
        if self.full || self.seen.contains(&id) {
            return false;
        }
        if self.seen.len() >= CALL_IDS {
            self.full = true;
            return false;
        }
        self.seen.insert(id)
    }
}

fn matched_exit(record: &EventRecord, target: Option<&str>) -> Option<i32> {
    let fields = record.data().as_map();
    let result = fields.get("result")?.as_object()?;
    if fields.contains_key("error")
        || result.contains_key("outcome")
        || result.get("check")?.as_str()? != target?
    {
        return None;
    }
    i32::try_from(result.get("exit_code")?.as_i64()?).ok()
}
