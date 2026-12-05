// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn recall(shown: &ReadShown, addr: &Address, stamp: &Stamp, want: Span) -> Recall {
    shown.recall(addr, stamp, "lab/file.txt", want)
}

fn observed(total: u64, bytes: usize, digest: Option<B3Hash>) -> Observation {
    Observation::new(total, bytes, digest)
}

fn window(addr: Address, stamp: Stamp, span: Span, observed: Observation) -> Claim {
    Claim::window(addr, stamp, span, observed)
}

#[test]
fn windows_cover_only_what_they_actually_delivered() {
    let file = tempfile::NamedTempFile::new().unwrap();
    let stamp = Stamp::of(file.path()).unwrap().unwrap();
    let addr = Address::parse("lab/file.txt").unwrap();
    let shown = ReadShown::default();
    shown.stage(
        "call-1",
        window(
            addr.clone(),
            stamp.clone(),
            Span {
                offset: 10,
                lines: 20,
            },
            observed(100, 4_000, None),
        ),
    );
    shown.admit("call-1");
    shown.confirm(&BTreeSet::new());

    assert_eq!(
        recall(
            &shown,
            &addr,
            &stamp,
            Span {
                offset: 10,
                lines: 20
            },
        ),
        Recall::Repeat(Answer {
            lines: 20,
            total_lines: 100
        })
    );
    assert_eq!(
        recall(
            &shown,
            &addr,
            &stamp,
            Span {
                offset: 0,
                lines: 100
            },
        ),
        Recall::Fresh
    );
    assert_eq!(
        recall(
            &shown,
            &addr,
            &stamp,
            Span {
                offset: 25,
                lines: 10
            },
        ),
        Recall::Fresh
    );
}
