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

use super::super::{Asked, City, Confidential, Reader, Verdict, check, export};
use super::{city, lines, parsed, person, run, write};

#[test]
fn a_bundle_is_not_recomputed_for_a_reader_it_was_not_exported_for() {
    let (dir, _) = city();
    let exported = export(dir.path(), &person()).unwrap();
    let widened = check(
        exported.bytes(),
        &Asked {
            city: Some(City {
                root: dir.path(),
                reader: Reader::Person(Confidential::Included),
            }),
            ..Asked::default()
        },
    );
    assert_eq!(
        (widened.holds(), widened.source),
        (
            false,
            Verdict::Unable {
                why: "exported for another reader than this check reads as; check it as the \
                      reader it was exported for, or export it again"
                    .to_owned()
            },
        )
    );
}

#[test]
fn a_script_end_tag_in_a_line_cannot_close_an_html_block() {
    let dir = tempfile::tempdir().unwrap();
    let written = lines(vec![
        (RunId::CITY, None, EventKind::CityInitialized, json!({})),
        (
            run(1),
            Some("lab/a"),
            EventKind::ToolCalled,
            json!({"tool": "</script><b>&"}),
        ),
    ]);
    write(dir.path(), &written, b"");
    let exported = export(dir.path(), &person()).unwrap();
    let text = String::from_utf8(exported.bytes().to_vec()).unwrap();
    let back = parsed(exported.bytes());
    assert_eq!(
        (
            text.contains('<') || text.contains('>') || text.contains('&'),
            back["events"][1]["line"].clone()
        ),
        (false, json!(String::from_utf8(written[1].clone()).unwrap()))
    );
}

#[test]
fn a_branch_only_bundle_can_still_be_read_but_cannot_be_recomputed() {
    let (dir, _) = city();
    let exported = export(dir.path(), &person()).unwrap();
    let text = std::str::from_utf8(exported.bytes()).unwrap();
    let version = super::super::PROJECTION_RULES;
    let earlier = text.replacen(&format!(r#""rules":{version}"#), r#""rules":4"#, 1);
    let checked = check(
        earlier.as_bytes(),
        &Asked {
            city: Some(City {
                root: dir.path(),
                reader: person().reader,
            }),
            ..Asked::default()
        },
    );
    assert_eq!(checked.structure, Verdict::Passed);
    assert!(matches!(checked.source, Verdict::Unable {why} if why.contains("projection rules 4")));
}
