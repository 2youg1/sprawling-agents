// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::event::Who;
use kernel::ledger::chain_hash;
use kernel::{Address, B3Hash, EventDraft, GENESIS_PREV, Locator, RunId, Seq};

use super::*;

struct Kept {
    lines: Vec<EventDraft>,
    refs: Vec<EventRef>,
    next: Seq,
    prev: B3Hash,
}

impl Kept {
    fn new() -> Kept {
        Kept {
            lines: Vec::new(),
            refs: Vec::new(),
            next: Seq::FIRST,
            prev: GENESIS_PREV,
        }
    }

    fn kinds(&self) -> Vec<EventKind> {
        self.lines.iter().map(|line| line.kind).collect()
    }
}

impl Ledger for Kept {
    fn append(&mut self, draft: EventDraft) -> Result<EventRef, AxError> {
        let record = kernel::EventRecord::from_draft(draft.clone(), self.next, self.prev);
        self.prev = chain_hash(&record.canonical_line()?);
        self.next = self.next.next()?;
        self.lines.push(draft);
        self.refs.push(record.to_ref());
        Ok(record.to_ref())
    }
}

struct Owned {
    addr: Address,
    job: Locator,
    by: Who,
}

fn owned() -> Owned {
    let addr = Address::parse("lab/room1").unwrap();
    let job = Locator::parse(&format!("file:{}/JOB.md@{}", addr.as_str(), "a".repeat(40))).unwrap();
    Owned {
        addr,
        job,
        by: Who::Person,
    }
}

fn charter(owned: &Owned) -> Charter<'_> {
    Charter {
        pictures: &[],
        run: RunId::from_bytes([7; 16]),
        who: "lab/room1",
        addr: &owned.addr,
        task: "close the loop",
        goal: "the harness answers",
        job: &owned.job,
        parent: None,
        predecessor: None,
        dispatched_by: &owned.by,
        routing: None,
        skills: &[],
        policy: kernel::RunPolicy::of(kernel::Mode::Work),
        naming: None,
        opening: None,
        generation: None,
        agent: None,
        effort: None,
    }
}

fn handoff(owned: &Owned) -> Handoff {
    Handoff::new(
        vec![owned.job.clone()],
        "close the loop".to_owned(),
        "not recorded".to_owned(),
        "a harness ran it".to_owned(),
        "not recorded".to_owned(),
    )
    .unwrap()
}

#[test]
fn a_lost_session_freezes_cancelled_with_no_answer() {
    let owned = owned();
    let mut ledger = Kept::new();
    let mut clock = 0u64;
    let mut now = || {
        clock = clock.saturating_add(1);
        Ok(TimeMs::new(clock))
    };
    let run = HarnessRun::open(charter(&owned), &mut ledger, &mut now).unwrap();
    let completion = run
        .abandon(&mut ledger, &handoff(&owned), None, TimeMs::new(9))
        .unwrap();

    assert_eq!(completion, Completion::Cancelled);
    assert_eq!(
        ledger.kinds(),
        vec![
            EventKind::CheckpointCommitted,
            EventKind::RunStarted,
            EventKind::HandoffWritten,
            EventKind::RunFrozen,
        ]
    );
}
