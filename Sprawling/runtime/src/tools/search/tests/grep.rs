// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn an_argument_ignoring_would_mislead_is_refused_and_one_it_would_not_is_left() {
    let dir = city();
    let tool = SearchTool::new(dir.path(), everywhere()).unwrap();
    let with = |key: &str, value: Value| {
        tool.invoke(&call(&[
            ("pattern", Value::String("the ledger".to_owned())),
            (key, value),
        ]))
    };

    let refused: Vec<(AxCode, bool)> = [
        with("multiline", Value::Bool(true)),
        with("type", Value::String("rust".to_owned())),
        with("offset", Value::from(64)),
    ]
    .into_iter()
    .map(|asked| {
        let err = asked.unwrap_err();
        (*err.code(), !err.recovery().is_empty())
    })
    .collect();
    assert_eq!(refused, vec![(AxCode::InvalidArgs, true); 3]);
    for (key, value) in [
        ("-n", Value::Bool(true)),
        ("head_limit", Value::from(5)),
        ("multiline", Value::Bool(false)),
        ("offset", Value::from(0)),
    ] {
        assert_eq!(
            with(key, value).unwrap().result.as_map()["count"],
            2,
            "{key}"
        );
    }
}
