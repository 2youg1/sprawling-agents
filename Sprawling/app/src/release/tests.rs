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
    clippy::wildcard_enum_match_arm,
    reason = "test code"
)]

use super::{Built, Registries, judged};
use std::io::{BufRead, BufReader, Write};
use wire::{InstallChannel, ReleaseAnswer};

const INSTALLED_SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const NEWEST_SHA: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn registries(
    npm: &'static str,
    crates: &'static str,
    published: &'static str,
) -> (String, std::sync::mpsc::Receiver<String>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let (agents, seen) = std::sync::mpsc::channel();
    let compared = format!("GET /compare/{NEWEST_SHA}...{INSTALLED_SHA} ");
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut head = Vec::new();
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line.trim().is_empty() {
                    break;
                }
                head.push(line);
            }
            let body = if head[0].contains("/github") {
                published
            } else if head[0].contains("/compare") {
                if head[0].starts_with(&compared) {
                    r#"{"status":"behind"}"#
                } else {
                    r#"{"status":"diverged"}"#
                }
            } else if head[0].contains("/crates") {
                crates
            } else {
                npm
            };
            let agent = head
                .iter()
                .find_map(|line| {
                    line.to_ascii_lowercase()
                        .strip_prefix("user-agent:")
                        .map(|it| it.trim().to_owned())
                })
                .unwrap_or_default();
            agents.send(agent).unwrap();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });
    (base, seen)
}

#[test]
fn an_unreadable_nightly_does_not_hide_a_valid_older_one() {
    let (base, _seen) = registries(
        r#"{"version":"0.0.9-pre.261005"}"#,
        r#"{"crate":{"max_version":"1.0.0"}}"#,
        r#"[{"tag_name":"nightly-261107-bc930372","draft":false,"published_at":"2026-11-07T00:00:00Z","target_commitish":"bc930372"},{"tag_name":"nightly-261106-bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","draft":false,"published_at":"2026-11-06T00:00:00Z","target_commitish":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}]"#,
    );
    let at = Registries {
        npm: &format!("{base}/npm"),
        crates: &format!("{base}/crates"),
        github: &format!("{base}/github"),
        compare: &format!("{base}/compare"),
    };
    let mine = Built::Nightly(
        super::NightlyBuild::new(&format!("nightly-261105-{INSTALLED_SHA}"), INSTALLED_SHA)
            .unwrap(),
    );
    match judged(mine, InstallChannel::Archive, &at) {
        ReleaseAnswer::Stands { newest, .. } => {
            assert_eq!(newest.version, format!("nightly-261106-{NEWEST_SHA}"));
        }
        other => panic!("not judged: {other:?}"),
    }
}
