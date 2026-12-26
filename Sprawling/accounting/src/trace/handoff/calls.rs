// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeMap;

use kernel::event::record::{ToolAnswer, ToolCalled, ToolResult};
use kernel::{B3Hash, Effect, EventKind, EventRecord, Locator, Payload, Seq};
use runtime::ReadTool;
use serde_json::Value;

use super::{Mark, Observation, compared};

const CALL_LIMIT: usize = 1024;

enum Request {
    Read(B3Hash),
    External(B3Hash),
}

struct Pending {
    name: B3Hash,
    request: Request,
}

#[derive(Default)]
pub(super) struct Calls {
    pending: BTreeMap<B3Hash, Option<Pending>>,
    reads: BTreeMap<B3Hash, Seq>,
    external: BTreeMap<B3Hash, Seq>,
    read_gap: bool,
    external_gap: bool,
    frozen: bool,
}

impl Calls {
    pub(super) fn frozen(&self) -> bool {
        self.frozen
    }

    pub(super) fn observe(&mut self, record: &EventRecord) {
        let kind = record.kind();
        if kind == EventKind::RunFrozen {
            self.frozen = true;
        } else if kind == EventKind::ToolCalled {
            self.called(record.data());
        } else if kind == EventKind::ToolResult {
            self.answered(record);
        }
    }

    fn called(&mut self, data: &Payload) {
        let Ok(call) = data.read::<ToolCalled>() else {
            self.read_gap = true;
            self.external_gap = true;
            return;
        };
        let id = B3Hash::digest(call.id.as_bytes());
        if let Some(prior) = self.pending.get_mut(&id) {
            *prior = None;
            self.read_gap = true;
            self.external_gap = true;
            return;
        }
        if call.id.trim().is_empty()
            || call.id.contains("secret:redacted")
            || self.pending.len() >= CALL_LIMIT
        {
            self.read_gap = true;
            self.external_gap = true;
            return;
        }
        let request = request_of(&call);
        if request.is_none() {
            if call.name.as_str() == ReadTool::NAME {
                self.read_gap = true;
            } else if call.effect.is_none() || external(&call) {
                self.external_gap = true;
            }
        }
        self.pending.insert(
            id,
            request.map(|request| Pending {
                name: B3Hash::digest(call.name.as_str().as_bytes()),
                request,
            }),
        );
    }

    fn answered(&mut self, record: &EventRecord) {
        let Ok(answer) = record.data().read::<ToolResult>() else {
            self.read_gap = true;
            self.external_gap = true;
            return;
        };
        let id = B3Hash::digest(answer.tool_use_id.as_bytes());
        let Some(slot) = self.pending.get_mut(&id) else {
            if answer.name.as_str() == ReadTool::NAME {
                self.read_gap = true;
            } else {
                self.external_gap = true;
            }
            return;
        };
        let Some(pending) = slot.take() else {
            return;
        };
        let gap = match &pending.request {
            Request::Read(_) => &mut self.read_gap,
            Request::External(_) => &mut self.external_gap,
        };
        if pending.name != B3Hash::digest(answer.name.as_str().as_bytes())
            || record.data().as_map().contains_key("error")
        {
            *gap = true;
            return;
        }
        let ToolAnswer::Answered { result } = answer.answer else {
            *gap = true;
            return;
        };
        let fields = result.as_map();
        if fields.contains_key("error")
            || fields
                .get("isError")
                .is_some_and(|flag| flag != &Value::Bool(false))
            || fields
                .get("ok")
                .is_some_and(|flag| flag != &Value::Bool(true))
            || fields
                .get("_meta")
                .and_then(|meta| meta.get(agent_protocols::EFFECT_META_KEY))
                .is_some_and(|flag| flag != &Value::Bool(false))
        {
            *gap = true;
            return;
        }
        match pending.request {
            Request::Read(key) => {
                if answer.attachments.is_empty()
                    && fields.get("path").and_then(locator) == Some(key)
                    && full_text(&result)
                {
                    self.reads.entry(key).or_insert(record.seq());
                } else {
                    *gap = true;
                }
            }
            Request::External(key) => {
                self.external.entry(key).or_insert(record.seq());
            }
        }
    }

    fn external_complete(&self) -> bool {
        self.frozen
            && !self.external_gap
            && !self
                .pending
                .values()
                .flatten()
                .any(|call| matches!(call.request, Request::External(_)))
    }

    pub(super) fn required(&self, expected: Option<Mark>) -> Observation {
        let Some(expected) = expected else {
            return Observation::Unknown;
        };
        if let Some(at) = self.reads.get(&expected.key) {
            return Observation::Matched {
                before: expected.at,
                after: *at,
            };
        }
        if !self.frozen
            || self.read_gap
            || self
                .pending
                .values()
                .flatten()
                .any(|call| matches!(call.request, Request::Read(_)))
        {
            return Observation::Unknown;
        }
        compared(Some(expected), earliest(&self.reads))
    }

    pub(super) fn repeated_in(&self, after: &Self) -> Observation {
        if let Some((before, after)) = after
            .external
            .iter()
            .filter_map(|(key, at)| self.external.get(key).map(|prior| (*prior, *at)))
            .min_by_key(|(_, at)| *at)
        {
            return Observation::Matched { before, after };
        }
        if !self.external_complete() || !after.external_complete() {
            return Observation::Unknown;
        }
        compared(earliest(&self.external), earliest(&after.external))
    }
}

fn earliest(rows: &BTreeMap<B3Hash, Seq>) -> Option<Mark> {
    rows.iter()
        .map(|(key, at)| Mark { key: *key, at: *at })
        .min_by_key(|mark| mark.at)
}

fn full_text(result: &Payload) -> bool {
    let fields = result.as_map();
    let Some(text) = fields.get("text").and_then(Value::as_str) else {
        return false;
    };
    !fields.contains_key("next_offset")
        && !fields.contains_key("offset")
        && fields
            .get("unchanged")
            .is_none_or(|flag| flag == &Value::Bool(false))
        && fields
            .get("bytes")
            .is_none_or(|count| count == &Value::from(text.len()))
        && fields
            .get("total_lines")
            .is_none_or(|count| count == &Value::from(text.split_inclusive('\n').count()))
}

fn locator(value: &Value) -> Option<B3Hash> {
    let location = Locator::parse(value.as_str()?).ok()?;
    Some(B3Hash::digest(location.to_string().as_bytes()))
}

fn external(call: &ToolCalled) -> bool {
    matches!(
        call.effect,
        Some(
            Effect::Egress
                | Effect::Connector { .. }
                | Effect::Spend
                | Effect::AttachUserBrowser { .. }
        )
    )
}

fn request_of(call: &ToolCalled) -> Option<Request> {
    let effect = call.effect.as_ref()?;
    if call.name.as_str() == ReadTool::NAME {
        let args = call.args.as_map();
        if *effect != Effect::Read
            || args
                .get("offset")
                .is_some_and(|line| !matches!(line.as_u64(), Some(0 | 1)))
            || args
                .get("limit")
                .is_some_and(|limit| limit.as_u64().is_none_or(|n| n == 0))
        {
            return None;
        }
        return locator(args.get(ReadTool::FILE_PATH)?).map(Request::Read);
    }
    if !external(call) {
        return None;
    }
    let identity = serde_json::to_string(&(&call.name, effect, &call.args)).ok()?;
    (!identity.contains("secret:redacted"))
        .then(|| Request::External(B3Hash::digest(identity.as_bytes())))
}
