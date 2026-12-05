// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]

use std::cell::RefCell;

use super::super::ledger::Journal;
use super::super::recovery::{ModelCall, Segment, SegmentOutcome, recover};
use super::super::*;
use super::helpers::*;

struct Scripted<'t> {
    name: &'static str,
    trace: &'t RefCell<Vec<(&'static str, AxCode)>>,
    answer: Option<SegmentOutcome>,
}

impl Segment for Scripted<'_> {
    fn attempt(&mut self, failure: &AxError, _call: &mut ModelCall<'_, '_>) -> SegmentOutcome {
        self.trace.borrow_mut().push((self.name, *failure.code()));
        self.answer
            .take()
            .unwrap_or_else(|| SegmentOutcome::Skipped(failure.clone()))
    }
}

pub(super) fn wire_mismatch() -> AxError {
    AxError::failure(
        AxCode::WireMismatch,
        "translate wire",
        "tool_calls[0].arguments: cut",
    )
    .with_recovery("check that the endpoint's dialect matches the provider")
}

pub(super) fn provider_wobble() -> AxError {
    AxError::failure(
        AxCode::Provider,
        "call provider",
        "https://example answered 503",
    )
    .retriable()
    .with_recovery(
        "the watchdog backs off and sends the same request again, until the run's retry limit or a Halt",
    )
}

fn request() -> ModelRequest<'static> {
    ModelRequest {
        policy: BuildingPolicy::default(),
        segments: prefix().segment_hashes(),
        chat: ChatRequest::empty("script", kernel::Ceiling::new(512).unwrap()),
    }
}

pub(super) fn model_return() -> ModelReturn {
    ModelReturn::bare(
        kernel::model::message_payload(&[ContentBlock::Text {
            text: "recovered".to_owned(),
        }])
        .unwrap(),
        Vec::new(),
    )
}

#[test]
fn the_relay_asks_segments_in_order_and_stops_at_the_first_recovery() {
    let trace = RefCell::new(Vec::new());
    let mut one = Scripted {
        name: "one",
        trace: &trace,
        answer: Some(SegmentOutcome::Skipped(wire_mismatch())),
    };
    let mut two = Scripted {
        name: "two",
        trace: &trace,
        answer: Some(SegmentOutcome::Recovered(model_return())),
    };
    let mut three = Scripted {
        name: "three",
        trace: &trace,
        answer: Some(SegmentOutcome::Failed(provider_wobble())),
    };
    let mut ledger = TestLedger::new();
    let mut model = OneShotModel { calls: Vec::new() };
    let request = request();
    let mut clock = stopped(1);
    let mut lines = lines();
    let mut journal = Journal::open(&mut lines, TimeMs::new(1), &mut clock);
    let mut call = ModelCall::open(&mut journal, &mut ledger, &mut model, &request);
    let outcome = recover(
        &mut [&mut one, &mut two, &mut three],
        &mut call,
        wire_mismatch(),
    );
    match outcome {
        SegmentOutcome::Recovered(_) => {}
        other => panic!("the second segment recovered, got {other:?}"),
    }
    assert_eq!(
        trace.into_inner(),
        vec![("one", AxCode::WireMismatch), ("two", AxCode::WireMismatch)],
        "the relay asks in roster order and stops at the first recovery"
    );
}
