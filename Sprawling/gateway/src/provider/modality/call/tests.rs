// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::endpoint::AuthSpec;
use crate::provider::registry::ConnectionKind;
use crate::router::EndpointTuning;

fn attached(url: &str, kind: ConnectionKind) -> AttachedEndpoint {
    AttachedEndpoint {
        name: "local".to_owned(),
        base_url: url.trim_end_matches("/messages").to_owned(),
        dialect: kind.wire(),
        connection_kind: kind,
        auth: AuthSpec::None,
        models: Vec::new(),
        probed: false,
        tuning: EndpointTuning::default(),
        facts_blob: None,
    }
}

#[test]
fn a_messages_endpoint_is_refused_before_anything_is_sent() {
    let endpoint = attached("http://127.0.0.1:1", ConnectionKind::AnthropicNative);
    for refusal in [
        Vectors::of(&endpoint, "bge-m3".to_owned()).err(),
        Ranks::of(&endpoint, "bge-reranker".to_owned()).err(),
    ] {
        let refused = refusal.expect("the messages face sells a conversation, not a vector");
        assert_eq!(*refused.code(), AxCode::ConfigInvalid);
        assert!(
            refused.subject().contains("anthropic_native"),
            "{}",
            refused.subject()
        );
        assert!(refused.recovery().contains("embedding") || refused.recovery().contains("rerank"));
    }
}
