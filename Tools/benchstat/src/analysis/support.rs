// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::error::BenchError;
use crate::estimators::{Quantile, nearest_rank, range};
use crate::manifest::Manifest;
use crate::observation::Observation;
use crate::resampling::{Interval, ResamplingContract, SeedStream, order_quantile};

pub(super) fn segments(rows: &[Observation], ordered: bool) -> Vec<Vec<f64>> {
    if !ordered {
        return vec![rows.iter().filter_map(Observation::quantitative).collect()];
    }
    let mut groups = BTreeMap::<(&str, &str), Vec<f64>>::new();
    for row in rows {
        if let Some(value) = row.quantitative() {
            groups
                .entry((&row.round, &row.cohort))
                .or_default()
                .push(value);
        }
    }
    groups.into_values().collect()
}

pub(super) fn round_groups(rows: &[Observation]) -> Vec<Vec<f64>> {
    let mut rounds = BTreeMap::<&str, Vec<f64>>::new();
    for row in rows {
        rounds
            .entry(&row.round)
            .or_default()
            .extend(row.quantitative());
    }
    rounds.into_values().collect()
}

pub(super) fn round_block_length(rounds: usize) -> usize {
    rounds.saturating_sub(1).min(4)
}

pub(super) fn round_interval(
    rounds: &[Vec<f64>],
    quantile: Quantile,
    contract: ResamplingContract,
    stream: &mut SeedStream,
) -> Result<Value, BenchError> {
    if rounds.iter().filter(|round| !round.is_empty()).count() < 2 {
        return unavailable("whole-round sensitivity needs two or more observed rounds");
    }
    let block_length = round_block_length(rounds.len());
    let mut replicates = Vec::new();
    for _ in 0..contract.resamples {
        let mut sample = Vec::new();
        let mut remaining = rounds.len();
        while remaining > 0 {
            let start = stream.index(rounds.len())?;
            let count = block_length.min(remaining);
            sample.extend(
                rounds
                    .iter()
                    .cycle()
                    .skip(start)
                    .take(count)
                    .flatten()
                    .copied(),
            );
            remaining = remaining.saturating_sub(count);
        }
        sample.sort_by(f64::total_cmp);
        replicates.extend(nearest_rank(&sample, quantile));
    }
    replicates.sort_by(f64::total_cmp);
    if replicates.is_empty() {
        return unavailable("whole-round sensitivity has no usable replicates");
    }
    let alpha = (1.0 - contract.confidence) / 2.0;
    Ok(json!({
        "estimator": "circular_round_block_bootstrap_percentile_sensitivity",
        "status": "round_percentile_sensitivity",
        "confidence": contract.confidence,
        "bca": null,
        "percentile": {
            "low": order_quantile(&replicates, alpha)?,
            "high": order_quantile(&replicates, 1.0 - alpha)?,
        },
        "block_lengths": [block_length],
        "usable_replicates": replicates.len(),
    }))
}

pub(super) fn cohort_range(rows: &[Observation]) -> Result<Option<f64>, BenchError> {
    let mut groups = BTreeMap::<String, Vec<f64>>::new();
    for row in rows {
        if let Some(value) = row.quantitative() {
            groups.entry(row.cohort.clone()).or_default().push(value);
        }
    }
    let medians = groups
        .into_values()
        .map(|mut values| {
            values.sort_by(f64::total_cmp);
            nearest_rank(&values, Quantile::P50)
        })
        .collect::<Option<Vec<_>>>();
    let Some(medians) = medians else {
        return Ok(None);
    };
    let Some((low, high)) = range(&medians) else {
        return Ok(None);
    };
    let centre = nearest_rank(&medians, Quantile::P50).unwrap_or(0.0);
    if centre == 0.0 {
        Ok(None)
    } else {
        Ok(Some((high - low) / centre))
    }
}

pub(super) fn interval_json(interval: Interval, confidence: f64) -> Result<Value, BenchError> {
    let bca = match interval.bca {
        Some((low, high)) => json!({"low": low, "high": high}),
        None => Value::Null,
    };
    Ok(json!({
        "estimator": "moving_block_bootstrap_bca_with_percentile_sensitivity",
        "confidence": confidence,
        "bca": bca,
        "percentile": {"low": interval.percentile.0, "high": interval.percentile.1},
        "status": interval.status,
        "reason": interval.reason,
        "block_lengths": interval.block_lengths,
        "usable_replicates": interval.usable_replicates,
    }))
}

pub(super) fn unavailable(reason: &str) -> Result<Value, BenchError> {
    Ok(json!({"status": "unavailable", "reason": reason}))
}

pub(super) fn stream(
    manifest: &Manifest,
    round: &str,
    cell: &str,
    statistic: &str,
) -> Result<SeedStream, BenchError> {
    SeedStream::new(&[&manifest.seed_string, round, cell, statistic])
}

pub(super) fn round_name(rows: &[Observation]) -> String {
    let mut rounds = rows
        .iter()
        .map(|row| row.round.as_str())
        .collect::<Vec<_>>();
    rounds.sort_unstable();
    rounds.dedup();
    rounds.join("+")
}

pub(super) fn number(value: f64) -> Result<Value, BenchError> {
    serde_json::Number::from_f64(value)
        .map(Value::Number)
        .ok_or_else(|| numeric("export number", "non-finite estimate"))
}

pub(super) fn optional_number(value: Option<f64>) -> Result<Value, BenchError> {
    value.map_or(Ok(Value::Null), number)
}

pub(super) fn numbers(values: &[f64]) -> Result<Value, BenchError> {
    Ok(Value::Array(
        values
            .iter()
            .map(|value| number(*value))
            .collect::<Result<Vec<_>, _>>()?,
    ))
}

pub(super) fn numeric(action: &str, subject: &str) -> BenchError {
    BenchError::numeric(
        action,
        subject.to_owned(),
        "inspect the cell and its pre-registered analysis",
    )
}
