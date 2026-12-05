// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::error::{Code, Diagnostic, Error, Result};

const PERSON: &str = "user";

#[must_use]
pub fn render(text: &str) -> String {
    format!("{PERSON}: {text}")
}

fn join_steer(body: &mut String, line: &str) {
    if body.is_empty() {
        *body = line.to_owned();
    } else if body.ends_with('\n') {
        body.push_str(line);
    } else {
        body.push('\n');
        body.push_str(line);
    }
}

pub fn append_to_content(content: &mut Value, text: &str) {
    let line = render(text);
    match content {
        Value::String(body) => join_steer(body, &line),
        Value::Array(blocks) => {
            if let Some(Value::Object(block)) = blocks.iter_mut().rev().find(|block| {
                block.get("type").and_then(Value::as_str) == Some("text")
                    && block.get("text").and_then(Value::as_str).is_some()
            }) {
                let Some(Value::String(body)) = block.get_mut("text") else {
                    return;
                };
                join_steer(body, &line);
                return;
            }
            blocks.push(json!({"type": "text", "text": line}));
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::Object(_) => {
            *content = Value::String(line);
        }
    }
}

pub fn land(results: &mut [Value], steers: &[String]) {
    let Some(last) = results.last_mut() else {
        return;
    };
    let Some(content) = last.get_mut("content") else {
        return;
    };
    for text in steers {
        if text.is_empty() {
            continue;
        }
        append_to_content(content, text);
    }
}

pub struct Intake {
    path: PathBuf,
    offset: u64,
    pending: Vec<u8>,
    scanned: usize,
}

impl Intake {
    pub fn open(path: impl AsRef<Path>) -> Result<Intake> {
        Ok(Intake {
            path: path.as_ref().to_path_buf(),
            offset: 0,
            pending: Vec::new(),
            scanned: 0,
        })
    }

    pub fn drain(&mut self) -> Result<Vec<String>> {
        let mut file = match File::open(&self.path) {
            Ok(file) => file,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => return Err(self.io("open the Mei steer file", err)),
        };
        file.seek(SeekFrom::Start(self.offset))
            .map_err(|err| self.io("seek the Mei steer file", err))?;
        let previous = self.pending.len();
        let read = match file.read_to_end(&mut self.pending) {
            Ok(read) => read,
            Err(err) => {
                self.pending.truncate(previous);
                return Err(self.io("read the Mei steer file", err));
            }
        };
        let read = u64::try_from(read).map_err(|_| {
            Error::Diagnostic(
                Diagnostic::new(
                    Code::Config,
                    "measure a Mei steer append",
                    "the newly appended bytes do not fit in u64",
                    "keep each steer line small enough for the Face JSONL contract",
                )
                .with_path(self.path.display().to_string()),
            )
        })?;
        self.offset = self.offset.saturating_add(read);
        self.take_lines()
    }

    #[expect(
        clippy::indexing_slicing,
        reason = "a line starts at zero or after the preceding delimiter and ends at the current delimiter index"
    )]
    fn take_lines(&mut self) -> Result<Vec<String>> {
        let mut consumed = 0;
        let lines = self.pending.iter().enumerate().skip(self.scanned);
        let result = lines
            .filter_map(|(index, byte)| (*byte == b'\n').then_some(index))
            .try_fold(Vec::new(), |mut steers, end| {
                let line = &self.pending[consumed..end];
                consumed = end.saturating_add(1);
                let line = line.strip_suffix(b"\r").unwrap_or(line);
                if !line.is_empty() {
                    steers.push(self.parse_line(line)?);
                }
                Ok(steers)
            });
        self.pending.drain(..consumed);
        self.scanned = if result.is_ok() {
            self.pending.len()
        } else {
            0
        };
        result
    }

    fn parse_line(&self, line: &[u8]) -> Result<String> {
        let line = std::str::from_utf8(line).map_err(|err| {
            Error::Diagnostic(
                Diagnostic::new(
                    Code::Config,
                    "decode a Mei steer line",
                    err.to_string(),
                    "append one UTF-8 JSON object per line shaped as {\"text\":\"…\"}",
                )
                .with_path(self.path.display().to_string()),
            )
        })?;
        let mut value: Value = serde_json::from_str(line).map_err(|err| {
            Error::Diagnostic(
                Diagnostic::new(
                    Code::Config,
                    "parse a Mei steer line",
                    err.to_string(),
                    "append one JSON object per line shaped as {\"text\":\"…\"}",
                )
                .with_path(self.path.display().to_string())
                .with_value(line.to_owned()),
            )
        })?;
        match value.get_mut("text").map(Value::take) {
            Some(Value::String(text)) => Ok(text),
            _ => Err(Error::Diagnostic(
                Diagnostic::new(
                    Code::Config,
                    "read a Mei steer line",
                    "text is missing or is not a string",
                    "append one JSON object per line shaped as {\"text\":\"…\"}",
                )
                .with_path(self.path.display().to_string())
                .with_value(line.to_owned()),
            )),
        }
    }

    fn io(&self, action: &str, err: std::io::Error) -> Error {
        Error::Diagnostic(
            Diagnostic::new(
                Code::Config,
                action,
                err.to_string(),
                "keep MEI_STEER_PATH pointing at a readable JSONL file the Face appends",
            )
            .with_path(self.path.display().to_string()),
        )
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests {
    use super::*;

    #[test]
    fn intake_keeps_lines_after_a_malformed_entry() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("steer.jsonl");
        std::fs::write(
            &path,
            b"{\"text\":\"one\"}\ninvalid\n\r\n{\"text\":\"two\"}\r\n",
        )
        .unwrap();
        let mut intake = Intake::open(path).unwrap();
        assert!(intake.drain().is_err());
        assert_eq!(intake.drain().unwrap(), ["two"]);
        assert!(intake.drain().unwrap().is_empty());
    }
}
