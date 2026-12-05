// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use super::{drawn, live, screen, transcript};
use crate::scene::{Activity, Entry, Inline, Scene};

#[test]
fn a_scene_cut_short_is_refused_rather_than_read_past() {
    let entries = transcript();
    let scene = Scene::inline(&Inline {
        columns: 80,
        rows: 24,
        erase: 0,
        previous: None,
        entries: &entries,
        live: None,
    });
    let bytes = scene.bytes();
    for cut in [1, 7, bytes.len() / 2, bytes.len() - 1] {
        let short = Scene::from_bytes_for_tests(&bytes[..cut]);
        let mut into = Vec::new();
        assert_eq!(
            crate::draw(&short, &mut into),
            Err(crate::Refused::Malformed)
        );
        assert!(into.is_empty());
    }
}

#[test]
fn a_narrow_activity_row_distinguishes_model_and_tool() {
    let mut narrow = live("", 0, None);
    narrow.waiting = None;
    for (activity, expected) in [
        (Activity::Thinking, "≈ thinking"),
        (Activity::Calling("python"), "◇ python running"),
    ] {
        narrow.activity = Some(activity);
        let scene = Scene::inline(&Inline {
            columns: 28,
            rows: 6,
            erase: 0,
            previous: None,
            entries: &[],
            live: Some(narrow.clone()),
        });
        let (bytes, _) = drawn(&scene);
        let (shown, _) = screen(28, 6, &[bytes]);
        assert_eq!(shown.lines().nth(1), Some(expected), "{shown}");
    }
}

#[test]
fn a_later_frame_keeps_the_end_of_the_reply_above_the_composer() {
    let mut resting = live("", 0, None);
    resting.waiting = None;
    resting.activity = None;
    let first = Scene::inline(&Inline {
        columns: 80,
        rows: 12,
        erase: 0,
        previous: None,
        entries: &[],
        live: Some(resting.clone()),
    });
    let (first_bytes, first_frame) = drawn(&first);
    let second = Scene::inline(&Inline {
        columns: 80,
        rows: 12,
        erase: first_frame.cursor_row,
        previous: None,
        entries: &[Entry::Reply {
            said: "first line\nsecond line\nthird line\nunique reply tail".to_owned(),
        }],
        live: Some(resting),
    });
    let (second_bytes, _) = drawn(&second);
    let (shown, _) = screen(80, 12, &[first_bytes, second_bytes]);
    assert!(shown.contains("unique reply tail"), "{shown}");
    assert!(
        shown.find("unique reply tail") < shown.find("to the Mayor…"),
        "{shown}"
    );
}
