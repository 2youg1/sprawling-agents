// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::{Attempt, Shape, grade};
use std::collections::BTreeMap;

fn wanting(path: &str, value: &str) -> BTreeMap<String, String> {
    let mut wanted = BTreeMap::new();
    wanted.insert(path.to_owned(), value.to_owned());
    wanted
}

fn attempt(shape: Shape, before: &str, returned: &str) -> Attempt {
    Attempt {
        shape,
        before: before.to_owned(),
        returned: returned.to_owned(),
        touching: vec!["plan/one/state".to_owned()],
        wanted: wanting("plan/one/state", "done"),
    }
}

#[test]
fn a_corpus_that_does_not_parse_refuses_rather_than_scoring() {
    let broken = grade(&attempt(Shape::Json, "{not json", "{}"));
    assert!(broken.is_err());
}

#[test]
fn nothing_tried_recommends_nothing() {
    assert_eq!(super::recommended(&super::tally(&[])), None);
}
