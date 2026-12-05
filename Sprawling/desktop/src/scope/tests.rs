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

use super::*;

fn reach(tool: ToolName, title: Option<&str>) -> Reach<'_> {
    Reach {
        tool,
        title,
        process: None,
    }
}

#[test]
fn a_damaged_scope_file_closes_the_scope_rather_than_opening_it() {
    for text in ["windows = [", "windows = 3", "widnows = [\"*\"]"] {
        let scope = Scope::parse(text);
        assert!(
            scope
                .admits(&reach(ToolName::Act, Some("Notepad")))
                .is_err(),
            "{text}"
        );
    }
}

#[test]
fn a_listed_window_is_admitted_and_an_unlisted_one_is_not() {
    let scope = Scope::parse("windows = [\"*Notepad*\", \"Calculator\"]\n");
    assert!(
        scope
            .admits(&reach(ToolName::Act, Some("a.txt — Notepad")))
            .is_ok()
    );
    assert!(
        scope
            .admits(&reach(ToolName::Snapshot, Some("Calculator")))
            .is_ok()
    );
    let refused = scope
        .admits(&reach(ToolName::Screenshot, Some("Password Manager")))
        .expect_err("an unlisted window is refused");
    assert_eq!(refused.as_error()["data"]["code"], "E_GATE_DENIED");
    assert!(
        refused.as_error()["data"]["recovery"]
            .as_str()
            .unwrap()
            .contains("DESKTOP.toml")
    );

    let by_process = Scope::parse("processes = [\"Notepad.exe\"]\n");
    let named = |process| Reach {
        tool: ToolName::Snapshot,
        title: None,
        process: Some(process),
    };
    assert!(by_process.admits(&named("NOTEPAD.EXE")).is_ok());
    assert!(by_process.admits(&named("notepad2.exe")).is_err());

    assert!(
        scope
            .admits(&reach(ToolName::Act, Some("Calculator Plus")))
            .is_err()
    );
}

#[test]
fn an_empty_allowlist_admits_no_window() {
    let scope = Scope::parse("record = true\nclipboard = true\n");
    assert!(
        scope
            .admits(&reach(ToolName::Act, Some("Notepad")))
            .is_err()
    );
    assert!(scope.admits(&reach(ToolName::Clipboard, None)).is_ok());
}

#[test]
fn a_window_this_scope_does_not_list_is_not_even_reported() {
    let scope = Scope::parse("windows = [\"*Notepad*\"]\n");
    let admitted = scope
        .admits(&reach(ToolName::Windows, None))
        .expect("listing windows names none by nature");
    assert!(admitted.visible("a.txt — Notepad", "notepad.exe"));
    assert!(!admitted.visible("Vault — 1Password", "1password.exe"));
    assert!(!admitted.visible("Board minutes.docx — Word", "winword.exe"));
}

#[test]
fn a_recording_hears_the_one_device_the_scope_file_names() {
    let scope = Scope::parse(
        "windows = [\"Notepad\"]\nrecord = true\nsound = \"Microphone (USB Audio)\"\n",
    );
    let heard = scope
        .admits(&reach(ToolName::Record, Some("Notepad")))
        .map(|admitted| admitted.sound().map(str::to_owned).ok());
    assert_eq!(heard.ok(), Some(Some("Microphone (USB Audio)".to_owned())));
}
