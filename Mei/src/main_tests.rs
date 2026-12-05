// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use mei::launch::parse_extra;

#[test]
fn forbidden_configuration_is_refused_before_any_side_effect() {
    assert!(parse_extra(Some("[]")).is_err());
    assert!(parse_extra(Some(r#"{"stream":true}"#)).is_err());
    assert!(parse_extra(Some(r#"{"tools":[]}"#)).is_err());
}
