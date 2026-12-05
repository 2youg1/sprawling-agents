// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{AxError, ChatResponse, DialectKind, Increment, ToolCall};
use serde_json::Value;

use super::responses;
use crate::{anthropic, openai};

pub fn increment_of(kind: DialectKind, frame: &Value) -> Option<Increment> {
    let map = frame.as_object()?;
    match kind {
        DialectKind::Anthropic => anthropic::increment_of(map),
        DialectKind::OpenAi => openai::increment_of(map),
        DialectKind::OpenAiResponses => responses::increment_of(map),
    }
    .filter(|held| match held {
        Increment::Said(text) | Increment::Thought(text) => !text.is_empty(),
    })
}

pub(crate) struct StreamFrames {
    kind: DialectKind,
    frames: Vec<Value>,
}

impl StreamFrames {
    pub(crate) fn new(kind: DialectKind) -> Self {
        Self {
            kind,
            frames: Vec::new(),
        }
    }

    pub(crate) fn retain_and_complete(
        &mut self,
        frame: Value,
    ) -> Result<Option<ToolCall>, AxError> {
        self.frames.push(frame);
        match self.kind {
            DialectKind::Anthropic => anthropic::call_completed_by(&self.frames),
            DialectKind::OpenAi | DialectKind::OpenAiResponses => Ok(None),
        }
    }

    pub(crate) fn finish(self) -> Result<Value, AxError> {
        match self.kind {
            DialectKind::Anthropic => anthropic::settled(&self.frames),
            DialectKind::OpenAi => openai::settled(&self.frames),
            DialectKind::OpenAiResponses => responses::settled(&self.frames),
        }
    }

    #[cfg(test)]
    pub(crate) fn retained_frames(&self) -> usize {
        self.frames.len()
    }
}

pub fn response_from_wire(kind: DialectKind, wire: &Value) -> Result<ChatResponse, AxError> {
    match kind {
        DialectKind::Anthropic => anthropic::response_from(wire),
        DialectKind::OpenAi => openai::response_from(wire),
        DialectKind::OpenAiResponses => responses::response_from(wire),
    }
}

#[cfg(test)]
pub(crate) fn response_wire(kind: DialectKind, resp: &ChatResponse) -> Result<Value, AxError> {
    match kind {
        DialectKind::Anthropic => anthropic::response_wire(resp),
        DialectKind::OpenAi => openai::response_wire(resp),
        DialectKind::OpenAiResponses => responses::response_wire(resp),
    }
}
#[cfg(test)]
#[allow(
    clippy::float_arithmetic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]
mod tests {

    use super::*;
    use kernel::{CacheCount, ContentBlock, ModelUsage, StopReason};
    use kernel::{Payload, Tokens, ToolName};
    use proptest::prelude::*;
    use serde_json::Map;
    fn text_block() -> impl Strategy<Value = ContentBlock> {
        "[a-z ]{1,20}".prop_map(|text| ContentBlock::Text { text })
    }
    fn tool_use_block() -> impl Strategy<Value = ContentBlock> {
        ("[a-z]{1,8}", "[a-z_]{1,10}", "[a-z]{0,12}").prop_map(|(id, name, arg)| {
            let mut args = Map::new();
            args.insert("q".to_owned(), Value::String(arg));
            ContentBlock::ToolUse {
                id,
                name: ToolName::parse(&name).unwrap(),
                input: Payload::new(args).unwrap(),
            }
        })
    }

    fn usage_strategy(dialect: DialectKind) -> impl Strategy<Value = ModelUsage> {
        (0u64..9999, 0u64..9999, 0u64..9999, 0u64..9999).prop_map(move |(i, o, r, w)| {
            let write = if dialect == DialectKind::Anthropic {
                w
            } else {
                0
            };

            let cache_write_tokens = match dialect {
                DialectKind::OpenAi => CacheCount::Unreported,
                DialectKind::Anthropic | DialectKind::OpenAiResponses => {
                    CacheCount::Reported(Tokens::new(write))
                }
            };
            ModelUsage {
                input_tokens: Tokens::new(i + r + write),
                output_tokens: Tokens::new(o),
                cache_read_tokens: CacheCount::Reported(Tokens::new(r)),
                cache_write_tokens,
                dialect: Some(dialect),
            }
        })
    }
    fn stop_strategy() -> impl Strategy<Value = StopReason> {
        prop_oneof![
            Just(StopReason::EndTurn),
            Just(StopReason::ToolUse),
            Just(StopReason::MaxTokens),
        ]
    }

    proptest! {

        #[test]
        fn openai_response_roundtrip(
            text in proptest::option::of(text_block()),
            tools in proptest::collection::vec(tool_use_block(), 0..3),
            stop in stop_strategy(),
            usage in usage_strategy(DialectKind::OpenAi),
        ) {
            let mut content = Vec::new();
            if let Some(t) = text { content.push(t); }
            content.extend(tools);
            let resp = ChatResponse { content, stop, usage };
            let wire = response_wire(DialectKind::OpenAi, &resp).unwrap();
            let back = response_from_wire(DialectKind::OpenAi, &wire).unwrap();
            prop_assert_eq!(back, resp);
        }

        #[test]
        fn usage_is_preserved_verbatim(usage in usage_strategy(DialectKind::Anthropic)) {
            let resp = ChatResponse { content: vec![], stop: StopReason::EndTurn, usage };
            let wire = response_wire(DialectKind::Anthropic, &resp).unwrap();
            let uncached = usage.input_tokens.get() - usage.cache_read_tokens.or_zero().get() - usage.cache_write_tokens.or_zero().get();
            prop_assert_eq!(wire["usage"]["input_tokens"].as_u64().unwrap(), uncached);
            prop_assert_eq!(wire["usage"]["cache_creation_input_tokens"].as_u64().unwrap(), usage.cache_write_tokens.or_zero().get());
            let back = response_from_wire(DialectKind::Anthropic, &wire).unwrap();
            prop_assert_eq!(back.usage, usage);
        }
    }
}
