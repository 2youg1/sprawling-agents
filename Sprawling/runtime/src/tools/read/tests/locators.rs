// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn only_lab() -> ReadBound {
    Arc::new(|addr: &kernel::Address| {
        if addr.as_str().starts_with("vault") {
            kernel::ReadVerdict::Confidential
        } else {
            kernel::ReadVerdict::Open
        }
    })
}

#[test]
fn a_malformed_locator_is_refused_in_one_sentence() {
    let dir = tempfile::tempdir().unwrap();
    let tool = ReadTool::new(
        dir.path(),
        Arc::new(Mutex::new(Catalog::new())),
        only_lab(),
        Path::new("no-store"),
    )
    .unwrap();
    let refused = tool.invoke(&call("cas:b3-not-a-hash")).unwrap_err();
    assert_eq!(
        refused.recovery(),
        "write a Locator as `cas:b3-<hash>` or `file:<address>@<commit>`, as the ledger spells it"
    );
}
