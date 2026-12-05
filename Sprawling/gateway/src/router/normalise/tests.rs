// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use super::{DialectHint, HostDefaults, normalise};

struct Presets;

impl HostDefaults for Presets {
    fn default_path(&self, host: &str, _face: DialectHint) -> Option<&str> {
        match host {
            "openrouter.ai" => Some("/api/v1"),
            "generativelanguage.googleapis.com" => Some("/v1beta"),
            "api.anthropic.com" | "api.openai.com" => Some("/v1"),
            _ => None,
        }
    }

    fn default_dialect(&self, host: &str) -> Option<DialectHint> {
        match host {
            "api.anthropic.com" => Some(DialectHint::Messages),
            _ => None,
        }
    }
}

#[test]
fn a_scheme_the_city_cannot_call_is_refused_with_a_way_out() {
    let refused = normalise("ftp://x.test/v1", DialectHint::Unset, &Presets).unwrap_err();
    assert_eq!(*refused.code(), kernel::AxCode::ConfigInvalid);
    assert!(
        !refused.recovery().is_empty(),
        "a refusal a person reads on a form carries the next step"
    );
}
