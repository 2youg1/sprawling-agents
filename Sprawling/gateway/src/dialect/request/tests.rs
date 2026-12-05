// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::request::{sample_request, sample_seeing};
use super::*;

#[test]
fn anthropic_sees_a_picture_as_a_base64_source_block() {
    let (chat, images) = sample_seeing();
    let wire = request_wire(
        DialectKind::Anthropic,
        &chat,
        &images,
        ChatSpelling::DOCUMENTED,
    )
    .unwrap();
    insta::assert_snapshot!(serde_json::to_string_pretty(&wire).unwrap());
}

#[test]
fn openai_sees_a_picture_as_a_data_url_part() {
    let (chat, images) = sample_seeing();
    let wire = request_wire(
        DialectKind::OpenAi,
        &chat,
        &images,
        ChatSpelling::DOCUMENTED,
    )
    .unwrap();
    insta::assert_snapshot!(serde_json::to_string_pretty(&wire).unwrap());
}

#[test]
fn anthropic_request_wire_is_pinned() {
    let wire = request_wire(
        DialectKind::Anthropic,
        &sample_request(),
        &ImageBytes::default(),
        ChatSpelling::DOCUMENTED,
    )
    .unwrap();
    insta::assert_snapshot!(serde_json::to_string_pretty(&wire).unwrap());
}

#[test]
fn openai_request_wire_is_pinned() {
    let wire = request_wire(
        DialectKind::OpenAi,
        &sample_request(),
        &ImageBytes::default(),
        ChatSpelling::DOCUMENTED,
    )
    .unwrap();
    insta::assert_snapshot!(serde_json::to_string_pretty(&wire).unwrap());
}
