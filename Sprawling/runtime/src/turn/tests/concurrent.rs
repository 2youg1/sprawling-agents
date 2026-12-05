// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(clippy::disallowed_methods)]

use super::super::*;
use super::helpers::*;
use crate::bench::{BenchOutcome, Clearance, Ticket, ToolBench};
use crate::conversation::Opening;
use kernel::{Effect, IdemKey, Seq, Tool, ToolOutcome};

struct Read(kernel::ToolMeta);

impl Tool for Read {
    fn meta(&self) -> &kernel::ToolMeta {
        &self.0
    }

    fn invoke(&self, _call: &ToolCall) -> Result<ToolOutcome, AxError> {
        Ok(ToolOutcome {
            result: Payload::empty(),
            attachments: Vec::new(),
        })
    }
}

pub(super) struct Placed {
    pub(super) bench: ToolBench,
    next: u64,
}

impl Placed {
    pub(super) fn new() -> Placed {
        let domain =
            kernel::WriteDomain::new(vec![kernel::Address::parse("lab").unwrap()]).unwrap();
        let mut bench = ToolBench::new(domain);
        bench
            .register(Box::new(Read(kernel::ToolMeta {
                name: kernel::ToolName::parse("read").unwrap(),
                disclosure: "reads a file".to_owned(),
                params: Payload::empty(),
                effect: Effect::Read,
                cost_tier: kernel::CostTier::Free,
                timeout: None,
                render: kernel::RenderIntent::Generic,
                temporal: kernel::Temporal::Timeless,
            })))
            .unwrap();
        Placed { bench, next: 0 }
    }

    fn key(&mut self) -> IdemKey {
        let at = self.next;
        self.next = at.saturating_add(1);
        IdemKey::derive(&run_id(), Seq::new(at), b"read")
    }
}

fn answer(outcome: BenchOutcome) -> Result<ToolOutcome, AxError> {
    match outcome {
        BenchOutcome::Ran { outcome, .. } | BenchOutcome::Duplicate { outcome } => Ok(outcome),
        BenchOutcome::Refused { refusal } => Err(*refusal),
    }
}

impl ConcurrentInvoke for Placed {
    fn meta_of(&self, call: &ToolCall) -> Option<&kernel::ToolMeta> {
        self.bench.meta_of(&call.name)
    }

    fn admit(&mut self, call: &ToolCall, t: TimeMs) -> Admitted {
        let key = self.key();
        match self.bench.clear(call, &key, t) {
            Ok(Clearance::Cleared(ticket)) => Admitted::Cleared(ticket),
            Ok(Clearance::Answered(outcome)) => Admitted::Answered(answer(outcome)),
            Err(refused) => Admitted::Answered(Err(refused)),
        }
    }

    fn tool(&self, ticket: &Ticket) -> Result<&dyn Tool, AxError> {
        self.bench.tool_for(ticket)
    }

    fn account(
        &mut self,
        _call: &ToolCall,
        ticket: Ticket,
        answered: Result<ToolOutcome, AxError>,
    ) -> Result<ToolOutcome, AxError> {
        self.bench.account(ticket, answered).and_then(answer)
    }
}

fn call(id: &str, tool: &str) -> ToolCall {
    ToolCall {
        id: id.to_owned(),
        name: kernel::ToolName::parse(tool).unwrap(),
        args: Payload::empty(),
    }
}

pub(super) fn waved<'h>(
    turn: Turn<'h, Assembling>,
    ledger: &mut TestLedger,
    calls: Vec<ToolCall>,
) -> Turn<'h, ToolWave> {
    let mut model = OneShotModel { calls };
    let mut conversation = Conversation::new();
    conversation.push_task_lines(
        ("read three files", "three reads"),
        Opening::FromJob,
        "the User",
        &[],
    );
    let turn = advance(
        turn.assemble(
            Interrupt::None,
            ledger,
            RunPrompt::new(&prefix(), &mut PromptRecord::default()),
            &conversation,
            &[],
            &shape(),
        )
        .unwrap(),
    );
    advance(
        turn.call(
            Interrupt::None,
            ledger,
            &mut model,
            &BuildingPolicy::default(),
            Generating::Unwatched,
        )
        .unwrap(),
    )
}

#[derive(Debug, Clone, Copy)]
enum Path {
    OneAtATime,
    ReadsAtOnce,
}

struct Stamping {
    placed: Placed,
    reading: crate::clock::ClockReading,
    path: Path,
    seen: Vec<TimeMs>,
}

impl ConcurrentInvoke for Stamping {
    fn meta_of(&self, call: &ToolCall) -> Option<&kernel::ToolMeta> {
        match self.path {
            Path::OneAtATime => None,
            Path::ReadsAtOnce => self.placed.meta_of(call),
        }
    }

    fn admit(&mut self, call: &ToolCall, t: TimeMs) -> Admitted {
        self.placed.admit(call, t)
    }

    fn tool(&self, ticket: &Ticket) -> Result<&dyn Tool, AxError> {
        self.placed.tool(ticket)
    }

    fn account(
        &mut self,
        call: &ToolCall,
        ticket: Ticket,
        answered: Result<ToolOutcome, AxError>,
    ) -> Result<ToolOutcome, AxError> {
        self.seen.extend(self.reading.latest());
        self.placed.account(call, ticket, answered)
    }
}

#[test]
fn a_stamp_the_face_reads_is_the_moment_its_answer_records() {
    for path in [Path::OneAtATime, Path::ReadsAtOnce] {
        let reading = crate::clock::ClockReading::default();
        let kept = reading.clone();
        let mut next = 100u64;
        let mut now = move || -> Result<TimeMs, AxError> {
            next = next.checked_add(1).unwrap();
            kept.keep(TimeMs::new(next));
            Ok(TimeMs::new(next))
        };
        let mut ledger = TestLedger::new();
        let mut lines = lines();
        let begun = Turn::begin(&mut lines, TimeMs::new(100), &mut now);
        let turn = waved(
            begun,
            &mut ledger,
            vec![call("c1", "read"), call("c2", "read")],
        );
        let mut face = Stamping {
            placed: Placed::new(),
            reading,
            path,
            seen: Vec::new(),
        };
        let recording = advance(
            turn.execute_concurrent(Interrupt::None, &mut ledger, &mut face, &mut |_| {
                Interrupt::None
            })
            .unwrap(),
        );
        advance(recording.record(Interrupt::None, &mut ledger).unwrap());
        lines.barrier(&mut ledger).unwrap();
        let answered: Vec<TimeMs> = ledger
            .lines
            .iter()
            .map(|line| serde_json::from_slice::<serde_json::Value>(line).unwrap())
            .filter(|line| line["kind"] == "tool_result")
            .map(|line| TimeMs::new(line["t"].as_u64().unwrap()))
            .collect();
        assert_eq!(face.seen, answered, "{path:?}");
    }
}
