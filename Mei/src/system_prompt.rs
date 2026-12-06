// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::borrow::Cow;
use std::collections::HashMap;
use std::io;
use std::path::PathBuf;

use crate::doctor::toolchain::{self, Tool};
use crate::doctor::{self, Environment};
use crate::error::{Code, Diagnostic, Result};

pub const TEMPLATE: &str = include_str!("MEI.md");
const CONFIG: &str = "MEI_SYSTEM_PROMPT";
const OPEN_SECTION: &str = "<toolchain>";
const CLOSE_SECTION: &str = "</toolchain>";
const OPEN_VERSION: &str = "{{version:";
const CLOSE_VERSION: &str = "}}";

pub(crate) fn template() -> Result<Cow<'static, str>> {
    Ok(match std::env::var_os(CONFIG) {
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
    })
}

fn section(prompt: &str) -> Option<(&str, &str, &str)> {
    let (prefix, section) = prompt.rsplit_once(OPEN_SECTION)?;
    let (body, suffix) = section.split_once(CLOSE_SECTION)?;
    Some((prefix, body, suffix))
}

fn next_version(body: &str) -> Option<(&str, &str, &str)> {
    let (text, variable) = body.split_once(OPEN_VERSION)?;
    let (name, rest) = variable.split_once(CLOSE_VERSION)?;
    Some((text, name, rest))
}

pub(crate) fn selected_tools(prompt: &str) -> Vec<Tool> {
    let mut selected = Vec::new();
    if let Some((_, mut body, _)) = section(prompt) {
        while let Some((_, name, rest)) = next_version(body) {
            if let Some(tool) = Tool::named(name)
                && !selected.contains(&tool)
            {
                selected.push(tool);
            }
            body = rest;
        }
    }
    selected
}

pub(crate) fn render(
    template: Cow<'_, str>,
    environment: &Environment,
    tools: &toolchain::Selection,
) -> String {
    let Some((prefix, body, suffix)) = section(&template) else {
        return template.into_owned();
    };
    let mut system = String::with_capacity(template.len());
    system.push_str(prefix);
    system.push_str(OPEN_SECTION);
    let mut versions = HashMap::new();
    let mut rest = body;
    while let Some((text, name, next)) = next_version(rest) {
        system.push_str(text);
        if command_name(name) {
            let version =
                versions
                    .entry(name)
                    .or_insert_with(|| match probe(name, environment, tools) {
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
    system
}

fn command_name(name: &str) -> bool {
    name.as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphanumeric)
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

fn probe(
    name: &str,
    environment: &Environment,
    tools: &toolchain::Selection,
) -> io::Result<Option<String>> {
    if let Some(version) = tools.version(name) {
        return Ok(version.map(str::to_owned));
    }
    let path = environment.child_path().map_err(io::Error::other)?;
    if name == "uv" {
        return toolchain::version(&environment.uv.executable, Some(&path));
    }
    match doctor::first_path_executable(name, &path) {
        Some(executable) => toolchain::version(&std::path::absolute(executable)?, Some(&path)),
        None => Ok(None),
    }
}
