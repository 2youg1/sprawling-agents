// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{EventDraft, EventKind, EventRecord, GENESIS_PREV, Payload, RunId, TimeMs};
use proptest::prelude::*;

use super::*;
use crate::jsonl::CheckedLine;

pub(super) fn chain(count: u64, salt: u64) -> Vec<Vec<u8>> {
    let run = RunId::from_bytes([7u8; 16]);
    let mut prev = GENESIS_PREV;
    (0..count)
        .map(|i| {
            let draft = EventDraft {
                run,
                t: TimeMs::new(i.wrapping_add(salt)),
                who: "tester".to_owned(),
                addr: None,
                kind: EventKind::RunStarted,
                data: Payload::new(serde_json::Map::new()).unwrap(),
                ig: false,
            };
            let line = EventRecord::from_draft(draft, Seq::new(i), prev)
                .canonical_line()
                .unwrap();
            prev = chain_hash(&line);
            line
        })
        .collect()
}

fn walk(mut check: LineCheck, lines: &[Vec<u8>]) -> (Vec<CheckedLine>, LineCheck) {
    let accepted = lines
        .iter()
        .map(|line| check.advance(line).unwrap())
        .collect();
    (accepted, check)
}

proptest! {
    #[test]
    fn a_snapshot_plus_its_tail_is_the_whole_walk(count in 1u64..24, cut in any::<prop::sample::Index>()) {
        let lines = chain(count, 0);
        let at = cut.index(lines.len());
        let snapshot = ChainSnapshot::cut(1, Seq::new(u64::try_from(at).unwrap()), &lines[at], Vec::new());

        let (whole, end) = walk(LineCheck::at_genesis(), &lines);
        let (tail, resumed_end) = walk(snapshot.resume().unwrap(), &lines[at + 1..]);

        prop_assert_eq!(&tail[..], &whole[at + 1..]);
        prop_assert_eq!(resumed_end, end);
    }
}
