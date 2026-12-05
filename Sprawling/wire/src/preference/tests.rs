// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn appearance(fields: serde_json::Value) -> serde_json::Value {
    let mut stated = serde_json::json!({
        "lighting": "dark", "sans": "paper", "mono": "paper",
        "sans_stack": "", "mono_stack": "", "body_px": null,
        "density": "compact", "chroma": "full", "motion": "system",
    });
    if let (serde_json::Value::Object(extra), serde_json::Value::Object(stated)) =
        (fields, &mut stated)
    {
        stated.extend(extra);
    }
    serde_json::json!({ "appearance": stated })
}

#[test]
fn the_palette_round_trips_with_the_lighting_and_defaults_to_blue() {
    let earlier: PreferencesAnswer =
        serde_json::from_value(appearance(serde_json::json!({}))).unwrap();
    assert!(!earlier.appearance.neutral_palette);
    assert_eq!(earlier.appearance.palette, None);

    for (fields, palette) in [
        (
            serde_json::json!({ "lighting": "light", "neutral_palette": true }),
            None,
        ),
        (
            serde_json::json!({ "lighting": "dark", "palette": "aurora_night" }),
            Some(ColourPalette::AuroraNight),
        ),
    ] {
        let selected: PreferencesAnswer = serde_json::from_value(appearance(fields)).unwrap();
        assert_eq!(selected.appearance.palette, palette);
        let patch = PreferencePatch::Appearance(selected.appearance.clone());
        let written = serde_json::to_string(&patch).unwrap();
        let mut applied = earlier.clone();
        applied.apply(serde_json::from_str(&written).unwrap());
        assert_eq!(applied.appearance, selected.appearance);
    }
}
