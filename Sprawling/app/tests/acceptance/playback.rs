// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::ffi::OsStr;
use std::process::Command;

use kernel::event::record::ToolAnswer;
use kernel::layout::CityLayout;
use kernel::{Address, AxError, IdemKey, RunId, Seq};
use serde_json::{Map, Value, json};

use crate::city::{self, History};
use crate::episodes::{Episode, Observed};
use crate::script::{self, Step};

const TEMPLATE: &str = include_str!("../../../city/skills/playback/template.html");

pub(crate) fn episode() -> Episode {
    Episode {
        step: Step {
            tool: "playback",
            args: json!({"action": "export", "name": "catalogue"}),
        },
        holds: |seen: &Observed<'_>| {
            let result = answered(seen.answer)?;
            let kept = CityLayout::new(seen.city)
                .playback_exports()
                .join(seen.setup.building)
                .join("catalogue.json");
            if result.get("file") == Some(&json!("catalogue.json")) && kept.is_file() {
                Ok(())
            } else {
                Err(format!(
                    "the export answered {result:?}; {} is not there",
                    kept.display()
                ))
            }
        },
    }
}

const NEWSROOM_RULES: &str = "confidential = false\nwrite = \"everything\"\n";

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "CLI acceptance fixture (child D4)"
)]
fn playback_cli_checks_the_page_against_the_workspace_used_to_export_it() {
    let fixture = tempfile::tempdir().unwrap();
    let profile = fixture.path().join("profile");
    let workspace = fixture.path().join("workspace");
    let bundle = fixture.path().join("history.json");
    let page = fixture.path().join("history.html");
    let template = fixture.path().join("template.html");
    std::fs::create_dir(&profile).unwrap();
    std::fs::write(&template, TEMPLATE).unwrap();
    let run = |args: &[&OsStr]| {
        let output = Command::new(env!("CARGO_BIN_EXE_sprawling"))
            .args(args)
            .env("USERPROFILE", &profile)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
        output.stdout
    };
    run(&["init".as_ref(), workspace.as_os_str()]);
    let export = [
        "playback".as_ref(),
        "export".as_ref(),
        workspace.as_os_str(),
    ];
    run(&[export.as_slice(), &["--out".as_ref(), bundle.as_os_str()]].concat());
    run(&[
        export.as_slice(),
        &[
            "--page".as_ref(),
            template.as_os_str(),
            "--out".as_ref(),
            page.as_os_str(),
        ],
    ]
    .concat());
    let checked = run(&[
        "playback".as_ref(),
        "check".as_ref(),
        page.as_os_str(),
        "--bundle".as_ref(),
        bundle.as_os_str(),
        "--city".as_ref(),
        workspace.as_os_str(),
    ]);
    let checked: Value = serde_json::from_slice(&checked).unwrap();
    for name in ["structure", "bundle", "source", "offline"] {
        assert_eq!(checked.get(name), Some(&json!({"status": "passed"})));
    }
}

#[test]
fn a_reporter_writes_the_day_and_an_editor_checks_it_against_the_city() {
    let dir = tempfile::tempdir().unwrap();
    let (reporter, _, _) = script::scripted(vec![Step {
        tool: "playback",
        args: json!({
            "action": "export",
            "name": "day-1",
            "building": "newsroom",
            "page": TEMPLATE,
        }),
    }]);
    let (mut worker, ledger) = city::city_with_a_model(dir.path(), reporter);
    city::raise(&mut worker, "newsroom", "minimal");
    city::rules(dir.path(), "newsroom", NEWSROOM_RULES);
    city::move_in(dir.path(), "newsroom/reporter");
    city::move_in(dir.path(), "newsroom/editor");
    let wrote = dispatch(&mut worker, "newsroom/reporter");
    drop(worker);
    let (editor, _, _) = script::scripted(vec![Step {
        tool: "playback",
        args: json!({"action": "check", "file": "day-1.html"}),
    }]);
    let mut worker = city::open_worker(dir.path(), Box::new(editor));
    let checked = dispatch(&mut worker, "newsroom/editor");
    drop(worker);

    let history = History::read(&ledger);
    let kept = CityLayout::new(dir.path())
        .playback_exports()
        .join("newsroom")
        .join("day-1.html");
    let page = std::fs::read(&kept).unwrap_or_default();
    let by_person = accounting::playback::check(&page, &accounting::playback::Asked::default());
    let report = result_at(&history, "newsroom/reporter");
    let check = result_at(&history, "newsroom/editor");
    assert_eq!(
        (
            wrote.map_err(|err| *err.code()),
            checked.map_err(|err| *err.code()),
            report.get("file").cloned(),
            report.get("offline").cloned(),
            ["structure", "source", "offline"].map(|item| check.get(item).cloned()),
            by_person.structure,
        ),
        (
            Ok(()),
            Ok(()),
            Some(json!("day-1.html")),
            Some(json!({"status": "passed"})),
            [
                Some(json!({"status": "passed"})),
                Some(json!({"status": "passed"})),
                Some(json!({"status": "passed"})),
            ],
            accounting::playback::Verdict::Passed,
        ),
        "the reporter heard {report:?}; the editor heard {check:?}"
    );
}

fn dispatch(worker: &mut accounting::worker::RunWorker, room: &str) -> Result<(), AxError> {
    worker.handle(wire::Command::Dispatch {
        addr: Address::parse(room).unwrap(),
        task: "Look back at the newsroom's day with the playback tool.".to_owned(),
        goal: "the playback tool has answered".to_owned(),
        policy: kernel::RunPolicy::of(kernel::Mode::Chat),
        idem: IdemKey::derive(&RunId::CITY, Seq::FIRST, room.as_bytes()),
        session: None,
        resume: None,
        images: Vec::new(),
        effort: None,
        model: None,
    })
}

fn result_at(history: &History, room: &str) -> Map<String, Value> {
    history
        .started()
        .iter()
        .filter(|started| started.addr.as_ref().map(Address::as_str) == Some(room))
        .flat_map(|started| history.calls_of(started.run))
        .find(|call| call.called.name.as_str() == "playback")
        .and_then(|call| call.results.into_iter().next())
        .map(|result| match result.answer {
            ToolAnswer::Answered { result } => result.as_map().clone(),
            ToolAnswer::Failed { error } => error.as_map().clone(),
        })
        .unwrap_or_default()
}

fn answered(answer: &ToolAnswer) -> Result<&Map<String, Value>, String> {
    match answer {
        ToolAnswer::Answered { result } => Ok(result.as_map()),
        ToolAnswer::Failed { error } => Err(format!("failed: {:?}", error.as_map())),
    }
}
