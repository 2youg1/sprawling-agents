// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::float_arithmetic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    clippy::wildcard_enum_match_arm,
    clippy::let_underscore_must_use,
    clippy::let_underscore_untyped,
    reason = "test code"
)]

use super::super::*;
use crate::worker::CommandDesk;
use crate::worker::*;

#[test]
fn a_cancel_reaches_the_run_it_cancels_without_waiting_for_it_to_end() {
    let desk = CommandDesk::default();
    let mine = RunId::CITY;
    let other = kernel::RunId::from_bytes([7u8; 16]);
    let key = |material: &[u8]| kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, material);

    let nobody = || wire::Reply::nowhere();
    desk.post(
        wire::Command::Steer {
            run: other,
            text: "not for me".to_owned(),
            images: Vec::new(),
            idem: key(b"not for me"),
        },
        nobody(),
    );
    desk.post(
        wire::Command::Steer {
            run: mine,
            text: "  measure it in metres  ".to_owned(),
            images: Vec::new(),
            idem: key(b"measure it in metres"),
        },
        nobody(),
    );
    desk.post(
        wire::Command::Cancel {
            run: mine,
            idem: key(b"cancel"),
        },
        nobody(),
    );

    assert!(matches!(desk.interrupt_for(mine, None), Interrupt::Cancel));
    let Interrupt::Steer { speaker, text, .. } = desk.interrupt_for(mine, None) else {
        panic!("the steer for this run is still waiting");
    };
    assert_eq!(speaker, runtime::conversation::Speaker::Person);
    assert_eq!(text, "measure it in metres");
    assert!(matches!(desk.interrupt_for(mine, None), Interrupt::None));

    let Some(wire::Command::Steer { run, .. }) = desk.take() else {
        panic!("a command for another run is not consumed by this one");
    };
    assert_eq!(run, other);
}

#[test]
fn a_drive_can_be_handed_to_another_thread() {
    fn crosses_threads<T: Send + 'static>() {}
    crosses_threads::<Driving>();
}
