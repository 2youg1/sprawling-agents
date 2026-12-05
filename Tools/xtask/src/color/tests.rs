// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn rules(found: &[Violation]) -> String {
    found
        .iter()
        .map(|v| format!("{} :: {}", v.rule, v.violation))
        .collect::<Vec<_>>()
        .join(" | ")
}

const GOOD: &str = r"
@theme {
  --color-*: initial;
  --color-g0: oklch(0.145 0.014 250);
  --color-g1: oklch(0.172 0.014 250);
  --color-g2: oklch(0.215 0.014 250);
  --color-g3: oklch(0.265 0.014 250);
  --color-g4: oklch(0.330 0.014 250);
  --color-g5: oklch(0.410 0.014 250);
  --color-g6: oklch(0.500 0.014 250);
  --color-g7: oklch(0.610 0.014 250);
  --color-g8: oklch(0.720 0.014 250);
  --color-g9: oklch(0.825 0.014 250);
  --color-g10: oklch(0.930 0.014 250);

  --color-accent: oklch(0.720 calc(0.136 * var(--chroma)) 250);
  --color-alert: oklch(0.800 calc(0.113 * var(--chroma)) 70);
  --color-accent-hover: oklch(0.790 calc(0.099 * var(--chroma)) 250);
  --color-alert-hover: oklch(0.850 calc(0.082 * var(--chroma)) 70);
  --color-accent-solid: oklch(0.919 calc(0.036 * var(--chroma)) 250);
  --color-reminder-first: oklch(0.800 calc(0.154 * var(--chroma)) 150);
  --color-reminder-second: oklch(0.680 calc(0.187 * var(--chroma)) 25);

  --color-text: oklch(0.930 0.014 250);
  --color-text-quiet: oklch(0.850 0.014 250);
  --color-text-faint: oklch(0.770 0.014 250);
  --color-text-disabled: oklch(0.580 0.014 250);

  --text-figure: 28px;
  --text-title: 20px;
  --text-heading: 18px;
  --text-label: 14px;
  --text-body: 15px;
  --text-note: 15px;
  --font-weight-figure: 600;
  --font-weight-title: 600;
  --font-weight-heading: 600;
  --font-weight-label: 600;
  --font-weight-body: 400;
  --font-weight-note: 400;
}

:root {
  --ratio-accent: 90;
  --ratio-alert: 70;
  --ratio-accent-hover: 90;
  --ratio-alert-hover: 70;
  --ratio-accent-solid: 90;
  --ratio-reminder-first: 70;
  --ratio-reminder-second: 90;

  --tier-text: 90;
  --tier-text-quiet: 75;
  --tier-text-faint: 60;
  --tier-text-disabled: 30;
  --tier-figure: 60;
  --tier-title: 60;
  --tier-heading: 60;
  --tier-label: 90;
  --tier-body: 90;
  --tier-note: 75;
  --tier-slack: 0.05;

  --surface-ceiling: g2;
}
";

#[test]
fn a_checkpoint_keeps_its_own_hue_and_lends_it_to_nobody() {
    let moved = GOOD.replace(
        "--color-reminder-first: oklch(0.800 calc(0.154 * var(--chroma)) 150)",
        "--color-reminder-first: oklch(0.800 calc(0.154 * var(--chroma)) 25)",
    );
    let found = judge_tokens(&moved, Mode::Dark);
    assert!(
        found
            .iter()
            .any(|v| v.violation.contains("REMINDER_FIRST sits on hue 25")),
        "{}",
        rules(&found)
    );
    let borrowed = GOOD.replace(
        "--color-alert: oklch(0.800 calc(0.113 * var(--chroma)) 70)",
        "--color-alert: oklch(0.800 calc(0.113 * var(--chroma)) 150)",
    );
    let found = judge_tokens(&borrowed, Mode::Dark);
    assert!(
        found
            .iter()
            .any(|v| v.violation.contains("ALERT sits on hue 150")),
        "{}",
        rules(&found)
    );
}
