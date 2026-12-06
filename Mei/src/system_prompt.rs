// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::borrow::Cow;
use std::collections::HashMap;
use std::io::{self, BufRead as _, Read as _, Seek as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::child_exit;
use crate::doctor::{self, Environment};
use crate::error::{Code, Diagnostic, Result};

pub const TEMPLATE: &str = include_str!("MEI.md");
const CONFIG: &str = "MEI_SYSTEM_PROMPT";
const OPEN_SECTION: &str = "<toolchain>";
const CLOSE_SECTION: &str = "</toolchain>";
const OPEN_VERSION: &str = "{{version:";
const CLOSE_VERSION: &str = "}}";
const PROBE_TIMEOUT: Duration = Duration::from_secs(3);
const OUTPUT_LIMIT: u64 = 1024;

pub(crate) fn render(environment: &Environment) -> Result<String> {
    let template = match std::env::var_os(CONFIG) {
        Some(path) => {
            let path = PathBuf::from(path);
            Cow::Owned(std::fs::read_to_string(&path).map_err(|err| {
                Diagnostic::new(
                    Code::Config,
                    "read the Mei system prompt template",
                    err.to_string(),
                    format!("set {CONFIG} to a readable UTF-8 MEI.md file or unset it"),
                )
                .with_path(path.display().to_string())
            })?)
        }
        None => Cow::Borrowed(TEMPLATE),
    };
    let Some((prefix, section)) = template.rsplit_once(OPEN_SECTION) else {
        return Ok(template.into_owned());
    };
    let Some((section, suffix)) = section.split_once(CLOSE_SECTION) else {
        return Ok(template.into_owned());
    };
    let mut system = String::with_capacity(template.len());
    system.push_str(prefix);
    system.push_str(OPEN_SECTION);
    let mut versions = HashMap::new();
    let mut rest = section;
    while let Some((text, variable)) = rest.split_once(OPEN_VERSION) {
        let Some((name, next)) = variable.split_once(CLOSE_VERSION) else {
            break;
        };
        system.push_str(text);
        if command_name(name) {
            let version = versions
                .entry(name)
                .or_insert_with(|| match probe(name, environment) {
                    Ok(Some(version)) => version,
                    Ok(None) | Err(_) => "unavailable".to_owned(),
                });
            system.push_str(version);
        } else {
            system.push_str(OPEN_VERSION);
            system.push_str(name);
            system.push_str(CLOSE_VERSION);
        }
        rest = next;
    }
    system.push_str(rest);
    system.push_str(CLOSE_SECTION);
    system.push_str(suffix);
    Ok(system)
}

fn command_name(name: &str) -> bool {
    name.as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphanumeric)
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

fn probe(name: &str, environment: &Environment) -> io::Result<Option<String>> {
    if name == "uv" {
        return version(&environment.uv.executable);
    }
    let path = std::env::var_os("PATH");
    let candidates = doctor::executable_candidates(name, path).map_err(io::Error::other)?;
    match candidates.into_iter().next() {
        Some(executable) => version(&std::path::absolute(executable)?),
        None => Ok(None),
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "Mei runs version probes as local child processes outside city child management"
)]
fn version(executable: &Path) -> io::Result<Option<String>> {
    let mut capture = tempfile::tempfile()?;
    let mut child = Command::new(executable)
        .arg("--version")
        .env("RUSTUP_AUTO_INSTALL", "0")
        .env("COREPACK_ENABLE_NETWORK", "0")
        .stdin(Stdio::null())
        .stdout(capture.try_clone()?)
        .stderr(Stdio::null())
        .spawn()?;
    let status = child_exit::wait(&mut child, PROBE_TIMEOUT);
    if !matches!(status, Ok(Some(_))) {
        child_exit::terminate(&mut child).map_err(|err| match err {
            child_exit::TerminateError::Kill(err) | child_exit::TerminateError::Wait(err) => err,
        })?;
    }
    if !status?.is_some_and(|status| status.success()) {
        return Ok(None);
    }
    capture.rewind()?;
    let mut line = Vec::new();
    let count = io::BufReader::new(capture.take(OUTPUT_LIMIT)).read_until(b'\n', &mut line)?;
    if u64::try_from(count).is_ok_and(|count| count == OUTPUT_LIMIT) && !line.ends_with(b"\n") {
        return Ok(None);
    }
    let Ok(text) = std::str::from_utf8(&line) else {
        return Ok(None);
    };
    Ok(text
        .split_ascii_whitespace()
        .find(|word| {
            word.as_bytes().first().is_some_and(u8::is_ascii_digit)
                && word.contains('.')
                && word
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'+'))
        })
        .map(str::to_owned))
}
