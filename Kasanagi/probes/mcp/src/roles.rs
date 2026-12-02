// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;
use std::time::Duration;

use super::*;

pub(super) fn run(task: &Value) -> Result<()> {
    let role = task
        .get("role")
        .and_then(Value::as_str)
        .ok_or("missing role in approved local task")?;
    let source = task.get("source").ok_or("missing selected passage")?;
    let git_oid = task.get("git_oid").and_then(Value::as_str);
    let bearer = SecretString::from(std::env::var(SESSION_ENV)?);
    let mut client = connect_using(Path::new("/bin/kusanagi"), Path::new("/work"), bearer)?;
    let tools = client.list()?;
    let names: Vec<_> = tools
        .get("tools")
        .and_then(Value::as_array)
        .ok_or("role tool discovery failed")?
        .iter()
        .filter_map(|entry| entry.get("name").and_then(Value::as_str))
        .collect();
    let selected = client.call("paragraph_get", source)?;
    let body = selected
        .get("body")
        .and_then(Value::as_str)
        .ok_or("missing approved role source")?;
    match role {
        "coordinator" | "secondary" => {
            require(
                names
                    == [
                        "paragraph_get",
                        "task_delegate",
                        "result_return",
                        "child_result_get",
                    ],
                "unexpected parent role authority",
            )?;
            parent(&mut client, role)
        }
        "worker" => {
            require(
                names == ["paragraph_get", "result_return"],
                "unexpected Worker authority",
            )?;
            worker(&mut client, body, git_oid)
        }
        _ => Err("invalid approved role".into()),
    }
}

fn parent(client: &mut Sprawling, role: &str) -> Result<()> {
    let name = if role == "coordinator" {
        "Coordinator"
    } else {
        "Secondary"
    };
    let progress = json!({"request_key":key(10), "body":format!("{name} delegated the approved task."), "status":"progress"});
    let _first = client.call("result_return", &progress)?;
    let request = json!({"request_key": key(11)});
    let committed = client.call("task_delegate", &request)?;
    let replayed = client.call("task_delegate", &request)?;
    require(
        committed.get("receipt").is_some()
            && committed.get("receipt") == replayed.get("receipt")
            && replayed.get("replayed") == Some(&json!(true)),
        "a repeated delegation returned a different receipt",
    )?;
    for _ in 0..130 {
        let latest = client.call("child_result_get", &json!({}))?;
        let report = &latest["report"];
        if report["stage"] == "completed" {
            let body = report["body"].as_str().ok_or("missing child result")?;
            let receipt = report["receipt"].as_str().ok_or("missing child receipt")?;
            let mut forwarded = json!({"request_key":key(12), "body":format!("{name} reviewed: {body}"),
                "status":"completed", "child_receipt":receipt});
            if let Some(oid) = report["git_oid"].as_str() {
                forwarded["git_oid"] = json!(oid);
            }
            let returned = client.call("result_return", &forwarded)?;
            return require(
                returned["receipt"].is_string(),
                "forwarded report was rejected",
            );
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err("the direct child did not complete in time".into())
}

fn worker(client: &mut Sprawling, body: &str, git_oid: Option<&str>) -> Result<()> {
    let progress = json!({"request_key":key(10), "body":"Worker checked the approved source.", "status":"progress"});
    let _first = client.call("result_return", &progress)?;
    std::thread::sleep(Duration::from_secs(4));
    let text = if let Some(oid) = git_oid {
        require(
            body.contains(oid),
            "the worker could not confirm the exact approved Git source",
        )?;
        "Worker checked the approved Git snapshot.".to_owned()
    } else {
        let selected = body
            .split_whitespace()
            .take(6)
            .collect::<Vec<_>>()
            .join(" ");
        format!("Worker review: {selected}")
    };
    let mut request = json!({"request_key": key(12), "body": text});
    if let Some(oid) = git_oid {
        request["git_oid"] = json!(oid);
    }
    let returned = client.call("result_return", &request)?;
    require(
        returned["receipt"].is_string(),
        "Worker review could not be returned",
    )
}
