// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;
use std::process::Command;

use browser::survey::probe::{Read, SETTLE_MS, body};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use super::super::pass::{HEIGHT, Pass};
use super::super::probe::PENDING;
use super::{Measured, Opening, PATIENCE, launch, read_measured};
use crate::report::XtaskError;

const COMMAND: &str = "cargo xtask render";

#[derive(Deserialize)]
#[serde(untagged)]
enum Receipt<T> {
    Measured { result: T },
    Failed { error: String },
}

#[derive(Deserialize)]
struct Measurements {
    results: Vec<Read>,
}

pub(crate) enum Job {
    Render,
    Shot,
}

#[expect(clippy::disallowed_methods, reason = "developer tool (child D4)")]
pub(crate) fn command(job: Job, profile: &Path, input: &Value) -> Result<Command, XtaskError> {
    let script = match job {
        Job::Render => concat!(
            include_str!("chromium.mjs"),
            include_str!("bundle.mjs"),
            include_str!("devtools.mjs")
        ),
        Job::Shot => concat!(
            include_str!("chromium.mjs"),
            include_str!("bundle.mjs"),
            include_str!("../../shots/camera.mjs")
        ),
    };
    let request = profile.join("browser-request.json");
    std::fs::create_dir_all(profile)
        .and_then(|()| std::fs::write(&request, input.to_string()))
        .map_err(|source| XtaskError::Io {
            path: request.display().to_string(),
            source,
        })?;
    let mut runner = Command::new("bun");
    runner.args(["--eval", script, "--"]).arg(&request);
    Ok(runner)
}

pub(crate) fn receipt<T: DeserializeOwned>(profile: &Path, command: &str) -> Result<T, XtaskError> {
    let file = profile.join("browser-receipt.json");
    let bytes = std::fs::read(&file).map_err(|error| XtaskError::Cmd {
        cmd: command.to_owned(),
        msg: format!(
            "Chromium's Bun driver returned no receipt at {}: {error}",
            file.display()
        ),
    })?;
    read_receipt(&bytes, command)
}

fn read_receipt<T: DeserializeOwned>(bytes: &[u8], command: &str) -> Result<T, XtaskError> {
    let failed = |msg| XtaskError::Cmd {
        cmd: command.to_owned(),
        msg,
    };
    let receipt: Receipt<T> = serde_json::from_slice(bytes).map_err(|error| {
        failed(format!(
            "Chromium's Bun driver returned an unreadable receipt: {error}"
        ))
    })?;
    match receipt {
        Receipt::Measured { result } => Ok(result),
        Receipt::Failed { error } => Err(failed(error)),
    }
}

fn problem(message: impl Into<String>) -> XtaskError {
    XtaskError::Cmd {
        cmd: COMMAND.to_owned(),
        msg: message.into(),
    }
}

pub(in crate::render) fn measure<'p>(
    opening: &Opening<'_>,
    entry: Option<&Path>,
    passes: &[&'p Pass],
) -> Result<Vec<(&'p Pass, Measured)>, XtaskError> {
    let profile = tempfile::tempdir().map_err(|error| problem(error.to_string()))?;
    let defer = match entry {
        Some(_) => guide_phrases(opening.root)?,
        None => Vec::new(),
    };
    let requested: Vec<_> = passes
        .iter()
        .map(|pass| {
            json!({
                "width": pass.width,
                "forced": pass.draws_forced_colours(),
                "theme": pass.theme(),
                "probe": body(None),
            })
        })
        .collect();
    let input = json!({
        "browser": opening.browser,
        "entry": entry,
        "bundle": opening.bundle,
        "diagnostics": "ignore",
        "profile": profile.path(),
        "route": opening.route,
        "height": HEIGHT,
        "passes": requested,
        "defer": defer,
        "pending": PENDING,
        "settle": SETTLE_MS,
    });
    let mut runner = command(Job::Render, profile.path(), &input)?;
    runner.current_dir(opening.root);
    let ran = launch::run(
        runner,
        &launch::Launch {
            cmd: COMMAND,
            stderr: launch::Stderr::Discarded,
            patience: PATIENCE,
            after_exit: launch::AfterExit::Drain,
        },
    )?;
    let Measurements { results: snapshots } = read_receipt(&ran.stdout, COMMAND)?;
    if snapshots.len() != passes.len() {
        return Err(problem(
            "the browser did not report every requested condition",
        ));
    }
    passes
        .iter()
        .copied()
        .zip(snapshots)
        .map(|(pass, read)| Ok((pass, read_measured(read, pass, COMMAND)?)))
        .collect()
}

fn guide_phrases(root: &Path) -> Result<Vec<String>, XtaskError> {
    let spoken = crate::walk::read_text(&root.join("RefRain/src/lang.json"))?;
    let phrases: serde_json::Value =
        serde_json::from_str(&spoken).map_err(|error| problem(error.to_string()))?;
    Ok(phrases
        .get("guide_put_off_rest")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(|| problem("the guide defer action has no phrase table entry"))?
        .values()
        .filter_map(serde_json::Value::as_str)
        .map(str::to_owned)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::super::super::pass::wanted;
    use super::super::browser;
    use super::*;

    const FRAME_VIEW: &str = r#"<!doctype html>
<html lang="en">
<style>
:root { color-scheme: light; --color-test: #fff; }
:root[data-theme=dark] { color-scheme: dark; }
body { margin: 0; }
main { width: 160px; }
h1 { animation: enter 1800ms steps(1, end); }
@keyframes enter { from { transform: translateX(32px); } to { transform: none; } }
.pulse { animation: pulse 500ms infinite alternate; }
@keyframes pulse { from { opacity: .8; } to { opacity: 1; } }
.bad { width: 220px; }
</style>
<main aria-label="Render fixture">
  <div data-pending></div>
  <button class="bad pulse">Overflows at rest</button>
</main>
<script type="module" src="./assets/view.js"></script>
</html>"#;

    const FRAME_SCRIPT: &str = r#"
const font = await fetch("/fonts/local.txt");
if (font.status !== 200 || (await font.text()) !== "built font marker")
  throw new Error("the built file was not served");
for (const path of ["/outside.txt", "/assets/sibling-link.txt"]) {
  if ((await fetch(path)).status !== 404) throw new Error("a file outside the bundle was served");
}
let remaining = 60;
function nextFrame() {
  remaining -= 1;
  if (remaining > 0) requestAnimationFrame(nextFrame);
  else {
    document.documentElement.dataset.theme = matchMedia('(prefers-color-scheme: light)').matches
      ? 'light'
      : 'dark';
    const heading = document.createElement("h1");
    heading.textContent = "Browser frame ready";
    document.querySelector("[data-pending]").replaceWith(heading);
  }
}
requestAnimationFrame(nextFrame);
"#;

    #[test]
    fn a_late_view_is_measured_at_rest_and_still_refuses_real_overflow() -> Result<(), XtaskError> {
        let Some(browser) = browser() else {
            return Ok(());
        };
        let fixture = tempfile::tempdir().map_err(|error| problem(error.to_string()))?;
        let bundle = fixture.path().join("bundle");
        write_fixture(fixture.path(), &bundle).map_err(|error| problem(error.to_string()))?;
        let opening = Opening {
            root: fixture.path(),
            browser: &browser,
            bundle: &bundle,
            route: "fixture",
        };
        let passes = wanted()?;
        let pass = passes.first().ok_or_else(|| problem("no fixture pass"))?;
        let measured = measure(&opening, None, std::slice::from_ref(pass))?;
        let [(_, result)] = measured.as_slice() else {
            return Err(problem("fixture has no measurement"));
        };
        assert!(pass.disagrees(&result.reported).is_none());
        assert!(
            result
                .page
                .drawn
                .iter()
                .any(|node| { node.name == "Browser frame ready" && node.left == 0 })
        );
        assert!(browser::survey::judge(&result.page).iter().any(|reading| {
            reading.at.name == "Overflows at rest"
                && matches!(reading.finding, browser::survey::Finding::Escapes { .. })
                && reading.standing() == browser::survey::Standing::Refused
        }));
        Ok(())
    }

    fn write_fixture(root: &Path, bundle: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(bundle.join("assets"))?;
        std::fs::create_dir_all(bundle.join("fonts"))?;
        std::fs::write(bundle.join("index.html"), FRAME_VIEW)?;
        std::fs::write(bundle.join("assets/view.js"), FRAME_SCRIPT)?;
        std::fs::write(bundle.join("fonts/local.txt"), "built font marker")?;
        let outside = root.join("outside.txt");
        std::fs::write(&outside, "private fixture marker")?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(outside, bundle.join("assets/sibling-link.txt"))?;
        Ok(())
    }
}
