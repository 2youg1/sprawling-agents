// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::process::{Command, Stdio};
use std::time::Duration;

use crate::capture::Store as CaptureStore;
use crate::doctor::Environment;
use crate::error::{Code, Diagnostic, Error, Result};

mod frame;
mod preview;
mod process;

use process::Interpreter;

pub use crate::capture::INLINE_BYTES;

const BOOT: &str = include_str!("boot.py");

const INLINE_KIB: u64 = INLINE_BYTES / 1024;

pub const IMAGE_CALL_LIMIT: usize = 2;
pub const IMAGE_MIB: usize = 5;

pub fn tool_description(environment: &Environment) -> String {
    format!(
        concat!(
            "<python version=\"{}\">\nA persistent python interpreter. Variables, imports, and the working directory (cwd) persist across calls. ",
            "Send calls you can already specify together in one response. They run in order and each returns its own result. ",
            "Wait for a result when it determines the next call. ",
            "An exception prints its traceback without ending the session, so you can recover and continue without rebuilding state. ",
            "Expressions do not auto-echo, so explicitly print any values you need to inspect. ",
            "If combined UTF-8 stdout/stderr is up to {} KiB, the tool returns it inline. ",
            "Larger or non-UTF-8 output returns a notice and the full path, or a Python expression that losslessly reconstructs a non-Unicode native path; ",
            "filter that file, or re-run with narrower output, in the next python call. ",
            "Run shell commands and CLIs through subprocess, capture their output, and check return codes. ",
            "Start child interpreters with sys.executable, so they inherit the active environment. ",
            "Call show_image(path) to attach a PNG, JPEG, GIF, or WebP picture as visual tool-result content; a picture is not text output. ",
            "Attach at most {} pictures per call and at most {} MiB per picture, on the call's own thread; a picture from another thread or a later call is refused with how to read it. ",
            "Because capabilities like web_search, web_fetch or sub-agent delegation are not exposed as built-in tools, ",
            "python serves as your interface to invoke external APIs, CLIs, headless tools, and more directly via subprocess.\n</python>"
        ),
        environment.python.version, INLINE_KIB, IMAGE_CALL_LIMIT, IMAGE_MIB
    )
}

const CLOSE_GRACE: Duration = Duration::from_secs(5);

fn failure(
    action: impl Into<String>,
    subject: impl Into<String>,
    recovery: impl Into<String>,
) -> Error {
    Error::Diagnostic(Diagnostic::new(Code::Python, action, subject, recovery))
}

pub(crate) struct Execution {
    pub content: serde_json::Value,
    pub failed: bool,
    pub previews: Vec<String>,
}

pub struct Py {
    interpreter: Interpreter,
    captures: CaptureStore,
    last_preview: Option<preview::Cached>,
}

impl Py {
    pub fn spawn() -> Result<Py> {
        let mut python = Py::prepare(None, None)?;
        python.interpreter.start()?;
        Ok(python)
    }

    pub fn spawn_in(environment: &Environment) -> Result<Py> {
        let mut python = Py::prepare_in(environment)?;
        python.interpreter.start()?;
        Ok(python)
    }

    pub fn prepare_in(environment: &Environment) -> Result<Py> {
        Py::prepare(Some(environment), Some(environment.child_path()?))
    }

    pub(crate) fn prepare_configured(
        environment: &Environment,
        path: std::ffi::OsString,
    ) -> Result<Py> {
        Py::prepare(Some(environment), Some(path))
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "Mei prepares its independent interpreter command"
    )]
    fn prepare(environment: Option<&Environment>, path: Option<std::ffi::OsString>) -> Result<Py> {
        let mut command = match environment {
            Some(environment) => Command::new(&environment.python.executable),
            None => Command::new(python_program()),
        };
        if let Some(path) = path {
            command.env("PATH", path);
        }
        command.current_dir(std::env::current_dir().map_err(|err| {
            failure(
                "bind the Python working directory",
                err.to_string(),
                "keep the session working directory accessible before starting Mei",
            )
        })?);
        command
            .args(["-u", "-c", BOOT])
            .arg(INLINE_BYTES.to_string());
        command.stdin(Stdio::piped());
        command.stdout(Stdio::piped());
        command.stderr(Stdio::inherit());
        if std::env::var_os("HARNESS").is_none() {
            let harness = std::env::current_exe().map_err(|err| {
                failure(
                    "resolve current_exe for HARNESS",
                    err.to_string(),
                    "set HARNESS to the Mei executable before starting it",
                )
            })?;
            command.env("HARNESS", harness);
        }
        #[cfg(test)]
        command.env("LC_ALL", "C").env("PYTHONUTF8", "0");
        let captures = CaptureStore::create()?;
        command.env("MEI_CAPTURE_DIR", captures.root());
        Ok(Py {
            last_preview: None,
            interpreter: Interpreter::Ready(command),
            captures,
        })
    }

    pub fn run(&mut self, code: &str) -> Result<serde_json::Value> {
        Ok(self.run_observed(code)?.content)
    }

    pub(crate) fn run_observed(&mut self, code: &str) -> Result<Execution> {
        let length = u64::try_from(code.len())
            .map_err(|err| {
                failure(
                    "size a Python control frame",
                    err.to_string(),
                    "send a smaller Python tool call",
                )
            })?
            .to_le_bytes();
        let mut frame = Vec::with_capacity(length.len().saturating_add(code.len()));
        frame.extend_from_slice(&length);
        frame.extend_from_slice(code.as_bytes());
        let process = self.interpreter.start()?;
        process.write_frame(&frame)?;
        let frame = process.read_frame()?;
        let text = match frame.capture {
            frame::Capture::Text(text) => {
                self.captures.reclaim_inline()?;
                text
            }
            frame::Capture::File(identifier) => self.captures.observe(identifier)?,
        };
        let previews = if !frame.images.is_empty()
            && std::env::var_os("MEI_CAPTURE_CREATED").is_some_and(|value| value == "1")
        {
            frame
                .images
                .iter()
                .filter_map(|image| {
                    preview::render(&mut self.last_preview, image.media_type, &image.data)
                })
                .collect()
        } else {
            Vec::new()
        };
        Ok(Execution {
            content: frame::content(text, frame.images),
            failed: frame.failed,
            previews,
        })
    }

    pub fn close(&mut self) -> Result<()> {
        self.interpreter.close_within(CLOSE_GRACE)?;
        if let Err(err) = self.captures.complete() {
            eprintln!("{err}");
        }
        Ok(())
    }

    pub fn kill_and_wait(&mut self) -> Result<()> {
        let process = self.interpreter.terminate();
        let captures = self.captures.discard();
        match (process, captures) {
            (Ok(()), Ok(())) => Ok(()),
            (Err(err), Ok(())) | (Ok(()), Err(err)) => Err(err),
            (Err(process), Err(captures)) => Err(failure(
                "clean up a failed Python run",
                format!("{process}; {captures}"),
                "stop remaining processes and remove the named capture directory before retrying",
            )),
        }
    }
}

fn python_program() -> &'static str {
    if cfg!(windows) { "python" } else { "python3" }
}

impl Drop for Py {
    fn drop(&mut self) {
        if let Err(err) = self.kill_and_wait() {
            eprintln!("{err}");
        }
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

    fn text(value: serde_json::Value) -> String {
        value.as_str().unwrap().to_owned()
    }

    #[test]
    fn state_and_small_outputs_survive_calls() {
        let mut python = Py::spawn().unwrap();
        assert_eq!(python.run("x = 40").unwrap(), "");
        assert_eq!(python.run("40 + 2").unwrap(), "");
        assert!(
            text(python.run("raise ValueError('recoverable')").unwrap())
                .contains("ValueError: recoverable")
        );
        assert_eq!(
            text(python.run("print(x)").unwrap()).replace("\r\n", "\n"),
            "40\n"
        );
        assert_eq!(
            text(python.run("x += 2\nprint(x)").unwrap()).replace("\r\n", "\n"),
            "42\n"
        );
        assert!(text(python.run("raise SystemExit(3)").unwrap()).contains("SystemExit: 3"));
        assert_eq!(
            text(python.run("print(x)").unwrap()).replace("\r\n", "\n"),
            "42\n"
        );
        assert_eq!(python.run("pass").unwrap(), "");
        python.close().unwrap();
    }

    #[test]
    fn an_invalid_control_frame_is_fatal() {
        let mut python = Py::spawn().unwrap();
        let process = python.interpreter.start().unwrap();
        process
            .write_frame(b"\x01\x00\x00\x00\x00\x00\x00\x00\xff")
            .unwrap();
        assert!(process.read_frame().is_err());
        python.kill_and_wait().unwrap();
    }
}
