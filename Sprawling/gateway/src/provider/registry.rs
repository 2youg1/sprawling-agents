// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{AxCode, AxError, DialectKind};

use crate::router::DialectHint;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ConnectionKind {
    OpenAiCompat,

    Responses,

    AnthropicNative,
}

impl ConnectionKind {
    #[must_use]
    pub const fn wire(self) -> DialectKind {
        match self {
            ConnectionKind::AnthropicNative => DialectKind::Anthropic,
            ConnectionKind::OpenAiCompat => DialectKind::OpenAi,
            ConnectionKind::Responses => DialectKind::OpenAiResponses,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            ConnectionKind::OpenAiCompat => "openai_compat",
            ConnectionKind::Responses => "responses",
            ConnectionKind::AnthropicNative => "anthropic_native",
        }
    }

    pub fn parse(word: &str) -> Result<ConnectionKind, AxError> {
        match word {
            "openai_compat" | "grok_build" | "kimi_cli" => Ok(ConnectionKind::OpenAiCompat),
            "responses" | "codex" => Ok(ConnectionKind::Responses),
            "anthropic_native" | "claude_code" => Ok(ConnectionKind::AnthropicNative),
            other => Err(AxError::failure(
                AxCode::ConfigInvalid,
                "read how an endpoint is connected",
                format!("{other} is not a connection this build knows"),
            )
            .with_recovery(
                "attach this endpoint again with this build: the word was written by a \
                 newer one, and calling it under a guessed connection would send the \
                 wrong request shape",
            )),
        }
    }
}

pub fn resolve(shape: DialectHint) -> Result<ConnectionKind, AxError> {
    match shape {
        DialectHint::Chat => Ok(ConnectionKind::OpenAiCompat),
        DialectHint::Responses => Ok(ConnectionKind::Responses),
        DialectHint::Messages => Ok(ConnectionKind::AnthropicNative),
        DialectHint::Unset => Err(AxError::failure(
            AxCode::ConfigInvalid,
            "resolve how an endpoint is connected",
            "neither the URL nor the User said which shape this endpoint answers in",
        )
        .with_recovery(
            "choose the request shape on the endpoint form, or paste the full URL the \
             provider's documentation prints: a path ending in chat/completions, \
             responses or messages says it by itself",
        )),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests {
    use super::*;

    #[test]
    fn an_endpoint_nobody_named_a_shape_for_is_refused_with_a_way_out() {
        let refusal = resolve(DialectHint::Unset).unwrap_err();
        assert_eq!(*refusal.code(), AxCode::ConfigInvalid);
        assert!(refusal.recovery().contains("chat/completions"));
    }
}
