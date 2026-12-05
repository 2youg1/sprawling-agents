// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn s3_14_the_run_is_byte_identical_when_replayed() {
    let first = run_scenario(scenario(None)).unwrap();
    let second = run_scenario(scenario(None)).unwrap();
    assert_eq!(first.lines, second.lines);
}

#[test]
fn two_reads_in_one_wave_are_two_calls() {
    fn args(path: &str) -> Payload {
        let mut map = serde_json::Map::new();
        map.insert("path".to_owned(), serde_json::Value::String(path.into()));
        Payload::new(map).unwrap()
    }
    fn probe_at(id: &str, path: &str) -> ToolCall {
        ToolCall {
            id: id.to_owned(),
            name: ToolName::parse("probe").unwrap(),
            args: args(path),
        }
    }

    let report = run_scenario(Scenario {
        model: ScriptModel::new(vec![
            ModelReturn {
                usage: None,
                stop: None,
                billed_usd_micros: None,
                message: Payload::empty(),
                calls: vec![
                    probe_at("call-1", "alpha.md"),
                    probe_at("call-2", "beta.md"),
                ],
            },
            concluding("both probes answered").unwrap(),
        ]),
        bench: bench_with(vec![Box::new(ScriptTool::new(
            probe_meta(),
            vec![
                Ok(ToolOutcome {
                    result: args("first"),
                    attachments: Vec::new(),
                }),
                Ok(ToolOutcome {
                    result: args("second"),
                    attachments: Vec::new(),
                }),
            ],
        ))]),
        ..scenario(None)
    })
    .unwrap();

    let results: Vec<serde_json::Value> = report
        .lines
        .iter()
        .map(|line| serde_json::from_slice::<serde_json::Value>(line).unwrap())
        .filter(|value| value["kind"] == "tool_result")
        .map(|value| value["data"].clone())
        .collect();
    assert_eq!(results.len(), 2, "both calls answer: {results:?}");
    for (n, result) in results.iter().enumerate() {
        assert!(
            result.get("error").is_none(),
            "call {n} came back as an error: {result}"
        );
        assert!(
            result.get("result").is_some(),
            "call {n} came back without a result: {result}"
        );
    }
}

#[test]
fn two_runs_interleaved_on_one_ledger_replay_byte_identically() {
    fn other_room() -> Scenario {
        let mut second = scenario(None);
        second.run = RunId::parse("0198f6a2-7c4a-7bbb-9d1e-000000000100").unwrap();
        second.who = "worker@sim.2".into();
        second.task = "close the minimal loop again".into();
        second
    }
    fn both() -> Vec<Vec<u8>> {
        let mut ledger = citysim::MemLedger::new();
        citysim::run_scenario_on(&mut ledger, scenario(None)).unwrap();
        let report = citysim::run_scenario_on(&mut ledger, other_room()).unwrap();
        report.lines
    }

    let once = both();
    let twice = both();
    assert_eq!(once, twice, "one ledger, two runs, the same bytes");

    let runs: std::collections::BTreeSet<String> = once
        .iter()
        .map(|line| {
            let value: serde_json::Value = serde_json::from_slice(line).unwrap();
            value["run"].as_str().unwrap().to_owned()
        })
        .collect();
    for run in [
        "0198f6a2-7c4a-7bbb-9d1e-0000000000ff",
        "0198f6a2-7c4a-7bbb-9d1e-000000000100",
    ] {
        assert!(
            runs.contains(run),
            "both runs wrote into the one history: {runs:?}"
        );
    }

    citysim::check_chain(once).unwrap();
}

#[test]
fn a_reply_that_says_nothing_freezes_as_limit_rather_than_done() {
    let mut sc = scenario(None);
    sc.model = ScriptModel::from_wire(
        kernel::DialectKind::Anthropic,
        vec![serde_json::json!({
            "content": [],
            "stop_reason": "max_tokens",
            "usage": { "input_tokens": 5038, "output_tokens": 16 },
        })],
    )
    .unwrap();
    sc.bench = bench_with(Vec::new());
    let report = run_scenario(sc).unwrap();
    assert_eq!(report.completion, "limit");
    let frozen: serde_json::Value = serde_json::from_slice(report.lines.last().unwrap()).unwrap();
    assert_eq!(frozen["kind"], "run_frozen");
    assert_eq!(frozen["data"]["completion"], "limit");
    assert!(
        frozen["data"].get("evidence").is_none(),
        "a run that said nothing cites nothing: {frozen}"
    );
}
