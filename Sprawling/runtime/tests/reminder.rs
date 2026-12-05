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

use kernel::model::message_payload;
use kernel::{
    Address, AxError, B3Hash, BuildingPolicy, ContentBlock, EventDraft, EventRef, GENESIS_PREV,
    Ledger, Locator, Model, ModelRequest, ModelReturn, ModelUsage, Payload, RunId, Seq, TimeMs,
    Tokens, ToolCall, ToolName,
};
use runtime::handoff::Handoff;
use runtime::prefix::{FrozenPrefix, FrozenSegment, SegmentSlot};
use runtime::run::{RunHooks, RunPlan, drive};
use runtime::turn::CallShape;
use runtime::{Interrupt, SafePoint};

struct SinkLedger {
    seq: u64,
}

impl Ledger for SinkLedger {
    fn append(&mut self, draft: EventDraft) -> Result<EventRef, AxError> {
        let record = kernel::EventRecord::from_draft(draft, Seq::new(self.seq), GENESIS_PREV);
        self.seq = self.seq.saturating_add(1);
        Ok(record.to_ref())
    }
}

struct MeteredModel {
    reported: Vec<u64>,
    seen: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
}

impl Model for MeteredModel {
    fn call(&mut self, req: &ModelRequest) -> Result<ModelReturn, AxError> {
        self.seen
            .borrow_mut()
            .push(format!("{:?}", req.chat.messages));
        let input = self.reported.remove(0);
        let calls = if self.reported.is_empty() {
            Vec::new()
        } else {
            vec![ToolCall {
                id: format!("t-{input}"),
                name: ToolName::parse("status").unwrap(),
                args: Payload::empty(),
            }]
        };
        let mut returned = ModelReturn::bare(
            message_payload(&[ContentBlock::Text {
                text: "working".to_owned(),
            }])
            .unwrap(),
            calls,
        );
        returned.usage = Some(ModelUsage {
            input_tokens: Tokens::new(input),
            ..ModelUsage::default()
        });
        Ok(returned)
    }
}

fn plan(window: u64) -> RunPlan {
    let addr = Address::parse("lab/room1").unwrap();
    RunPlan {
        pictures: Vec::new(),
        run: RunId::from_bytes([9; 16]),
        who: "resident".to_owned(),
        addr: addr.clone(),
        task: "fill the window".to_owned(),
        goal: "until told".to_owned(),
        opening: runtime::Opening::FromJob,
        job: Locator::parse(&format!("file:{}/JOB.md@{}", addr.as_str(), "a".repeat(40))).unwrap(),
        parent: None,
        predecessor: None,
        dispatched_by: kernel::event::Who::Person,
        routing: None,
        run_policy: runtime::PolicyCell::new(kernel::RunPolicy::of(kernel::Mode::Work)),
        naming: None,
        inherited: Vec::new(),
        shape: CallShape {
            model: "metered".to_owned(),
            generation: kernel::FrozenGeneration {
                max_tokens: kernel::Ceiling::new(4096),
                ..kernel::FrozenGeneration::default()
            },
            effort: None,
            context_tokens: window,
        },
        second_threshold: None,
        context_lock: None,
        succession: std::sync::Arc::new(std::sync::Mutex::new(runtime::SuccessionDesk::new())),
        context: runtime::ContextReading::default(),
        prefix: FrozenPrefix::assemble(
            FrozenSegment::new(SegmentSlot::City, b"city".to_vec()),
            FrozenSegment::new(SegmentSlot::Building, b"building".to_vec()),
            FrozenSegment::new(SegmentSlot::Resident, b"resident".to_vec()),
            FrozenSegment::new(SegmentSlot::Run, b"run".to_vec()),
        )
        .unwrap(),
        policy: BuildingPolicy::default(),
        tools: Vec::new(),
        skills: Vec::new(),
        retries: kernel::Retries::UntilHalted,
    }
}

fn handoff() -> Handoff {
    Handoff::new(
        vec![Locator::parse(&format!("cas:b3-{}", B3Hash::digest(b"x"))).unwrap()],
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    )
    .unwrap()
}

#[test]
fn status_reports_the_count_of_the_call_that_asked() {
    let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let mut model = MeteredModel {
        reported: vec![300, 400, 500],
        seen,
    };
    let plan = plan(1_000);
    let status = runtime::StatusTool::new(runtime::StatusSnapshot {
        who: "resident".to_owned(),
        addr: Address::parse("lab/room1").unwrap(),
        policy: kernel::RunPolicy::of(kernel::Mode::Work),
        ctx_limit: Tokens::new(1_000),
        trust: "trusted".to_owned(),
        write_domain: "lab/room1".to_owned(),
        locks: Vec::new(),
        worktree: std::path::PathBuf::from("lab/room1"),
        signals_pending: 0,
        provider_mode: runtime::ProviderMode::Normal,
        neighbours: 0,
    })
    .unwrap()
    .metering(plan.context.clone());
    let heard = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let lines = std::rc::Rc::clone(&heard);
    let mut ledger = SinkLedger { seq: 1 };
    let mut tick = 0u64;
    let mut now = move || {
        tick = tick.saturating_add(1);
        Ok(TimeMs::new(tick))
    };
    let mut interrupt = |_: SafePoint| Interrupt::None;
    let mut invoke = |call: &ToolCall, _: TimeMs| {
        let outcome = kernel::Tool::invoke(&status, call)?;
        let text = serde_json::to_value(&outcome.result).unwrap()["text"]
            .as_str()
            .unwrap()
            .to_owned();
        lines.borrow_mut().extend(
            text.lines()
                .filter(|line| line.starts_with("ctx:"))
                .map(str::to_owned),
        );
        Ok(outcome)
    };
    let mut hooks = RunHooks {
        now: &mut now,
        monotonic_us: &mut || 0,
        interrupt: &mut interrupt,
        checkpoint: None,
        invoke: &mut invoke,
        writes: &|_: &kernel::ToolCall| kernel::Writes::Domain,
        wait: &mut |_: TimeMs| runtime::NextCall::Allowed,
        deltas: None,
    };
    drive(plan, &mut ledger, &mut model, &mut hooks, &handoff()).unwrap();
    assert_eq!(
        *heard.borrow(),
        vec!["ctx: 300/1000".to_owned(), "ctx: 400/1000".to_owned()]
    );
}
