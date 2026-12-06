// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(clippy::unwrap_used, clippy::expect_used, reason = "test code")]

use std::fmt::Write as _;

use sha2::{Digest, Sha256};

const HEADER: &str = "schema_version,observation_id,task_attempt_id,request_id,span_start,span_end,round,build,arm,agent,series,workload,case,cohort,state,sessions,metric,unit,index,value,failure_class,missing_reason,censored,usage_complete,selected,in_flight,counter_source,condition";
const REQUIRED: [&str; 12] = [
    "startup",
    "first_pairing",
    "cold_boot_gui",
    "local_tool",
    "request_latency",
    "task_wall",
    "task_requests",
    "task_tokens",
    "task_outcomes",
    "session_memory",
    "sustained_memory",
    "real_model_capacity",
];

fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mut csv = format!("{HEADER}\n");
    for (index, value) in [1.0, 2.0, 3.0, 100.0].iter().enumerate() {
        writeln!(
            csv,
            "1,o{index},,,,,r1,b1,baseline,sprawling,startup,smoke,help,c1,,,latency,ms,{index},{value},none,,0,1,1,,fixture,"
        )
        .unwrap();
    }
    std::fs::write(dir.path().join("results.csv"), &csv).unwrap();
    let digest = Sha256::digest(csv.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let mut coverage = String::new();
    for series in REQUIRED {
        if series == "startup" {
            coverage.push_str(&format!(
                "{{\"series\":\"{series}\",\"status\":\"measured\",\"reason\":null,\"reopen_when\":null,\"measured_by\":\"fixture\",\"reading\":\"results.csv\"}},"
            ));
        } else {
            coverage.push_str(&format!(
                "{{\"series\":\"{series}\",\"status\":\"deferred\",\"reason\":\"not exercised by this smoke fixture\",\"reopen_when\":\"a real round collects it\",\"measured_by\":null,\"reading\":null}},"
            ));
        }
    }
    coverage.pop();
    let manifest = format!(
        "{{\"schema_version\":1,\"analysis_revision\":\"0123456789abcdef0123456789abcdef01234567\",\"method_version\":\"1\",\"estimator_version\":\"1\",\"seed_string\":\"fixture-seed\",\"resamples\":10000,\"confidence\":0.95,\"alpha\":0.05,\"power\":0.8,\"bootstrap_unit\":\"cohort\",\"input_hashes\":{{\"results.csv\":\"{digest}\"}},\"coverage\":[{coverage}],\"claims\":[],\"cell_plans\":[]}}"
    );
    std::fs::write(dir.path().join("manifest.json"), manifest).unwrap();
    std::fs::write(
        dir.path().join("README.md"),
        "# Smoke\n\n<!-- benchstat:begin -->\nold\n<!-- benchstat:end -->\n",
    )
    .unwrap();
    dir
}

#[test]
fn cross_build_outcome_mapping_preserves_independence_checks() {
    let dir = fixture();
    let mut manifest: benchstat::manifest::Manifest =
        serde_json::from_slice(&std::fs::read(dir.path().join("manifest.json")).unwrap()).unwrap();
    let csv = format!(
        "{HEADER}\n1,b,a,,,,r,old,baseline,agent,task_outcomes,w,c,c,,,functional,ratio,0,0,capability,,0,1,1,,fixture,\n1,c,z,,,,r,new,candidate,agent,task_outcomes,w,c,c,,,functional,ratio,0,1,none,,0,1,1,,fixture,\n"
    );
    let rows = benchstat::observation::parse(csv.as_bytes()).unwrap();
    let base = benchstat::observation::CellKey::of(rows.first().unwrap()).id();
    manifest.cell_plans = rows.iter().map(|row| serde_json::from_value(serde_json::json!({
        "key": benchstat::observation::CellKey::of(row).id(), "headline": "p50", "target_half_width": 0.25,
        "observations_per_cohort": 1, "resource_ceiling": 100, "independent_unpaired": true,
        "baseline_key": base
    })).unwrap()).collect();
    let result = benchstat::analysis::analyze(&manifest, &rows).unwrap();
    let candidate = result
        .get("outcome_summaries")
        .unwrap()
        .as_object()
        .unwrap()
        .values()
        .find(|cell| {
            cell.get("label")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("candidate")
        })
        .unwrap();
    assert_eq!(
        candidate
            .get("contrast")
            .unwrap()
            .get("risk_difference")
            .unwrap(),
        1.0
    );
    manifest
        .cell_plans
        .first_mut()
        .unwrap()
        .independent_unpaired = false;
    let result = benchstat::analysis::analyze(&manifest, &rows).unwrap();
    let candidate = result
        .get("outcome_summaries")
        .unwrap()
        .as_object()
        .unwrap()
        .values()
        .find(|cell| {
            cell.get("label")
                .unwrap()
                .as_str()
                .unwrap()
                .contains("candidate")
        })
        .unwrap();
    assert_eq!(
        candidate.get("contrast").unwrap().get("status").unwrap(),
        "unavailable"
    );
}

#[test]
fn whole_round_sensitivity_resamples_singletons_with_distinct_values() {
    let dir = fixture();
    let path = dir.path().join("manifest.json");
    let content = std::fs::read_to_string(path).unwrap();
    let revised = content.replace(
        r#""bootstrap_unit":"cohort""#,
        r#""bootstrap_unit":"round""#,
    );
    let manifest = benchstat::manifest::Manifest::parse(&revised).unwrap();
    for rounds in [3, 40] {
        let mut csv = format!("{HEADER}\n");
        for index in 0..rounds {
            writeln!(
                csv,
                "1,o{index},,,,,r{index:02},b1,baseline,sprawling,startup,smoke,help,c{index:02},,,latency,ms,0,{index},none,,0,1,1,,fixture,"
            )
            .unwrap();
        }
        let rows = benchstat::observation::parse(csv.as_bytes()).unwrap();
        let output = benchstat::analysis::analyze(&manifest, &rows).unwrap();
        let cells = output
            .get("cells")
            .and_then(serde_json::Value::as_object)
            .unwrap();
        let cell = cells.values().next().unwrap();
        let interval = cell.get("p95_ci").unwrap();
        assert_eq!(
            interval.get("status").and_then(serde_json::Value::as_str),
            Some("round_percentile_sensitivity")
        );
        assert!(interval.get("bca").unwrap().is_null());
        let percentile = interval.get("percentile").unwrap();
        assert!(percentile.get("low").unwrap().as_f64() < percentile.get("high").unwrap().as_f64());
    }
}

#[test]
fn whole_round_sensitivity_does_not_request_a_confirmatory_sample() {
    let dir = fixture();
    let raw = std::fs::read(dir.path().join("results.csv")).unwrap();
    let rows = benchstat::observation::parse(&raw).unwrap();
    let path = dir.path().join("manifest.json");
    let content = std::fs::read_to_string(path).unwrap();
    let mut manifest = benchstat::manifest::Manifest::parse(&content).unwrap();
    manifest.bootstrap_unit = "round".to_owned();
    manifest.resamples = 20;
    let key = benchstat::observation::CellKey::of(rows.first().unwrap()).id();
    manifest.cell_plans = vec![
        serde_json::from_value(serde_json::json!({
            "key": &key, "headline": "p95", "target_half_width": 0.25,
            "observations_per_cohort": 4, "resource_ceiling": 100, "independent_unpaired": false
        }))
        .unwrap(),
    ];
    let result = benchstat::analysis::analyze(&manifest, &rows).unwrap();
    let sizing = result
        .get("cells")
        .unwrap()
        .get(&key)
        .unwrap()
        .get("sizing")
        .unwrap();
    assert_eq!(sizing.get("status").unwrap(), "unavailable");
    assert!(sizing.get("required_n").is_none());
}
