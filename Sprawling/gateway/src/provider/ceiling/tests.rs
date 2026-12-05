// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

const ANTHROPIC: &str = "https://api.anthropic.com/v1";
const RELAY: &str = "https://relay.example.test/v1";
const LOCAL: &str = "http://127.0.0.1:8000/v1";
const SONNET: &str = "claude-sonnet-4-5";

fn messages(base_url: &'static str, id: &'static str) -> Target<'static> {
    Target {
        base_url,
        id,
        wire: DialectKind::Anthropic,
    }
}

fn sent(tokens: u64, from: FigureSource) -> OutputCeiling {
    OutputCeiling::Sent {
        tokens: Ceiling::new(tokens).unwrap(),
        from,
    }
}

fn tokens(count: u64) -> Option<Ceiling> {
    Ceiling::new(count)
}

fn stated(
    person: Option<Ceiling>,
    upstream: Option<Ceiling>,
    registered: Option<Ceiling>,
) -> Stated<Ceiling> {
    Stated {
        person,
        upstream,
        registered,
    }
}

const SILENT: Stated<Ceiling> = Stated {
    person: None,
    upstream: None,
    registered: None,
};

fn registration(id: &str, window: u64, ceiling: u64, from: FigureSource) -> ModelEntry {
    ModelEntry {
        id: id.to_owned(),
        context_tokens: window,
        window_from: Some(from),
        input: crate::InputKinds::Text,
        max_output_tokens: Ceiling::new(ceiling),
        ceiling_from: Some(from),
        input_price: kernel::UsdMicros::new(0),
        output_price: kernel::UsdMicros::new(0),
        cache_read_price: kernel::UsdMicros::new(0),
        cache_write_price: kernel::UsdMicros::new(0),
    }
}

#[test]
fn the_higher_rung_wins_and_says_that_it_did() {
    let table = [
        (
            "a person outranks everything below",
            stated(tokens(1_000), tokens(2_000), tokens(2_500)),
            tokens(3_000),
            ANTHROPIC,
            1_000,
            FigureSource::Person,
        ),
        (
            "the provider's own list outranks an earlier registration",
            stated(None, tokens(2_000), tokens(2_500)),
            tokens(3_000),
            ANTHROPIC,
            2_000,
            FigureSource::Upstream,
        ),
        (
            "an earlier registration outranks anything this city pinned",
            stated(None, None, tokens(2_500)),
            tokens(3_000),
            ANTHROPIC,
            2_500,
            FigureSource::Registered,
        ),
        (
            "a pinned catalogue row answers when nobody stated one",
            SILENT,
            tokens(3_000),
            RELAY,
            3_000,
            FigureSource::Preset,
        ),
        (
            "the preset table answers for a documented host",
            SILENT,
            None,
            ANTHROPIC,
            64_000,
            FigureSource::Preset,
        ),
        (
            "policy answers last, for a server on this machine",
            SILENT,
            None,
            LOCAL,
            OUTPUT_CEILING_DEFAULT,
            FigureSource::Policy,
        ),
    ];
    for (why, stated, pinned, at, expected, from) in table {
        let got = OutputCeiling::resolve(stated, pinned, messages(at, SONNET));
        assert_eq!(got, Some(sent(expected, from)), "{why}");
    }
}

#[test]
fn on_a_face_that_takes_no_figure_the_provider_picks_when_nobody_stated_one() {
    for wire in [DialectKind::OpenAi, DialectKind::OpenAiResponses] {
        let target = Target {
            base_url: ANTHROPIC,
            id: SONNET,
            wire,
        };
        let got = OutputCeiling::resolve(SILENT, tokens(3_000), target);
        assert_eq!(got, Some(OutputCeiling::ProviderDefault), "{wire:?}");
        let got = OutputCeiling::resolve(stated(None, tokens(2_000), None), None, target);
        assert_eq!(got, Some(sent(2_000, FigureSource::Upstream)), "{wire:?}");
    }
}

#[test]
fn a_relay_forwarding_a_vendors_id_is_called_at_the_vendors_ceiling() {
    let got = OutputCeiling::resolve(SILENT, None, messages(RELAY, SONNET));
    assert_eq!(got, Some(sent(64_000, FigureSource::Preset)));
}

#[test]
fn an_unknown_model_at_an_unknown_host_is_still_callable() {
    let got = OutputCeiling::resolve(SILENT, None, messages(RELAY, "some-relay-model"));
    assert_eq!(
        got,
        Some(sent(OUTPUT_CEILING_DEFAULT, FigureSource::Policy))
    );
    assert_eq!(got.map(OutputCeiling::word), Some("policy"));
}

use proptest::prelude::*;

fn rung() -> impl proptest::strategy::Strategy<Value = Option<Ceiling>> {
    proptest::option::of((1u64..200_000).prop_map(|count| Ceiling::new(count).unwrap()))
}

fn source() -> impl proptest::strategy::Strategy<Value = FigureSource> {
    proptest::sample::select(vec![
        FigureSource::Person,
        FigureSource::Upstream,
        FigureSource::Registered,
        FigureSource::Preset,
        FigureSource::Policy,
    ])
}

proptest::proptest! {

    #[test]
    fn the_ceiling_ladder_keeps_the_lean_properties(
        person in rung(),
        upstream in rung(),
        earlier in proptest::option::of((rung(), source())),
        pinned in rung(),
        base_url in proptest::sample::select(vec![
            ANTHROPIC,
            RELAY,
            LOCAL,
            "https://api.openai.com/v1",
        ]),
        id in proptest::sample::select(vec![SONNET, "gpt-5", "some-unreleased-model"]),
        wire in proptest::sample::select(vec![
            DialectKind::Anthropic,
            DialectKind::OpenAi,
            DialectKind::OpenAiResponses,
        ]),
    ) {
        let listed = ModelFacts {
            id: id.to_owned(),
            max_output_tokens: upstream,
            ..ModelFacts::default()
        };
        let registered = earlier.map(|(figure, from)| ModelEntry {
            max_output_tokens: figure,
            ceiling_from: figure.map(|_| from),
            ..registration(id, 0, 1, from)
        });
        let pinned_row = pinned.map(|figure| ModelEntry {
            max_output_tokens: Some(figure),
            ..registration(id, 0, 1, FigureSource::Preset)
        });
        let target = Target { base_url, id, wire };
        let figures = |registered: Option<&ModelEntry>| {
            Figures::resolve(
                Statements {
                    ceiling: person,
                    listed: Some(&listed),
                    registered,
                    ..Statements::default()
                },
                pinned_row.as_ref(),
                target,
            )
            .ceiling
        };
        let answer = figures(registered.as_ref());
        let needs_figure = matches!(field_on(wire), Field::Required);

        let sent = matches!(answer, Some(OutputCeiling::Sent { .. }));
        proptest::prop_assert!(!needs_figure || sent);

        if let Some(OutputCeiling::Sent {
            from: FigureSource::Preset | FigureSource::Policy,
            ..
        }) = answer
        {
            proptest::prop_assert!(needs_figure);
        }

        if let Some((_, from)) = earlier
            && !from.carried()
        {
            proptest::prop_assert_eq!(answer, figures(None));
        }
    }
}
