// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use proptest::prelude::*;

use super::*;
use crate::tools::chosen_path::CityRoot;

pub(super) fn reference_cut(
    offset: u64,
    limit: u16,
    text: &str,
) -> (String, Option<usize>, Option<usize>) {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let total = lines.len();
    let start = match usize::try_from(offset) {
        Ok(start) if start < total => start,
        Ok(_) | Err(_) => return (String::new(), Some(total), None),
    };
    let ceiling = start.saturating_add(usize::from(limit)).min(total);
    let budget = kernel::consts_policy::INTERVAL_CAP_BYTES;
    let mut end = start;
    let mut spent = 0usize;
    while end < ceiling {
        let Some(line) = lines.get(end) else { break };
        let after = spent.saturating_add(line.len());
        if after > budget && end > start {
            break;
        }
        spent = after;
        end = end.saturating_add(1);
    }
    let taken = lines.get(start..end).unwrap_or_default().concat();
    if end < total {
        (taken, Some(total), Some(end))
    } else {
        (taken, None, None)
    }
}

fn texts() -> impl Strategy<Value = String> {
    let line = prop_oneof![
        8 => "[a-z ]{0,12}",
        1 => (0usize..40_000).prop_map(|len| "x".repeat(len)),
    ];
    (
        proptest::collection::vec(line, 0..700),
        any::<bool>(),
        "\r?",
    )
        .prop_map(|(lines, ends_open, cr)| {
            let mut text = lines.join(&format!("{cr}\n"));
            if !ends_open && !text.is_empty() {
                text.push('\n');
            }
            text
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    #[test]
    fn the_cut_agrees_with_the_one_it_replaced(
        text in texts(),
        offset in prop_oneof![0u64..800, Just(u64::MAX)],
        limit in 1u16..=512,
    ) {
        let taken = Interval { offset, limit }.cut(&text);
        prop_assert_eq!(
            (taken.text, taken.total_lines, taken.next_offset),
            reference_cut(offset, limit, &text)
        );
    }

    #[test]
    fn a_handle_read_answers_what_the_judged_path_answers(
        bytes in proptest::collection::vec(any::<u8>(), 0..4096),
        text in "[a-z\n\r]{0,4096}",
        raw in any::<bool>(),
    ) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("lab")).unwrap();
        let content = if raw { bytes } else { text.into_bytes() };
        std::fs::write(dir.path().join("lab").join("file.txt"), content).unwrap();
        let answers = both(dir.path(), open_everywhere(), "lab/file.txt");
        prop_assert_eq!(&answers.0, &answers.1);
    }
}

fn open_everywhere() -> ReadBound {
    Arc::new(|_: &kernel::Address| kernel::ReadVerdict::Open)
}

fn both(root: &Path, bound: ReadBound, asked: &str) -> (String, String) {
    let city = CityRoot::anchor(root, "read").unwrap();
    let addr = kernel::Address::parse(asked).unwrap();
    let print = |answer: Result<super::engine::Looked, AxError>| match answer {
        Ok(super::engine::Looked::Text { text, .. }) => format!("ok {text:?}"),
        Ok(super::engine::Looked::Unchanged { answer, .. }) => format!("unchanged {answer:?}"),
        Err(err) => format!("err {}", serde_json::to_string(&err).unwrap()),
    };
    (
        print(super::engine::text_of(super::engine::Request {
            city: &city,
            addr: &addr,
            asked,
            bound: &*bound,
            shown: &crate::tools::ReadShown::default(),
            want: crate::tools::Span {
                offset: 0,
                lines: u64::from(super::LINE_CAP),
            },
        })),
        print(super::engine::judged_read(&city, &addr, asked, &*bound)),
    )
}
