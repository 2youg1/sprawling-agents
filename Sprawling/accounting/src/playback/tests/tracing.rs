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
    clippy::disallowed_methods,
    reason = "test code: the instrument samples its own clock"
)]

use kernel::{EventKind, RunId};
use serde_json::{Value, json};

use super::super::export;
use super::evidence::{answered, called};
use super::{Line, person, run, write};

fn attempt(model: &str) -> Value {
    json!({"segments": [], "model": model})
}

fn committing(commits: u8, padding: usize) -> Vec<Line> {
    let (r1, r2) = (run(1), run(2));
    let (at, away) = (Some("lab/a"), Some("yard/b"));
    let mut script: Vec<Line> = vec![
        (RunId::CITY, None, EventKind::CityInitialized, json!({})),
        (r1, at, EventKind::RunStarted, json!({})),
        (r2, away, EventKind::RunStarted, json!({})),
    ];
    for n in 1..=commits {
        for k in 0..padding {
            let id = format!("p{n}-{k}");
            script.extend([
                (r2, away, EventKind::ToolCalled, called(&id, "read")),
                (r2, away, EventKind::ToolResult, answered(&id, "read")),
            ]);
        }
        let id = format!("c{n}");
        script.extend([
            (r1, at, EventKind::ModelCalled, attempt("m")),
            (r1, at, EventKind::ToolCalled, called(&id, "edit")),
            (r1, at, EventKind::ToolResult, answered(&id, "edit")),
            (
                r1,
                at,
                EventKind::CheckpointCommitted,
                json!({"oid": format!("{n:02x}").repeat(20), "scope": ["lab"], "files": []}),
            ),
        ]);
    }
    script
}

#[test]
#[ignore = "an instrument: run it by name with --run-ignored only --no-capture"]
fn instrument_evidence_cost() {
    for commits in [50u8, 100, 200] {
        let dir = tempfile::tempdir().unwrap();
        let lines = super::lines(committing(commits, 8));
        write(dir.path(), &lines, b"");
        let started = std::time::Instant::now();
        let bundle = export(dir.path(), &person()).unwrap();
        let elapsed = started.elapsed();
        println!(
            "instrument_evidence_cost commits={commits} lines={} events={} export_ms={:.1}",
            lines.len(),
            bundle.events(),
            elapsed.as_secs_f64() * 1_000.0
        );
    }
}
