// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::sync::Arc;
use std::time::{Duration, Instant};

use proptest::prelude::*;

use super::{Gate, QUEUE_WAIT_MAX, Queue, Turn};
use crate::concurrency::{MaxInFlight, Permits};

#[derive(Debug, Clone)]
enum Step {
    Arrive,
    Attempt(usize),
    GiveBack,
    Shed(usize),
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        Just(Step::Arrive),
        (0usize..16).prop_map(Step::Attempt),
        Just(Step::GiveBack),
        (0usize..16).prop_map(Step::Shed),
    ]
}

proptest! {

    #[test]
    fn grants_follow_arrival(
        cap in 1u32..=4,
        trace in proptest::collection::vec(step(), 0..200),
    ) {
        let now = Instant::now();
        let mut queue = Queue::over(Permits::new(MaxInFlight::try_from(cap).unwrap()));
        let mut granted: Vec<u64> = Vec::new();
        let mut held = 0u32;
        for step in trace {
            match step {
                Step::Arrive => {
                    queue.arrive();
                }
                Step::Attempt(pick) if !queue.waiting.is_empty() => {
                    let ticket = queue.waiting[pick % queue.waiting.len()];
                    if queue.try_take(ticket, now) == Turn::Granted {
                        granted.push(ticket);
                        held += 1;
                    }
                }
                Step::Shed(pick) if !queue.waiting.is_empty() => {
                    let ticket = queue.waiting[pick % queue.waiting.len()];
                    queue.shed(ticket);
                }
                Step::GiveBack if held > 0 => {
                    queue.permits.give_back();
                    held -= 1;
                }
                Step::Attempt(_) | Step::Shed(_) | Step::GiveBack => {}
            }
        }
        prop_assert!(
            granted.windows(2).all(|pair| pair[0] < pair[1]),
            "permits went to tickets out of arrival order: {granted:?}"
        );
    }
}

fn gate_of(cap: u32) -> Arc<Gate> {
    Arc::new(Gate::admitting(MaxInFlight::try_from(cap).unwrap()))
}

const URL: &str = "http://127.0.0.1:1/v1/messages";

#[test]
#[ignore = "a wall-clock instrument; just bench runs it"]
fn instrument_provider_queue() {
    const HOLD: Duration = Duration::from_millis(2);
    for callers in [16usize, 64] {
        let gate = gate_of(4);
        let mut waits: Vec<Duration> = (0..callers)
            .map(|_| {
                let gate = Arc::clone(&gate);
                std::thread::spawn(move || {
                    let asked = Instant::now();
                    let held = gate
                        .admit(crate::endpoint::fakes::monotonic, QUEUE_WAIT_MAX, URL)
                        .unwrap();
                    let waited = asked.elapsed();
                    std::thread::sleep(HOLD);
                    drop(held);
                    waited
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|lane| lane.join().unwrap())
            .collect();
        waits.sort_unstable();
        let at = |per_mille: usize| waits[(waits.len() * per_mille / 1_000).min(waits.len() - 1)];
        println!(
            "instrument_provider_queue callers={callers} max_in_flight=4 hold_us={} samples={} p50_us={} p99_us={} p999_us={} max_us={} machine={}-{}",
            HOLD.as_micros(),
            waits.len(),
            at(500).as_micros(),
            at(990).as_micros(),
            at(999).as_micros(),
            waits[waits.len() - 1].as_micros(),
            std::env::consts::OS,
            std::env::consts::ARCH
        );
    }
}
