// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use std::num::NonZeroU16;

use crate::part::{Ending, Outcome, Verdict};
use crate::scene::{Activity, Composer, Entry, Inline, Live, Menu, Scene, TimeOfDay, Waiting};

fn at(h: u32, m: u32, s: u32) -> Option<TimeOfDay> {
    TimeOfDay::from_seconds(h * 3600 + m * 60 + s)
}

fn screen(columns: u16, rows: u16, frames: &[Vec<u8>]) -> (String, (u16, u16)) {
    let mut parser = vt100::Parser::new(
        NonZeroU16::new(rows).unwrap(),
        NonZeroU16::new(columns).unwrap(),
        0,
    );
    for frame in frames {
        parser.process(frame);
    }
    let screen = parser.screen();
    let shown: Vec<String> = screen
        .rows(0, columns)
        .map(|row| row.trim_end().to_owned())
        .collect();
    let text = shown.join("\n").trim_end().to_owned();
    (text, screen.cursor_position())
}

fn drawn(scene: &Scene) -> (Vec<u8>, crate::Frame) {
    let mut into = Vec::new();
    let frame = crate::draw(scene, &mut into).unwrap();
    (into, frame)
}

fn transcript() -> Vec<Entry> {
    vec![
        Entry::Banner {
            city: "~/cities/first".to_owned(),
            address: "127.0.0.1:7341".to_owned(),
            url: "http://127.0.0.1:7341/".to_owned(),
        },
        Entry::You {
            at: at(1, 24, 31),
            said: "the readings report double-counts August; find where and fix it".to_owned(),
        },
        Entry::Head {
            at: at(1, 24, 33),
            resident: "mayor".to_owned(),
            facts: vec!["deepseek-flash".to_owned(), "work".to_owned()],
        },
        Entry::Reasoning { characters: 1521 },
        Entry::Tool {
            at: at(1, 24, 35),
            name: "read".to_owned(),
            subject: "lab/report/data/readings.csv".to_owned(),
            took_us: Some(1_076),
            outcome: Outcome::Answered,
        },
        Entry::Tool {
            at: at(1, 24, 38),
            name: "exec".to_owned(),
            subject: "python scripts/summary.py --month 08".to_owned(),
            took_us: Some(2_606_000),
            outcome: Outcome::Failed,
        },
        Entry::Reply {
            said: "summary.py groups by `city` and then by `month`, but the August rows are read twice: `load()` appends the cached frame to the fresh one instead of replacing it.".to_owned(),
        },
        Entry::Tool {
            at: at(1, 24, 44),
            name: "edit".to_owned(),
            subject: "lab/report/scripts/summary.py".to_owned(),
            took_us: Some(842),
            outcome: Outcome::Answered,
        },
        Entry::Resolved {
            at: at(1, 24, 50),
            verdict: Verdict::Approved,
            what: "exec  python scripts/summary.py --month 08".to_owned(),
        },
        Entry::Ended {
            at: at(1, 25, 15),
            ending: Ending::Done,
            took_s: Some(44),
        },
    ]
}

fn live<'a>(typed: &'a str, cursor: usize, menu: Option<Menu<'a>>) -> Live<'a> {
    Live {
        waiting: Some(Waiting {
            what: "exec  cargo test -p report",
            more: 0,
        }),
        activity: Some(Activity::Calling("exec")),
        asking: None,
        replying: None,
        composer: Composer {
            typed,
            cursor,
            placeholder: "to the Mayor…",
            room: "hall/mayor",
            offer: "deepseek-flash · high",
        },
        menu,
    }
}

#[test]
fn a_session_reads_as_one_left_edge_with_times_beside_it() {
    let entries = transcript();
    let scene = Scene::inline(&Inline {
        columns: 80,
        rows: 24,
        erase: 0,
        previous: None,
        entries: &entries,
        live: Some(live("make the August total a test too", 32, None)),
    });
    let (bytes, frame) = drawn(&scene);
    let written = String::from_utf8(bytes.clone()).unwrap();
    assert!(
        written.contains("  Type \x1b[0;1m/web\x1b[0;2m to open the WebUI"),
        "{written:?}"
    );
    let (shown, cursor) = screen(80, 24, &[bytes]);
    let wanted = [
        "sprawling  ~/cities/first           127.0.0.1:7341  Type /web to open the WebUI",
        "",
        "01:24:31  › the readings report double-counts August; find where and fix it",
        "",
        "01:24:33  ● mayor  deepseek-flash · work",
        "            ▸ reasoning 1,521 characters",
        "01:24:35  ◇ read     lab/report/data/readings.csv                1.0 ms",
        "01:24:38  ◇ exec     python scripts/summary.py --month 08         2.6 s  failed",
        "",
        "            summary.py groups by `city` and then by `month`, but the August",
        "            rows are read twice: `load()` appends the cached frame to the fresh",
        "            one instead of replacing it.",
        "",
        "01:24:44  ◇ edit     lab/report/scripts/summary.py               842 µs",
        "01:24:50  ✓ approved  exec  python scripts/summary.py --month 08",
        "01:25:15  ■ done · 44 s",
        "",
        "",
        "          ? exec  cargo test -p report                       y approve   n deny",
        "          ◇ exec running",
        "",
        "          make the August total a test too",
        "          ────────────────────────────────╌╌╌┄┄┄",
        "          hall/mayor                                      deepseek-flash · high",
    ]
    .join("\n");
    println!("{shown}");
    assert_eq!(shown, wanted);
    assert_eq!(cursor, (21, 42));
    assert_eq!(frame.cursor_row, 4);
}

#[test]
fn the_composer_sits_at_the_bottom_while_the_window_has_room() {
    let entries = vec![Entry::Banner {
        city: "~/cities/first".to_owned(),
        address: "127.0.0.1:7341".to_owned(),
        url: "http://127.0.0.1:7341/".to_owned(),
    }];
    let mut resting = live("", 0, None);
    resting.waiting = None;
    resting.activity = None;
    let scene = Scene::inline(&Inline {
        columns: 80,
        rows: 12,
        erase: 0,
        previous: None,
        entries: &entries,
        live: Some(resting),
    });
    let (bytes, frame) = drawn(&scene);
    let (shown, cursor) = screen(80, 12, &[bytes]);
    let wanted = [
        "sprawling  ~/cities/first           127.0.0.1:7341  Type /web to open the WebUI",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "          to the Mayor…",
        "          ──╌╌╌┄┄┄",
        "          hall/mayor                                      deepseek-flash · high",
    ]
    .join("\n");
    assert_eq!(shown, wanted);
    assert_eq!(cursor, (9, 10));
    assert_eq!(frame.cursor_row, 1);
}

#[test]
fn a_narrow_window_drops_the_times_and_keeps_every_line_inside_it() {
    let entries = transcript();
    let scene = Scene::inline(&Inline {
        columns: 40,
        rows: 60,
        erase: 0,
        previous: None,
        entries: &entries,
        live: Some(live("一二三四五六七八九十一二三四五六七八九十", 20, None)),
    });
    let (bytes, _) = drawn(&scene);
    let (shown, _) = screen(40, 60, &[bytes]);
    println!("{shown}");
    for row in shown.lines() {
        assert!(row.chars().count() <= 39, "{row}");
        assert!(!row.starts_with("01:"), "{row}");
    }
}

mod edges;
