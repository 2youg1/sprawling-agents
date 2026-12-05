// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use citysim::{Scenario, ScriptModel, ScriptTool, concluding, run_scenario};
use kernel::{
    Address, ClockStampGranularity, ContentBlock, CostTier, Effect, FrozenConfig, ModelReturn,
    Payload, RenderIntent, RunId, Temporal, ToolCall, ToolMeta, ToolName, ToolOutcome, WriteDomain,
};
use runtime::bench::ToolBench;

fn prose(len: usize) -> String {
    let unit = "lorem ipsum dolor sit amet ";
    let mut out = unit.repeat(len / unit.len() + 1);
    out.truncate(len);
    out
}

fn bench_with(tools: Vec<Box<dyn kernel::Tool>>) -> ToolBench {
    let domain = WriteDomain::new(vec![Address::parse("sim/lobby/room1").unwrap()]).unwrap();
    let mut bench = ToolBench::new(domain);
    for tool in tools {
        bench.register(tool).unwrap();
    }
    bench
}

fn quiet_config() -> FrozenConfig {
    FrozenConfig {
        clock_stamp: ClockStampGranularity::Off,
        clock_zones: Vec::new(),
        sandbox: kernel::SandboxLimits::default(),
        mcp: Vec::new(),
        mcp_references: Vec::new(),
        skill_pins: std::collections::BTreeMap::new(),
        effort: None,
        second_threshold: None,
        search: kernel::config::SearchConfiguration::Default,
        catalog: kernel::config::CatalogExposure::default(),
    }
}

fn probe_meta() -> ToolMeta {
    ToolMeta {
        name: ToolName::parse("probe").unwrap(),
        disclosure: "scripted probe; call it when the scenario says so".into(),
        params: Payload::empty(),
        effect: Effect::Read,
        cost_tier: CostTier::Free,
        timeout: None,
        render: RenderIntent::Generic,
        temporal: Temporal::Timeless,
    }
}

fn call(id: &str) -> ToolCall {
    ToolCall {
        id: id.to_owned(),
        name: ToolName::parse("probe").unwrap(),
        args: Payload::empty(),
    }
}

fn loud_result() -> ToolOutcome {
    ToolOutcome {
        result: Payload::of(&serde_json::json!({ "note": prose(15_000) })).unwrap(),
        attachments: Vec::new(),
    }
}

fn scenario() -> Scenario {
    let reply = prose(20_000);
    Scenario {
        run: RunId::parse("0198f6a2-7c4a-7bbb-9d1e-0000000000ff").unwrap(),
        who: "worker@sim.1".into(),
        addr: Address::parse("sim/lobby/room1").unwrap(),
        task: "cross the budget mid-wave".into(),
        goal: "one over-budget wave, then stop".into(),
        job_md: "# JOB\nRun two probes, then conclude.".into(),
        model: ScriptModel::new(vec![
            ModelReturn::bare(
                kernel::model::message_payload(&[ContentBlock::Text { text: reply }]).unwrap(),
                vec![call("call-1"), call("call-2")],
            ),
            concluding("the probes answered; nothing else to do").unwrap(),
        ]),
        bench: bench_with(vec![Box::new(ScriptTool::new(
            probe_meta(),
            vec![Ok(loud_result()), Ok(loud_result())],
        ))]),
        config: quiet_config(),
        checkpoint: None,
        cancel: None,
        steer: None,
        sieve: None,
    }
}

#[test]
fn the_same_script_replays_byte_for_byte() {
    let one = run_scenario(scenario()).unwrap();
    let two = run_scenario(scenario()).unwrap();
    assert_eq!(one.lines, two.lines, "same scenario, same bytes");
}
