// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn streams_depend_on_identity_not_row_order() {
    let mut first = SeedStream::new(&["seed", "round", "cell", "p50"]).unwrap();
    let mut second = SeedStream::new(&["seed", "round", "cell", "p50"]).unwrap();
    let mut different = SeedStream::new(&["seed", "round", "other", "p50"]).unwrap();
    let a = first.next_u64().unwrap();
    assert_eq!(a, second.next_u64().unwrap());
    assert_ne!(a, different.next_u64().unwrap());
}
