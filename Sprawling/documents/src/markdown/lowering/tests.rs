// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn laid(source: &str) -> Vec<Block> {
    blocks(source, 0)
}

fn at(source: &str, needle: &str) -> Span {
    let start = source.find(needle).unwrap();
    let end = start + needle.len();
    Span::new(u64::try_from(start).unwrap(), u64::try_from(end).unwrap()).unwrap()
}

fn text(words: &str) -> Inline {
    Inline::Text(words.to_owned())
}

fn paragraph(source: &str, needle: &str, inline: Vec<Inline>) -> Block {
    Block::Paragraph {
        span: at(source, needle),
        inline,
    }
}

#[test]
fn what_the_grammar_reads_but_does_not_draw_keeps_its_source() {
    let source = "---\ntitle: x\n---\n\n<div>raw</div>\n\nArea $\\pi r^2$ and <b>bold</b>\n";
    assert_eq!(
        laid(source),
        vec![
            Block::Unsupported {
                span: at(source, "---\ntitle: x\n---"),
                construct: Construct::FrontMatter,
                source: "---\ntitle: x\n---".to_owned(),
            },
            Block::Unsupported {
                span: at(source, "<div>raw</div>"),
                construct: Construct::Html,
                source: "<div>raw</div>".to_owned(),
            },
            paragraph(
                source,
                "Area $\\pi r^2$ and <b>bold</b>",
                vec![
                    text("Area "),
                    Inline::Unsupported {
                        construct: Construct::Math,
                        source: "$\\pi r^2$".to_owned(),
                    },
                    text(" and "),
                    Inline::Unsupported {
                        construct: Construct::Html,
                        source: "<b>".to_owned(),
                    },
                    text("bold"),
                    Inline::Unsupported {
                        construct: Construct::Html,
                        source: "</b>".to_owned(),
                    },
                ]
            ),
        ]
    );
}

#[test]
fn a_link_the_grammar_does_not_admit_keeps_its_words() {
    let source = "[a](javascript:alert(1)) [b](https://x.org \"B\") ![c](data:x) ![d](./d.png)";
    assert_eq!(
        laid(source),
        vec![paragraph(
            source,
            source,
            vec![
                text("a"),
                text(" "),
                Inline::Link {
                    target: "https://x.org".to_owned(),
                    title: "B".to_owned(),
                    content: vec![text("b")],
                },
                text(" "),
                text("c"),
                text(" "),
                Inline::Image {
                    target: "./d.png".to_owned(),
                    title: String::new(),
                    alt: "d".to_owned(),
                },
            ]
        )]
    );
}
