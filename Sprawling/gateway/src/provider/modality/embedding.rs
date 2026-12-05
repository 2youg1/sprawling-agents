// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{AxCode, AxError};
use serde_json::Value;

#[derive(Debug)]
pub struct EmbeddingRequest {
    model: String,
    inputs: Vec<String>,
    dimensions: Option<u32>,
}

const ENCODING_FORMAT: &str = "float";

impl EmbeddingRequest {
    pub fn new(model: String, inputs: Vec<String>) -> Result<EmbeddingRequest, AxError> {
        if inputs.is_empty() || inputs.iter().any(String::is_empty) {
            return Err(AxError::failure(
                AxCode::InvalidArgs,
                "ask for an embedding",
                "the request carries no text to embed",
            )
            .with_recovery(
                "send at least one non-empty text: an embedding of nothing is not a \
                 vector the provider will return",
            ));
        }
        Ok(EmbeddingRequest {
            model,
            inputs,
            dimensions: None,
        })
    }

    #[must_use]
    pub fn with_dimensions(mut self, dimensions: u32) -> EmbeddingRequest {
        self.dimensions = Some(dimensions);
        self
    }

    #[must_use]
    pub fn texts(&self) -> usize {
        self.inputs.len()
    }

    #[must_use]
    pub const fn dimensions(&self) -> Option<u32> {
        self.dimensions
    }

    #[must_use]
    pub fn body(&self) -> String {
        let mut body = serde_json::json!({
            "model": self.model,
            "input": self.inputs,
            "encoding_format": ENCODING_FORMAT,
        });
        if let Some(dimensions) = self.dimensions
            && let Some(map) = body.as_object_mut()
        {
            map.insert("dimensions".to_owned(), Value::from(dimensions));
        }
        body.to_string()
    }
}

#[derive(Debug)]
pub struct Embeddings {
    vectors: Vec<Vec<f64>>,

    model: Option<String>,

    prompt_tokens: Option<u64>,
}

impl Embeddings {
    pub fn parse(answer: &Value, asked: &EmbeddingRequest) -> Result<Embeddings, AxError> {
        let data = answer
            .get("data")
            .and_then(Value::as_array)
            .ok_or_else(|| unreadable("the answer states no `data` array"))?;
        if data.len() != asked.texts() {
            return Err(unreadable(&format!(
                "{} texts were sent and {} vectors came back",
                asked.texts(),
                data.len()
            )));
        }
        let mut slots: Vec<Option<Vec<f64>>> = vec![None; data.len()];
        for item in data {
            let index = item
                .get("index")
                .and_then(Value::as_u64)
                .and_then(|index| usize::try_from(index).ok())
                .ok_or_else(|| unreadable("a vector came back without a readable `index`"))?;
            let slot = slots
                .get_mut(index)
                .ok_or_else(|| unreadable("a vector came back under an index nobody asked for"))?;
            if slot.is_some() {
                return Err(unreadable("two vectors came back under one index"));
            }
            *slot = Some(vector_at(item)?);
        }
        let vectors = slots
            .into_iter()
            .collect::<Option<Vec<Vec<f64>>>>()
            .ok_or_else(|| unreadable("one of the texts came back with no vector"))?;
        Ok(Embeddings {
            vectors,
            model: answer
                .get("model")
                .and_then(Value::as_str)
                .map(str::to_owned),
            prompt_tokens: answer
                .get("usage")
                .and_then(|usage| usage.get("prompt_tokens"))
                .and_then(Value::as_u64),
        })
    }

    #[must_use]
    pub fn vectors(&self) -> &[Vec<f64>] {
        &self.vectors
    }

    #[must_use]
    pub fn model(&self) -> Option<&str> {
        self.model.as_deref()
    }

    #[must_use]
    pub const fn prompt_tokens(&self) -> Option<u64> {
        self.prompt_tokens
    }
}

fn vector_at(item: &Value) -> Result<Vec<f64>, AxError> {
    let numbers = item
        .get("embedding")
        .and_then(Value::as_array)
        .ok_or_else(|| unreadable("a vector came back without an `embedding` list"))?;
    let mut vector = Vec::with_capacity(numbers.len());
    for number in numbers {
        let value = number
            .as_f64()
            .ok_or_else(|| unreadable("an embedding holds something that is not a number"))?;
        vector.push(value);
    }
    Ok(vector)
}

fn unreadable(detail: &str) -> AxError {
    AxError::failure(
        AxCode::Provider,
        "read an embedding answer",
        detail.to_owned(),
    )
    .with_recovery(
        "check that this endpoint serves the OpenAI-compatible embeddings face: a \
             vector index that pairs a passage with another passage's vector returns \
             wrong answers silently",
    )
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::float_cmp,
    reason = "test code"
)]
mod tests {
    use super::*;

    fn asked() -> EmbeddingRequest {
        EmbeddingRequest::new(
            "text-embedding-3-small".to_owned(),
            vec!["one".to_owned(), "two".to_owned()],
        )
        .unwrap()
    }

    #[test]
    fn an_answer_that_does_not_match_the_request_is_refused() {
        let short = serde_json::json!({
            "data": [{"object": "embedding", "index": 0, "embedding": [1.0]}],
        });
        let refusal = Embeddings::parse(&short, &asked()).unwrap_err();
        assert_eq!(*refusal.code(), AxCode::Provider);
        assert!(refusal.subject().contains("2 texts were sent"));

        let repeated = serde_json::json!({
            "data": [
                {"object": "embedding", "index": 0, "embedding": [1.0]},
                {"object": "embedding", "index": 0, "embedding": [2.0]},
            ],
        });
        assert!(Embeddings::parse(&repeated, &asked()).is_err());

        let not_numbers = serde_json::json!({
            "data": [
                {"object": "embedding", "index": 0, "embedding": ["x"]},
                {"object": "embedding", "index": 1, "embedding": [1.0]},
            ],
        });
        assert!(Embeddings::parse(&not_numbers, &asked()).is_err());
    }
}
