// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

const CHILD: &str = "lab/helper";

#[test]
fn a_delegated_child_opens_on_its_mothers_account() {
    let mut rig = Rig::new(
        vec![rejected(), answer()],
        vec![
            Reply::answered(tool_completion(
                "handing it down",
                "tu_1",
                "delegate",
                serde_json::json!({
                    "room": CHILD,
                    "task": "measure the thing",
                    "goal": "a number, then stop",
                }),
            )),
            answer(),
        ],
        unpaced(),
    );
    rig.dispatch();
    rig.worker.land_the_rest().unwrap();
    let rooms = rig
        .records("run_started")
        .iter()
        .map(|line| (line["run"].clone(), line["addr"].clone()))
        .collect::<Vec<_>>();
    let child_accounts = rig
        .records("model_called")
        .iter()
        .filter(|line| {
            rooms
                .iter()
                .any(|(run, addr)| *run == line["run"] && addr == CHILD)
        })
        .map(|line| line["data"]["provider_account"]["account"].clone())
        .collect::<Vec<_>>();
    assert_eq!(
        child_accounts,
        [serde_json::json!("b")],
        "the child calls through its mother's account"
    );
    rig.assert_keys_stay_in_the_vault();
}
