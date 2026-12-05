// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use super::super::{PackContext, package};
use super::*;
use crate::offload::OffloadSite;
use storage::Cas;

#[test]
fn an_advisers_not_needed_acts_only_where_a_store_could_hold_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut cas = Cas::open(&dir.path().join("cas")).unwrap();
    let env = dir.path().join("env");
    std::fs::create_dir_all(&env).unwrap();
    let mut conversation = Conversation::new();
    conversation.push_task_lines(
        ("t", "g"),
        crate::conversation::Opening::FromJob,
        "the User",
        &[],
    );
    let mut adviser = Adviser::with(|_ask, _window| {
        Ok(kernel::event::record::AdviserAnswer::Noul {
            keep: false,
            confidence_bp: 9_000,
        })
    });
    let big = "The first sentence says what this result is about. ".repeat(400);
    let consultation = adviser.consult(Ask::noul("result", big.as_str()), &conversation, 5);
    let out = package(
        big.as_bytes(),
        PackContext {
            cap_bytes: 1_024,
            stamp: None,
            net_notice: false,
            steer: None,
            reminder: None,
            offload: Some(OffloadSite {
                cas: &mut cas,
                city_root: &env,
                room: &kernel::Address::parse("room").unwrap(),
                origin: crate::offload::tests::origin(),
            }),
            sieve: None,
            adviser: Some(consultation),
        },
    )
    .unwrap();
    assert!(
        out.content.contains("[offloaded: total"),
        "a result too big for the window leaves with a way back: {}",
        out.content
    );
    let small = "{\"ok\":true}";
    let consultation = adviser.consult(Ask::noul("result", small), &conversation, 5);
    let out = package(
        small.as_bytes(),
        PackContext {
            cap_bytes: 4_096,
            stamp: None,
            net_notice: false,
            steer: None,
            reminder: None,
            offload: Some(OffloadSite {
                cas: &mut cas,
                city_root: &env,
                room: &kernel::Address::parse("room").unwrap(),
                origin: crate::offload::tests::origin(),
            }),
            sieve: None,
            adviser: Some(consultation),
        },
    )
    .unwrap();
    assert_eq!(out.content, small, "a result that fits is not turned away");
    assert_eq!(out.events.len(), 2, "the answer is recorded either way");
}
