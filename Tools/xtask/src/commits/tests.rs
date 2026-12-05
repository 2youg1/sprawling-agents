// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::findings;

#[test]
fn an_uncarded_subject_and_a_misspelt_ruling_are_refused() {
    let messages = [
        "fix the thing\n",
        "CS5.7b: lower-case index\n",
        "CS5: no index\n",
        "CS5.7B:no space\n",
        "Merge branch 'x'\n",
        "CS5.7B: ok subject\n\nVerdict: approved\n",
        "CS5.7B: ok subject\n\nVerdict: user-approved, twice\n",
        "",
    ];
    assert_eq!(
        messages.map(|message| findings(message).len()),
        [1, 1, 1, 1, 1, 1, 1, 1]
    );
}
