// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]

use serde_json::{Value, json};

pub(super) fn called(id: &str, tool: &str) -> Value {
    json!({"id": id, "name": tool, "args": {}})
}

pub(super) fn answered(id: &str, tool: &str) -> Value {
    json!({"tool_use_id": id, "name": tool, "result": {"content": "ok"}})
}
