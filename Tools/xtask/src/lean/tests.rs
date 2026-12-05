// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::{arms, code, inductives};

#[test]
fn a_roster_and_a_table_are_read_one_row_per_line() {
    let text = "inductive Reach where\n  | client\n  -- a comment row\n  | push (why : String)\n  \
                deriving Repr\n\ndef Reach.word : Reach → String\n  | .client => \"c\"\n  \
                | .push _ =>   .push   .x\ntheorem t : True := trivial\n";
    let blanked = code(text);
    let roster = inductives(&blanked);
    let table = arms(&blanked, "Reach.word").unwrap();
    let read: Vec<(usize, String, String)> = table
        .arms
        .into_iter()
        .map(|arm| (arm.line, arm.pattern, arm.value))
        .collect();
    assert_eq!(
        (
            roster["Reach"].line,
            roster["Reach"].names.clone(),
            table.line,
            read
        ),
        (
            1,
            vec!["client".to_owned(), "push".to_owned()],
            7,
            vec![
                (8, "client".to_owned(), String::new()),
                (9, "push".to_owned(), ".push .x".to_owned()),
            ]
        )
    );
    assert!(arms(&blanked, "Reach").is_none());
}
