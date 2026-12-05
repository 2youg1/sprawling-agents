// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use documents::{Preview, Span};
use kernel::{AxError, B3Hash};

use super::super::holding::Views;
use super::super::prepared::{Prepared, unavailable};
use super::range::stored;

impl Views {
    pub(in crate::views) fn preview_ask(&self, version: B3Hash, viewport: Span) -> Prepared {
        Prepared::Preview {
            city_root: self.city_root.clone(),
            version,
            viewport,
        }
    }
}

pub(in crate::views) fn preview_answer(
    city_root: &Path,
    version: B3Hash,
    viewport: Span,
) -> wire::Answer {
    match preview_of(city_root, &version, viewport) {
        Ok(preview) => wire::Answer::Preview(Box::new(wire::PreviewAnswer { version, preview })),

        Err(_) => unavailable(format!("Preview({version})")),
    }
}

fn preview_of(city_root: &Path, version: &B3Hash, viewport: Span) -> Result<Preview, AxError> {
    let stored = stored(city_root, version, viewport)?;
    documents::preview(stored.encoding, stored.lifted(), viewport)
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
    use documents::{Block, Inline, Laid, Preview};
    use kernel::Address;

    use wire::{Coverage, DocumentBody, DocumentState};

    use super::*;
    use crate::views::Views;

    fn preview(views: &mut Views, version: B3Hash, start: u64, end: u64) -> wire::Answer {
        views.answer(&wire::Query::Preview {
            version,
            viewport: Span::new(start, end).unwrap(),
        })
    }

    #[test]
    fn a_short_document_previews_by_its_version() {
        let dir = tempfile::tempdir().unwrap();
        let source = "# Title\n\nbody\n";
        std::fs::create_dir_all(dir.path().join("lab")).unwrap();
        std::fs::write(dir.path().join("lab/short.md"), source).unwrap();
        let mut views = Views::new(dir.path());
        let at = Address::parse("lab/short.md").unwrap();
        let wire::Answer::Document(answer) = views.answer(&wire::Query::Document { at }) else {
            panic!("Document answers with a document");
        };
        let DocumentState::Held(held) = answer.state else {
            panic!("{answer:?}");
        };
        let DocumentBody::Text { coverage, .. } = held.body else {
            panic!("the fixture is text");
        };
        assert_eq!(coverage, Coverage::Whole, "one window holds it");
        assert_eq!(
            preview(&mut views, held.version, 0, 14),
            wire::Answer::Preview(Box::new(wire::PreviewAnswer {
                version: held.version,
                preview: Preview::Laid(Laid {
                    span: Span::new(0, 14).unwrap(),
                    blocks: vec![
                        Block::Heading {
                            span: Span::new(0, 7).unwrap(),
                            level: 1,
                            inline: vec![Inline::Text("Title".to_owned())],
                        },
                        Block::Paragraph {
                            span: Span::new(9, 13).unwrap(),
                            inline: vec![Inline::Text("body".to_owned())],
                        },
                    ],
                }),
            }))
        );
    }
}
