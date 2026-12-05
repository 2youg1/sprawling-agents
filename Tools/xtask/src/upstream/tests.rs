// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn one_row(where_to_look: &str, tracked: &str) -> String {
    format!(
        "| Project | Licence | What is followed | Where to look | Tracked to |\n\
         |---|---|---|---|---|\n\
         | [yetone/magpie](https://github.com/yetone/magpie) | MIT | the gateway | {where_to_look} | {tracked} |\n"
    )
}

#[test]
fn two_paths_in_one_row_are_refused() {
    let text = one_row(
        "`docs/reference.md`, `docs/integrating.md`",
        "`3438b7bd9c56`",
    );
    let found = judge(&text);
    let violation = found.first().expect("one violation");
    assert_eq!(violation.gate, "upstream");
    assert!(violation.location.ends_with(":3"), "{}", violation.location);
    assert!(
        violation.violation.contains("exactly one backticked path"),
        "{}",
        violation.violation
    );
    assert!(
        violation.alternative.contains("own row"),
        "{}",
        violation.alternative
    );
}
