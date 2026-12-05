// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::event::Payload;

fn line(golden: &str) -> Payload {
    serde_json::from_str(golden).unwrap()
}

#[test]
fn a_restoration_this_build_cannot_name_leaves_the_paths_readable() {
    let read = line(r#"{"paths":["file:a"],"restoration":{"buried":"x"}}"#)
        .read::<FileDiscarded>()
        .unwrap();
    assert_eq!(
        read,
        FileDiscarded {
            paths: vec!["file:a".to_owned()],
            restoration: None,
        }
    );
}
