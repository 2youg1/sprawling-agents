// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn a_documented_model_is_matched_by_the_longest_prefix_that_fits() {
    let row = model_for("https://api.anthropic.com/v1", "claude-sonnet-4-5-20250929").unwrap();
    assert_eq!(row.id_prefix, "claude-sonnet-4");
    assert_eq!(row.max_output_tokens, 64_000);
    assert_eq!(row.context_tokens, 200_000);
    assert_eq!(row.input, InputKinds::TextImage);
    assert!(row.source.starts_with("https://"), "every row cites a page");
}

#[test]
fn a_relay_forwarding_a_vendors_id_reads_the_vendors_row_and_a_local_server_does_not() {
    assert_eq!(
        model_for("https://relay.example.test/v1", "claude-sonnet-4-5").map(|row| row.id_prefix),
        Some("claude-sonnet-4")
    );
    assert_eq!(
        window_for("https://relay.example.test/v1", "claude-sonnet-4-5"),
        kernel::Window::new(200_000)
    );
    assert!(model_for("http://127.0.0.1:8000/v1", "claude-sonnet-4-5").is_none());
    assert!(window_for("http://127.0.0.1:8000/v1", "claude-sonnet-4-5").is_none());
}

#[test]
fn no_pinned_catalogue_row_is_also_matched_by_this_table() {
    let catalogue = crate::market::MarketSnapshot::builtin().unwrap();
    for row in PRESETS {
        for model in row.models {
            let base_url = format!("https://{}{}", row.host, row.path_for(None).unwrap());
            assert!(
                catalogue.lookup(model.id_prefix).is_none(),
                "{} is pinned in the catalogue and matched here",
                model.id_prefix
            );
            assert!(
                ceiling_for(&base_url, model.id_prefix).is_some(),
                "{} states a ceiling this table can hand out",
                model.id_prefix
            );
        }
    }
}

fn row(id_prefix: &'static str) -> ModelPreset {
    ModelPreset {
        id_prefix,
        context_tokens: 1,
        max_output_tokens: 1,
        input: InputKinds::Text,
        image_max_side: None,
        thinking: None,
        cache_min_tokens: None,
        source: "test",
    }
}

fn prefixes() -> impl proptest::strategy::Strategy<Value = Vec<&'static str>> {
    proptest::collection::vec(
        proptest::sample::select(vec!["", "a", "ab", "abc", "b", "ba", "c"]),
        0..6,
    )
}

proptest::proptest! {

    #[test]
    fn the_row_rule_keeps_the_lean_properties(
        own in prefixes(),
        vendors in prefixes(),
        local in proptest::bool::ANY,
        id in "[abc]{0,4}",
    ) {
        let own: Vec<ModelPreset> = own.into_iter().map(row).collect();
        let vendors: Vec<ModelPreset> = vendors.into_iter().map(row).collect();
        let found = row_for(&own, vendors.iter(), local, &id);

        if own.is_empty() && local {
            proptest::prop_assert!(found.is_none());
        }
        if let Some(answer) = found {

            if !own.is_empty() {
                proptest::prop_assert!(own.iter().any(|mine| std::ptr::eq(mine, answer)));
            }

            proptest::prop_assert!(id.starts_with(answer.id_prefix));
        }
    }
}
