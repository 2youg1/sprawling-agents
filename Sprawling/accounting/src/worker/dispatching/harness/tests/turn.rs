// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::sync::{Arc, Mutex};

use kernel::event::record::RunFrozen;
use kernel::{Completion, EventKind, Payload};
use serde_json::json;

use super::{Heard, Step, city_with, dispatch, opening, played, records, said, worker};

#[test]
fn a_harness_that_writes_a_known_key_shape_is_refused_and_reported_before_the_freeze() {
    let (dir, _, ledger) = city_with("pi");
    let token = ["sk-ant-api03-", "Zx9yQ2mK4pL7", "vB1nC5tR8sD3"].concat();
    let mut script = opening();
    script.extend([
        Step::Write("lab/room1/key.env", format!("KEY={token}\n")),
        said("wrote the key"),
        Step::Answer(json!({ "stopReason": "end_turn" })),
        Step::Drain,
    ]);
    let mut worker = worker(
        dir.path(),
        played(script, Arc::new(Mutex::new(Heard::default()))),
    );

    let refused = worker.handle(dispatch("lab/room1", None)).unwrap_err();
    assert_eq!(refused.code(), &kernel::AxCode::SecretEgress);

    let all = records(&ledger);
    let blocked = all
        .iter()
        .find(|record| record.kind() == EventKind::SecretEgressBlocked)
        .expect("the refused closing commit is booked");
    let report: kernel::event::record::SecretEgressBlocked = blocked.data().read().unwrap();
    assert_eq!(report.withheld[0].path, "lab/room1/key.env");
    assert_eq!(report.withheld[0].line, 1);
    assert_eq!(report.withheld[0].reason, "anthropic");
    let frozen = all
        .iter()
        .find(|record| record.kind() == EventKind::RunFrozen)
        .expect("the refused run still freezes");
    assert_eq!(
        frozen.data(),
        &Payload::of(&RunFrozen::of_failure(
            &Completion::Cancelled,
            Some(&refused)
        ))
        .unwrap(),
        "the freeze names the refusal that stopped the run"
    );
    assert!(
        blocked.seq() < frozen.seq(),
        "the report precedes the freeze"
    );
    assert!(!all.iter().any(|record| {
        record
            .canonical_line()
            .unwrap()
            .windows(token.len())
            .any(|window| window == token.as_bytes())
    }));
}
