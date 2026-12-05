// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]

use kernel::{EventKind, RunId};
use serde_json::json;

use super::super::{
    Asked, BUNDLE_BLOCK, City, Confidential, Reader, Verdict, check, embed, export,
};
use super::{lines, person, run, write};

const CSP: &str = "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; \
                   script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:; \
                   connect-src 'none'; base-uri 'none'; form-action 'none'\">";

fn page(head: &str, body: &str) -> String {
    format!(
        "<!doctype html><html><head>{CSP}<meta charset=\"utf-8\"><title>day</title>{head}\
         </head><body>{body}</body></html>"
    )
}

#[test]
fn an_embedded_page_holds_the_bundle_byte_for_byte_and_passes_both_static_items() {
    let dir = tempfile::tempdir().unwrap();
    let written = lines(vec![
        (RunId::CITY, None, EventKind::CityInitialized, json!({})),
        (
            run(1),
            Some("lab/a"),
            EventKind::ToolCalled,
            json!({"tool": "</script><img src=https://example.com/a.png>"}),
        ),
    ]);
    write(dir.path(), &written, b"");
    let bundle = export(dir.path(), &person()).unwrap();
    let made = embed(
        page(BUNDLE_BLOCK, "<p data-seq=\"1\">a call</p>").as_bytes(),
        &bundle,
    )
    .unwrap();
    let found = check(
        &made,
        &Asked {
            city: Some(City {
                root: dir.path(),
                reader: Reader::Person(Confidential::Withheld),
            }),
            ..Asked::default()
        },
    );
    assert_eq!(
        (
            found.holds(),
            found.digest,
            found.structure,
            found.source,
            found.offline,
        ),
        (
            true,
            Some(bundle.digest()),
            Verdict::Passed,
            Verdict::Passed,
            Verdict::Passed,
        )
    );
}
