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

use std::num::NonZeroU16;

use super::{drawn, live, screen, transcript};
use crate::scene::{Activity, Entry, Inline, Quiet, Scene};

#[test]
fn a_control_sequence_inside_a_reply_reaches_the_screen_as_a_mark() {
    let entries = vec![Entry::Reply {
        said: "clear\u{1b}[2Jthe screen".to_owned(),
    }];
    let scene = Scene::inline(&Inline {
        columns: 80,
        rows: 4,
        erase: 0,
        previous: None,
        entries: &entries,
        live: None,
    });
    let (bytes, _) = drawn(&scene);
    let written = String::from_utf8(bytes.clone()).unwrap();
    assert!(
        written.contains("clear\u{fffd}[2Jthe screen"),
        "{written:?}"
    );
    let (shown, _) = screen(80, 4, &[bytes]);
    assert!(shown.contains("the screen"), "{shown}");
}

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
fn a_frame_without_a_live_region_leaves_the_cursor_shown() {
    let entries = vec![Entry::Note {
        said: "the city exits without a handoff".to_owned(),
    }];
    let scene = Scene::inline(&Inline {
        columns: 80,
        rows: 4,
        erase: 0,
        previous: None,
        entries: &entries,
        live: None,
    });
    let (bytes, _) = drawn(&scene);
    let mut parser =
        vt100::Parser::new(NonZeroU16::new(4).unwrap(), NonZeroU16::new(80).unwrap(), 0);
    parser.process(&bytes);
    assert!(!parser.screen().hide_cursor());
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
fn a_two_row_window_keeps_the_address_and_opening_instruction() {
    let scene = Scene::quiet(&Quiet {
        columns: 60,
        rows: 2,
        url: "http://127.0.0.1:7341/",
        code: "K7M2QX9P",
        key: None,
        transient: Some("the city is closing"),
    });
    let (bytes, _) = drawn(&scene);
    let (shown, _) = screen(60, 2, &[bytes]);
    assert_eq!(
        shown,
        "                   http://127.0.0.1:7341/\n                   Enter WebUI · Esc CLI"
    );
}

#[test]
fn growing_a_frame_preserves_the_complete_output() {
    let entries = [Entry::Reply {
        said: "hello world ".repeat(8192),
    }];
    let scene = Scene::inline(&Inline {
        columns: 80,
        rows: 24,
        erase: 0,
        previous: None,
        entries: &entries,
        live: None,
    });
    let mut grown = Vec::new();
    let frame = crate::draw(&scene, &mut grown).unwrap();
    assert!(grown.len() > 16 * 1024);
    let mut reserved = Vec::with_capacity(64 * 1024 * 1024 + 1);
    assert_eq!(crate::draw(&scene, &mut reserved), Ok(frame));
    assert_eq!(reserved, grown);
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
