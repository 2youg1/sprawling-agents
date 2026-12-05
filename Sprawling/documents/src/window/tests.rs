// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::encoding::Reading;

fn whole(source: &[u8]) -> Lifted<'_> {
    Lifted {
        at: 0,
        bytes: source,
        size: offset(source.len()),
    }
}

fn span(start: u64, end: u64) -> Span {
    Span::new(start, end).unwrap()
}

fn read_through(format: Format, source: &[u8]) -> Vec<Window> {
    let Reading::Text(encoding) = Reading::of(source) else {
        panic!("the fixture is text");
    };
    let size = offset(source.len());
    let mut windows = vec![head(format, encoding, source).unwrap()];
    while let Some(last) = windows.last().filter(|window| window.span.end() < size) {
        let wanted = span(last.span.end(), size);
        let lift = lift(wanted, size);
        let (from, to) = lift.within(source.len()).unwrap();
        let lifted = Lifted {
            at: lift.start(),
            bytes: &source[from..to],
            size,
        };
        windows.push(cut(encoding, lifted, wanted).unwrap());
    }
    windows
}

#[test]
fn windows_read_end_to_end_give_back_every_byte() {
    let paragraph = "行尾双空格  \r\n接续行。\n\n".repeat(4_000);
    let fixtures: Vec<(Format, Vec<u8>)> = vec![
        (
            Format::Markdown,
            format!("\u{feff}{paragraph}").into_bytes(),
        ),
        (
            Format::Plain,
            "one  \r\ntwo\n\r\n\tlast  ".repeat(9_000).into_bytes(),
        ),
        (Format::Plain, "段".repeat(50_000).into_bytes()),
        (Format::Plain, utf16_le(&"a\u{1d11e}b\r\n".repeat(20_000))),
    ];
    for (format, source) in fixtures {
        let windows = read_through(format, &source);
        assert!(windows.len() > 1, "{format:?} fits one window");
        let mut cursor = 0;
        let mut rebuilt = Vec::new();
        for window in &windows {
            assert_eq!(window.span.start(), cursor);
            assert!(window.span.len() <= WINDOW_BYTES_MAX);
            let (from, to) = window.span.within(source.len()).unwrap();
            rebuilt.extend_from_slice(&source[from..to]);
            cursor = window.span.end();
        }
        assert_eq!(rebuilt, source);
        let text: String = windows.iter().map(|window| window.text.as_str()).collect();
        let Reading::Text(encoding) = Reading::of(&source) else {
            panic!("text");
        };
        assert_eq!(text, encoding.decode(&source).unwrap());
    }
}

fn utf16_le(text: &str) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
    bytes
}

#[test]
fn a_utf16_window_keeps_to_whole_units_and_whole_pairs() {
    let source = utf16_le("\u{1d11e}x");
    let window = cut(Encoding::Utf16Le, whole(&source), span(5, 8)).unwrap();
    assert_eq!(window.span, span(2, 8));
    assert_eq!(window.text, "\u{1d11e}x");
    let window = cut(Encoding::Utf16Le, whole(&source), span(0, 5)).unwrap();
    assert_eq!(window.span, span(0, 2));
    assert_eq!(window.text, "\u{feff}");
}
