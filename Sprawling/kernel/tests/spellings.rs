// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code"
)]

use kernel::event::record::SignalId;
use kernel::{ApprovalId, GoalId};
use proptest::prelude::*;
use serde::Serialize;

fn wire_word<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .unwrap()
        .as_str()
        .expect("a string on the wire")
        .to_owned()
}

proptest! {

    #[test]
    fn an_adopted_id_is_the_text_it_was_adopted_from(raw in "[a-z0-9-]{1,24}") {
        let approval = ApprovalId::new(raw.clone()).unwrap();
        prop_assert_eq!(approval.as_str(), raw.as_str());
        let goal = GoalId::new(raw.clone()).unwrap();
        prop_assert_eq!(goal.as_str(), raw.as_str());
        let signal = SignalId::parse(&raw).unwrap();
        prop_assert_eq!(signal.as_str(), raw.as_str());
        prop_assert_eq!(wire_word(&signal), raw.clone());
        prop_assert_eq!(SignalId::parse(&String::from(signal.clone())).unwrap(), signal);
    }
}
