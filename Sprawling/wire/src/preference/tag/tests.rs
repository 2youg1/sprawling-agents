// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::{PreferencePatch, PreferencesAnswer};

fn tagged(room: &str, began: u64, tags: &[&str]) -> SessionTags {
    SessionTags {
        city: Address::parse("harbour").unwrap(),
        room: Address::parse(room).unwrap(),
        began: Seq::new(began),
        tags: tags.iter().map(|tag| Tag::parse(tag).unwrap()).collect(),
    }
}

#[test]
fn the_city_is_part_of_a_sessions_name() {
    let mut held = PreferencesAnswer::default();
    let other = SessionTags {
        city: Address::parse("fjord").unwrap(),
        ..tagged("hall/mayor", 3, &["b"])
    };
    held.apply(PreferencePatch::Tags(tagged("hall/mayor", 3, &["a"])));
    held.apply(PreferencePatch::Tags(other.clone()));
    assert_eq!(held.tags, vec![other, tagged("hall/mayor", 3, &["a"])]);
}
