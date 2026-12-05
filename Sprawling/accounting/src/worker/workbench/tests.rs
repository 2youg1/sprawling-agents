// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use crate::worker::fixture::*;
use crate::worker::*;

#[test]
fn a_signal_one_run_sends_is_read_by_the_run_that_pulls_it() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let (base_url, provider) = fake_openai(
        &["m-local"],
        vec![
            tool_completion(
                "telling room2",
                "tu_1",
                "signal",
                serde_json::json!({
                    "action": "send",
                    "to": "lab/room2",
                    "kind": "mention",
                    "text": "the kiln is free after four",
                }),
            ),
            completion("told them", None),
            tool_completion(
                "checking",
                "tu_2",
                "signal",
                serde_json::json!({ "action": "pull" }),
            ),
            completion("read it", None),
        ],
    );
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    for (n, room) in ["lab/room1", "lab/room2"].into_iter().enumerate() {
        worker
            .handle(wire::Command::Dispatch {
                addr: Address::parse(room).unwrap(),
                task: "talk to the neighbour".to_owned(),
                goal: "one message, then stop".to_owned(),
                policy: kernel::RunPolicy::of(kernel::Mode::Work),
                idem: kernel::IdemKey::derive(
                    &RunId::CITY,
                    kernel::Seq::new(u64::try_from(n).unwrap()),
                    b"dispatch",
                ),
                session: None,
                resume: None,
                images: Vec::new(),
                effort: None,
                model: None,
            })
            .unwrap();
    }

    let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
    let history: String = verified
        .raw_lines()
        .iter()
        .map(|line| String::from_utf8_lossy(line).into_owned())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(
        history.contains("signal_enqueued"),
        "a signal a tool sent is a fact the history keeps"
    );
    assert!(
        history.contains("signal_consumed"),
        "and taking it is a second fact, written by whoever took it"
    );

    let asked = provider.bodies().join("\n");
    assert!(
        asked.contains("the kiln is free after four"),
        "the point of the mechanism is that the other resident reads it"
    );
}
