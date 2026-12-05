// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn a_document_without_headings_has_no_structure_rather_than_a_failure() {
    assert!(structure_of("just prose, no headings\n").is_empty());
}
