// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::io::BufRead;
use std::path::Path;

use serde_json::{Map, Value};

use crate::error::{Code, Diagnostic, Result};
use crate::transport::SessionId;

fn failure(
    action: impl Into<String>,
    subject: impl Into<String>,
    path: impl Into<String>,
) -> Diagnostic {
    Diagnostic::new(
        Code::Session,
        action,
        subject,
        "use a Mei JSONL whose first line is the initial user prompt and whose last assistant line has stop_reason=end_turn",
    )
    .with_path(path)
}

fn offending_value(value: Option<&Value>) -> String {
    value.map_or_else(|| "<missing>".to_owned(), Value::to_string)
}

pub fn read(path: &Path) -> Result<Vec<Value>> {
    let mut messages = Vec::new();
    replay(path, |message| {
        messages.push(message);
        Ok(())
    })?;
    Ok(messages)
}

#[derive(Default)]
pub struct Session {
    pub history: crate::request::History,
    pub system: Option<SystemSnapshot>,
    pub id: Option<SessionId>,
}

pub struct SystemSnapshot {
    pub(crate) value: Value,
    pub(crate) managed: Map<String, Value>,
}

impl SystemSnapshot {
    fn read(event: &mut Map<String, Value>) -> Option<Self> {
        let value = event.remove("system")?;
        let managed = match event.remove("toolchains") {
            Some(Value::Object(versions)) => versions,
            _ => Map::new(),
        };
        Some(Self { value, managed })
    }
}

pub fn session(path: &Path) -> Result<Session> {
    let mut history = crate::request::History::default();
    let Metadata { system, id } = replay(path, |message| history.push(&message).map(|_| ()))?;
    Ok(Session {
        history,
        system,
        id,
    })
}

#[derive(Default)]
struct Metadata {
    system: Option<SystemSnapshot>,
    id: Option<SessionId>,
}

fn replay(path: &Path, mut append: impl FnMut(Value) -> Result<()>) -> Result<Metadata> {
    let file = std::fs::File::open(path).map_err(|err| {
        failure(
            "open the Mei resume log",
            err.to_string(),
            path.display().to_string(),
        )
    })?;
    let mut reader = std::io::BufReader::new(file);
    let mut last = None;
    let mut metadata = Metadata::default();
    let mut line = String::new();
    let mut line_number = 0_usize;
    loop {
        line_number = line_number.saturating_add(1);
        let where_failed = || format!("{}:{line_number}", path.display());
        line.clear();
        let count = reader
            .read_line(&mut line)
            .map_err(|err| failure("read the Mei resume log", err.to_string(), where_failed()))?;
        if count == 0 {
            break;
        }
        let source = line.strip_suffix('\n').map_or(line.as_str(), |source| {
            source.strip_suffix('\r').unwrap_or(source)
        });
        let mut value: Value = match serde_json::from_str(source) {
            Ok(value) => value,
            Err(_) if is_raw_usage_observation(source) => continue,
            Err(err) => {
                return Err(failure(
                    "parse a Mei resume log line",
                    err.to_string(),
                    where_failed(),
                )
                .into());
            }
        };
        if value.get("type").and_then(Value::as_str) == Some("mei.obs") {
            match value.get("kind").and_then(Value::as_str) {
                Some("system_prompt") if metadata.system.is_none() => {
                    metadata.system = value.as_object_mut().and_then(SystemSnapshot::read);
                }
                Some("session") if metadata.id.is_none() => {
                    metadata.id = value
                        .get("id")
                        .and_then(Value::as_str)
                        .and_then(SessionId::parse);
                }
                _ => {}
            }
            continue;
        }
        let Value::Object(mut object) = value else {
            return Err(failure(
                "validate a Mei resume log line",
                "each line must be one message object",
                where_failed(),
            )
            .with_value(value.to_string())
            .into());
        };
        let role_value = object.get("role");
        let role = role_value.and_then(Value::as_str).ok_or_else(|| {
            failure(
                "validate a Mei resume log line",
                "role must be user or assistant",
                where_failed(),
            )
            .with_value(offending_value(role_value))
        })?;
        if role != "user" && role != "assistant" {
            return Err(failure(
                "validate a Mei resume log line",
                "role must be user or assistant",
                where_failed(),
            )
            .with_value(offending_value(role_value))
            .into());
        }
        let content_value = object.get("content");
        content_value
            .filter(|content| content.is_string() || content.is_array())
            .ok_or_else(|| {
                failure(
                    "validate a Mei resume log line",
                    "content must be a string or an array",
                    where_failed(),
                )
                .with_value(offending_value(content_value))
            })?;
        if last.is_none() && role != "user" {
            return Err(failure(
                "validate the initial Mei prompt",
                "the first line must contain the initial user prompt",
                where_failed(),
            )
            .with_value(offending_value(role_value))
            .into());
        }
        last = Some((role == "assistant", object.remove("stop_reason")));
        object.retain(|key, _| matches!(key.as_str(), "role" | "content"));
        append(Value::Object(object))?;
    }
    let offending = match last {
        Some((true, Some(Value::String(stop)))) if stop == "end_turn" => return Ok(metadata),
        Some((true, stop)) => offending_value(stop.as_ref()),
        Some((false, _)) => "\"user\"".to_owned(),
        None => "<empty log>".to_owned(),
    };
    Err(failure(
        "validate the complete Mei session",
        "the log is empty or does not end with an assistant end_turn",
        path.display().to_string(),
    )
    .with_value(offending)
    .into())
}

fn is_raw_usage_observation(source: &str) -> bool {
    serde_json::from_str::<crate::transport::MessagesReply>(source).is_ok_and(|record| {
        record.usage.is_some()
            && record.fields.get("type").and_then(Value::as_str) == Some("mei.obs")
            && record.fields.get("kind").and_then(Value::as_str) == Some("usage")
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, reason = "test code")]
mod tests {
    use super::*;
    use crate::error::Error;

    #[test]
    fn empty_partial_and_foreign_logs_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        for (name, bytes) in [
            ("empty", ""),
            ("partial", "{\"role\":\"user\",\"content\":\"first\"}\n"),
            (
                "foreign",
                "{\"role\":\"assistant\",\"content\":\"old\",\"stop_reason\":\"end_turn\"}\n",
            ),
            ("bad-json", "not json\n"),
        ] {
            let path = dir.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            let expected_path = if matches!(name, "empty" | "partial") {
                path.display().to_string()
            } else {
                format!("{}:1", path.display())
            };
            match read(&path).unwrap_err() {
                Error::Diagnostic(diagnostic) => {
                    assert_eq!(diagnostic.code, Code::Session, "{name}");
                    assert_eq!(
                        diagnostic.path.as_deref(),
                        Some(expected_path.as_str()),
                        "{name}"
                    );
                }
                error @ Error::Body(_) => panic!("{name}: unexpected raw body: {error}"),
            }
        }
    }
}
