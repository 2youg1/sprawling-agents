// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{AxCode, AxError};
use serde_json::Value;

#[derive(Debug)]
pub struct RerankRequest {
    query: String,
    passages: Vec<String>,
}

impl RerankRequest {
    pub fn new(query: String, passages: Vec<String>) -> Result<RerankRequest, AxError> {
        if query.is_empty() || passages.is_empty() {
            return Err(AxError::failure(
                AxCode::InvalidArgs,
                "ask for a ranking",
                "the request carries no question or no passage to rank",
            )
            .with_recovery(
                "send one question and at least one passage: a ranking of an empty list \
                 is not an answer this city can act on",
            ));
        }
        Ok(RerankRequest { query, passages })
    }

    #[must_use]
    pub fn passages(&self) -> usize {
        self.passages.len()
    }

    #[must_use]
    pub fn body(&self) -> String {
        serde_json::json!({
            "query": self.query,
            "texts": self.passages,
        })
        .to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rank {
    pub passage: usize,

    pub score: f64,
}

#[derive(Debug)]
pub struct Ranking {
    ranks: Vec<Rank>,
}

impl Ranking {
    pub fn parse(answer: &Value, asked: &RerankRequest) -> Result<Ranking, AxError> {
        let rows = answer
            .as_array()
            .ok_or_else(|| unreadable("the answer is not the array of ranks this face returns"))?;
        let mut ranks = Vec::with_capacity(rows.len());
        let mut seen = vec![false; asked.passages()];
        for row in rows {
            let passage = row
                .get("index")
                .and_then(Value::as_u64)
                .and_then(|index| usize::try_from(index).ok())
                .ok_or_else(|| unreadable("a rank came back without a readable `index`"))?;
            let score = row
                .get("score")
                .and_then(Value::as_f64)
                .ok_or_else(|| unreadable("a rank came back without a readable `score`"))?;
            let slot = seen
                .get_mut(passage)
                .ok_or_else(|| unreadable("a rank names a passage that was never sent"))?;
            if *slot {
                return Err(unreadable("one passage was ranked twice"));
            }
            *slot = true;
            ranks.push(Rank { passage, score });
        }
        Ok(Ranking { ranks })
    }

    #[must_use]
    pub fn ranks(&self) -> &[Rank] {
        &self.ranks
    }

    #[must_use]
    pub fn best(&self) -> Option<Rank> {
        self.ranks.first().copied()
    }
}

fn unreadable(detail: &str) -> AxError {
    AxError::failure(AxCode::Provider, "read a ranking", detail.to_owned()).with_recovery(
        "check that this endpoint serves the text-embeddings-inference rerank face: a \
         rank naming a passage nobody sent would answer a question with somebody else's \
         text",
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

    fn asked() -> RerankRequest {
        RerankRequest::new(
            "What is deep learning?".to_owned(),
            vec![
                "Deep learning is ...".to_owned(),
                "Lunch is at one.".to_owned(),
                "A neural network ...".to_owned(),
            ],
        )
        .unwrap()
    }

    #[test]
    fn a_rank_naming_a_passage_nobody_sent_is_refused() {
        let answer = serde_json::json!([{"index": 9, "score": 0.5}]);
        let refusal = Ranking::parse(&answer, &asked()).unwrap_err();
        assert_eq!(*refusal.code(), AxCode::Provider);
        assert!(refusal.subject().contains("never sent"));
    }
}
