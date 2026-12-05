// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn no_default_lists_itself_as_earlier() {
    for doc in Shipped::ALL {
        let current = B3Hash::digest(doc.text().as_bytes()).to_string();
        assert!(!doc.earlier().contains(&current.as_str()), "{doc:?}");
    }
}
