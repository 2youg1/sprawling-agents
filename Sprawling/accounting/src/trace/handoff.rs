// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use kernel::event::record::{HandoffWritten, RoadmapMoved, RoadmapStep};
use kernel::{Address, AxCode, AxError, B3Hash, EventKind, EventRecord, NodeId, RunId, Seq};
use serde::Serialize;

mod calls;
use calls::Calls;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Observation {
    Matched {
        before: Seq,
        after: Seq,
    },
    Different {
        before: Seq,
        after: Seq,
    },
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct HandoffReport {
    pub verified_lines: u64,
    pub predecessor: RunId,
    pub successor: Option<RunId>,
    pub first_required_file: Observation,
    pub first_roadmap_claim: Observation,
    pub repeated_external_request: Observation,
}

pub fn handoff(ledger: &Path, predecessor: RunId) -> Result<HandoffReport, AxError> {
    let mut pair = Pair::default();
    let audit = storage::audit_observing(ledger, |record| pair.observe(predecessor, record))
        .map_err(storage::StorageError::into_ax)?;
    let lines = match audit {
        storage::ChainAudit::Whole { lines } => lines,
        storage::ChainAudit::Broken(error) => return Err(error),
    };
    pair.report(predecessor, lines)
}

#[derive(Clone, Copy)]
struct Mark {
    key: B3Hash,
    at: Seq,
}

fn compared(before: Option<Mark>, after: Option<Mark>) -> Observation {
    match (before, after) {
        (Some(left), Some(right)) if left.key == right.key => Observation::Matched {
            before: left.at,
            after: right.at,
        },
        (Some(left), Some(right)) => Observation::Different {
            before: left.at,
            after: right.at,
        },
        _ => Observation::Unknown,
    }
}

fn predecessor_of(record: &EventRecord) -> Option<RunId> {
    let id = record.data().as_map().get("predecessor")?.as_str()?;
    RunId::parse(id).ok()
}

fn claimed(record: &EventRecord) -> Option<(NodeId, Mark)> {
    let movement = record.data().read::<RoadmapMoved>().ok()?;
    let RoadmapStep::Claimed { item } = movement.step else {
        return None;
    };
    let text = item.trim();
    if text.is_empty() || text.contains("secret:redacted") {
        return None;
    }
    let key = B3Hash::digest(format!("{}\n{text}", movement.node).as_bytes());
    Some((
        movement.node,
        Mark {
            key,
            at: record.seq(),
        },
    ))
}

fn first_required(record: &EventRecord) -> Option<Mark> {
    let handoff = record.data().read::<HandoffWritten>().ok()?;
    Some(Mark {
        key: B3Hash::digest(handoff.must_read.first()?.to_string().as_bytes()),
        at: record.seq(),
    })
}

#[derive(Default)]
struct Pair {
    room: Option<Address>,
    prior_of_predecessor: Option<RunId>,
    successor: Option<RunId>,
    ambiguous: bool,
    before: Calls,
    after: Calls,
    required: Option<Mark>,
    prior_claim: Option<(NodeId, Mark)>,
    first_claim: Option<Mark>,
    saw_claim: bool,
}

impl Pair {
    fn observe(&mut self, predecessor: RunId, record: &EventRecord) {
        if record.run() == predecessor {
            self.observe_before(record);
            return;
        }
        if record.kind() == EventKind::RunStarted {
            if predecessor_of(record) == Some(predecessor) {
                if !self.before.frozen()
                    || self.successor.is_some()
                    || self.prior_of_predecessor == Some(record.run())
                    || record.run() == RunId::CITY
                    || self.room.is_none()
                    || record.addr() != self.room.as_ref()
                {
                    self.ambiguous = true;
                } else {
                    self.successor = Some(record.run());
                }
            } else if Some(record.run()) == self.successor {
                self.ambiguous = true;
            }
            return;
        }
        if Some(record.run()) == self.successor && !self.after.frozen() {
            if record.kind() == EventKind::RoadmapClaimed && !self.saw_claim {
                self.saw_claim = true;
                self.first_claim = claimed(record).map(|(_, mark)| mark);
            }
            self.after.observe(record);
        }
    }

    fn observe_before(&mut self, record: &EventRecord) {
        let kind = record.kind();
        if kind == EventKind::RunStarted {
            self.prior_of_predecessor = predecessor_of(record);
            self.ambiguous |= self.room.is_some()
                || self.before.frozen()
                || record.addr().is_none()
                || self.prior_of_predecessor == Some(record.run());
            self.room = record.addr().cloned();
        }
        if self.room.is_none() || self.successor.is_some() {
            return;
        }
        if matches!(
            kind,
            EventKind::RoadmapFinished | EventKind::RoadmapSplit | EventKind::RoadmapBlocked
        ) && let Some((node, _)) = &self.prior_claim
        {
            let closed = record
                .data()
                .as_map()
                .get("node")
                .and_then(serde_json::Value::as_str)
                .and_then(|id| NodeId::parse(id).ok());
            if closed.as_ref() == Some(node) {
                self.prior_claim = None;
            }
        }
        if self.before.frozen() {
            return;
        }
        if kind == EventKind::RoadmapClaimed {
            self.prior_claim = claimed(record);
        }
        if kind == EventKind::HandoffWritten {
            self.required = first_required(record);
        }
        self.before.observe(record);
    }

    fn report(&self, predecessor: RunId, verified_lines: u64) -> Result<HandoffReport, AxError> {
        if self.room.is_none()
            || !self.before.frozen()
            || self.ambiguous
            || predecessor == RunId::CITY
        {
            return Err(AxError::failure(
                AxCode::InvalidArgs, "locate the handoff", predecessor.to_string(),
            ).with_recovery("give the id of one frozen run with an opening in this ledger and at most one successor in its room"));
        }
        Ok(HandoffReport {
            verified_lines,
            predecessor,
            successor: self.successor,
            first_required_file: self.after.required(self.required),
            first_roadmap_claim: compared(
                self.prior_claim.as_ref().map(|(_, mark)| *mark),
                self.first_claim,
            ),
            repeated_external_request: self.before.repeated_in(&self.after),
        })
    }
}

#[cfg(test)]
mod tests;
