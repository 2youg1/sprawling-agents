// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use super::*;

pub(super) fn run(task: &Value) -> Result<()> {
    let role = task
        .get("role")
        .and_then(Value::as_str)
        .ok_or("missing role in approved local task")?;
    let source = task.get("source").ok_or("missing selected passage")?;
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
                names == ["paragraph_get", "task_delegate", "result_return"],
                "unexpected parent role authority",
            )?;
            let request = json!({"request_key": key(11)});
            let committed = client.call("task_delegate", &request)?;
            let replayed = client.call("task_delegate", &request)?;
            require(
                committed.get("receipt").is_some()
                    && committed.get("receipt") == replayed.get("receipt")
                    && replayed.get("replayed") == Some(&json!(true)),
                "a repeated delegation returned a different receipt",
            )
        }
        "worker" => {
            require(
                names == ["paragraph_get", "result_return"],
                "unexpected Worker authority",
            )?;
            let text = body
                .split_whitespace()
                .take(6)
                .collect::<Vec<_>>()
                .join(" ");
            let request = json!({"request_key": key(12), "body": format!("Worker review: {text}")});
            let returned = client.call("result_return", &request)?;
            require(
                returned.get("receipt").is_some_and(Value::is_string),
                "Worker review could not be returned",
            )
        }
        _ => Err("invalid approved role".into()),
    }
}
