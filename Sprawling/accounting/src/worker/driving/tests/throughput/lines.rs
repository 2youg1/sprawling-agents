// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::env::VarError;

use super::P999_FLOOR;

struct ChoiceInput<'a> {
    variable: &'a str,
    reading: Result<String, VarError>,
}

pub(super) fn chosen<T: Copy>(
    var: &str,
    defaults: &[T],
    extra: &[T],
    name: impl Fn(&T) -> String,
) -> Result<Vec<T>, String> {
    select(
        ChoiceInput {
            variable: var,
            reading: std::env::var(var),
        },
        defaults,
        extra,
        name,
    )
}

fn select<T: Copy>(
    ChoiceInput { variable, reading }: ChoiceInput<'_>,
    defaults: &[T],
    extra: &[T],
    name: impl Fn(&T) -> String,
) -> Result<Vec<T>, String> {
    let arms: Vec<_> = defaults
        .iter()
        .chain(extra)
        .map(|arm| (name(arm), *arm))
        .collect();
    let refused = |invalid: &str| {
        let allowed = arms
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        format!("{variable} contains {invalid}; use a comma-separated list of {allowed}")
    };
    let list = match reading {
        Err(VarError::NotPresent) => return Ok(defaults.to_vec()),
        Err(VarError::NotUnicode(_)) => return Err(refused("a non-Unicode value")),
        Ok(list) => list,
    };
    let requested: Vec<_> = list.split(',').map(str::trim).collect();
    if let Some(invalid) = requested
        .iter()
        .find(|value| !arms.iter().any(|(name, _)| name == *value))
    {
        return Err(refused(&format!("an invalid arm {invalid:?}")));
    }
    Ok(arms
        .into_iter()
        .filter_map(|(name, arm)| requested.contains(&name.as_str()).then_some(arm))
        .collect())
}

#[test]
fn choices_reject_an_entire_invalid_selection_and_keep_large_arms_explicit() {
    let choose = |reading| {
        select(
            ChoiceInput {
                variable: "SPRAWLING_TP1_RUNS",
                reading,
            },
            &[1, 4, 16, 64],
            &[128, 256],
            usize::to_string,
        )
    };
    assert_eq!(choose(Err(VarError::NotPresent)), Ok(vec![1, 4, 16, 64]));
    assert_eq!(
        choose(Ok("256, 16, 128,16".to_owned())),
        Ok(vec![16, 128, 256])
    );
    for input in ["", " ", "32", "16,32", "128,,256", "64,"] {
        let error = choose(Ok(input.to_owned())).unwrap_err();
        assert!(error.contains("SPRAWLING_TP1_RUNS") && error.contains("1, 4, 16, 64, 128, 256"));
    }
}

pub(super) fn wait_line(head: &str, wait: &str, mut samples: Vec<u64>) -> String {
    samples.sort_unstable();
    let n = samples.len();
    let at = |permille: usize| {
        let rank = (n * permille).div_ceil(1000).max(1);
        samples.get(rank - 1).copied().unwrap_or(0)
    };
    let tail = if n >= P999_FLOOR {
        format!("p999_us={}", at(999))
    } else {
        "p999=insufficient".to_owned()
    };
    format!(
        "throughput_wait {head} wait={wait} n={n} p50_us={} p99_us={} {tail} max_us={}",
        at(500),
        at(990),
        samples.last().copied().unwrap_or(0)
    )
}
