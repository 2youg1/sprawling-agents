// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use serde::Deserialize;

use super::super::target::TaskState;

const READ: &str = r"
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$path = $env:SPRAWLING_TASK_PATH; $name = $env:SPRAWLING_TASK_NAME
$task = Get-ScheduledTask -TaskPath $path -TaskName $name -ErrorAction SilentlyContinue -ErrorVariable failure
if ($null -eq $task) {
  if ($failure.Count -eq 1 -and $failure[0].CategoryInfo.Category -eq 'ObjectNotFound') {
    [ordered]@{ state = 'absent' } | ConvertTo-Json -Compress
    exit 0
  }
  exit 3
}
$definition = [xml](Export-ScheduledTask -TaskPath $path -TaskName $name)
$flag = $definition.Task.Settings['Enabled']
if ($null -ne $flag) { [void]$definition.Task.Settings.RemoveChild($flag) }
$digest = [Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($definition.OuterXml))
$state = if ($task.Settings.Enabled) { 'enabled' } else { 'disabled' }
[ordered]@{ state = $state; definition_sha256 = [BitConverter]::ToString($digest).Replace('-', '').ToLowerInvariant() } | ConvertTo-Json -Compress
";

const SWITCH: &str = r"
$ErrorActionPreference='Stop'
$path = $env:SPRAWLING_TASK_PATH; $name = $env:SPRAWLING_TASK_NAME
if ($env:SPRAWLING_TASK_SWITCH -eq 'enable') {
  [void](Enable-ScheduledTask -TaskPath $path -TaskName $name)
} elseif ($env:SPRAWLING_TASK_SWITCH -eq 'disable') {
  [void](Disable-ScheduledTask -TaskPath $path -TaskName $name)
} else { exit 4 }
";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::privacy) enum Switch {
    Enable,
    Disable,
}

#[derive(Debug)]
pub(in crate::privacy) enum TaskFault {
    Unavailable(kernel::AxError),

    Refused(Option<i32>),

    Malformed,
}

pub(in crate::privacy) fn read(path: &str, name: &str) -> Result<TaskState, TaskFault> {
    decoded(&asked(READ, path, name, None)?)
}

pub(in crate::privacy) fn write(path: &str, name: &str, switch: Switch) -> Result<(), TaskFault> {
    let word = match switch {
        Switch::Enable => "enable",
        Switch::Disable => "disable",
    };
    asked(SWITCH, path, name, Some(word)).map(drop)
}

fn asked(script: &str, path: &str, name: &str, switch: Option<&str>) -> Result<String, TaskFault> {
    use crate::doctor::asking::{self, Ended};

    let mut command = child::command(super::powershell().map_err(TaskFault::Unavailable)?);
    command
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            script,
        ])
        .env("SPRAWLING_TASK_PATH", path)
        .env("SPRAWLING_TASK_NAME", name);
    if let Some(word) = switch {
        command.env("SPRAWLING_TASK_SWITCH", word);
    }
    let mut first = true;
    match asking::ask(&mut command, super::PATIENCE, move |_| {
        std::mem::take(&mut first)
    }) {
        Ended::Exited {
            code: Some(0),
            kept,
        } => Ok(kept),
        Ended::Exited { code, .. } => Err(TaskFault::Refused(code)),
        Ended::Unstarted | Ended::Unanswered { .. } => Err(TaskFault::Unavailable(
            kernel::AxError::failure(
                kernel::AxCode::ToolUnavailable,
                "ask Windows about a scheduled task",
                "Windows PowerShell did not answer",
            )
            .with_recovery("nothing was written; check that Windows PowerShell starts, then read the page again"),
        )),
    }
}

#[derive(Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
enum Answer {
    Absent {},
    Enabled { definition_sha256: String },
    Disabled { definition_sha256: String },
}

fn decoded(line: &str) -> Result<TaskState, TaskFault> {
    match serde_json::from_str::<Answer>(line).map_err(|_| TaskFault::Malformed)? {
        Answer::Absent {} => Ok(TaskState::Absent),
        Answer::Enabled { definition_sha256 } => Ok(TaskState::Enabled {
            definition_sha256: digest(&definition_sha256)?,
        }),
        Answer::Disabled { definition_sha256 } => Ok(TaskState::Disabled {
            definition_sha256: digest(&definition_sha256)?,
        }),
    }
}

fn digest(hex: &str) -> Result<[u8; 32], TaskFault> {
    let bytes = super::bytes_of_hex(hex).ok_or(TaskFault::Malformed)?;
    <[u8; 32]>::try_from(bytes).map_err(|_| TaskFault::Malformed)
}
