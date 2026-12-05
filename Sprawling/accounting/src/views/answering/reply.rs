// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use documents::ReplyState;

use super::super::prepared::unavailable;

pub(in crate::views) fn reply_answer(text: &str, state: ReplyState) -> wire::Answer {
    match documents::reply(text, state) {
        Ok(laid) => wire::Answer::Reply(Box::new(laid)),

        Err(_) => unavailable("Reply".to_owned()),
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

    use documents::{Block, Inline, Laid, ReplyState, Span};

    use crate::views::Views;

    fn ask_reply(views: &mut Views, text: &str, state: ReplyState) -> wire::Answer {
        views.answer(&wire::Query::Reply {
            text: text.to_owned(),
            state,
        })
    }

    #[test]
    fn a_streaming_reply_answers_only_its_closed_blocks() {
        let dir = tempfile::tempdir().unwrap();
        let mut views = Views::new(dir.path());
        let said = "# Heading\n\nFirst paragraph.\n\nSecond, still";
        assert_eq!(
            ask_reply(&mut views, said, ReplyState::Streaming),
            wire::Answer::Reply(Box::new(Laid {
                span: Span::new(0, 29).unwrap(),
                blocks: vec![
                    Block::Heading {
                        span: Span::new(0, 9).unwrap(),
                        level: 1,
                        inline: vec![Inline::Text("Heading".to_owned())],
                    },
                    Block::Paragraph {
                        span: Span::new(11, 27).unwrap(),
                        inline: vec![Inline::Text("First paragraph.".to_owned())],
                    },
                ],
            }))
        );
    }
}
