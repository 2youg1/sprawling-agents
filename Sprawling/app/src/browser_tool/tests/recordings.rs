// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

pub(super) fn recorded() -> Recording {
    let mut mirror = Session::new();
    let context = ContextId::parse("c1").expect("a literal id");
    let mut recording = Recording::new();
    let begin = mirror
        .begin(SessionRequest::default())
        .expect("a session begins");
    recording.answer(&begin, json!({ "sessionId": "s1" }));
    let tree = mirror.tree().expect("the tree is asked for");
    recording.answer(&tree, json!({ "contexts": [{ "context": "c1" }] }));
    let mut answer = |verb: Value, snapshot: Option<&PageSnapshot>, results: Vec<Value>| {
        let frames = Verb::read(&args(verb))
            .expect("the verb reads")
            .frames(&mut mirror, &context, snapshot)
            .expect("the frames build");
        for (frame, result) in frames.iter().zip(results) {
            recording.answer(frame, result);
        }
    };
    answer(
        json!({ "action": "open", "url": "https://example.test/" }),
        None,
        vec![json!({}), string_result("\"ready\"")],
    );
    let page = json!([
        { "role": "button", "name": "Place order" },
        { "role": "textbox", "name": "Quantity" },
    ]);
    answer(
        json!({ "action": "snapshot" }),
        None,
        vec![string_result(&page.to_string())],
    );
    let looked = PageSnapshot::read(1, &page).expect("the tree reads");
    answer(
        json!({ "action": "act", "generation": 1, "ref": "e1", "kind": "click" }),
        Some(&looked),
        vec![json!({ "result": { "type": "undefined" } })],
    );
    answer(
        json!({ "action": "screenshot" }),
        None,
        vec![json!({ "data": ONE_RED_PIXEL })],
    );
    recording
}

pub(super) fn tool(cas_at: &std::path::Path) -> BrowserTool {
    let cas = Cas::open(cas_at).expect("a cas opens in a fresh directory");
    BrowserTool::new(Role::Building, Box::new(recorded()), cas, origin()).expect("the tool builds")
}

pub(super) fn origin() -> storage::BlockOrigin {
    storage::BlockOrigin {
        run: kernel::RunId::from_bytes([7; 16]),
        building: kernel::Address::parse("lab").expect("a building address"),
    }
}
