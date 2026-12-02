// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::time::Duration;

use browser::survey::probe::SETTLE_MS;
use serde::Serialize;
use serde_json::json;

use super::case::{Attempt, LOGS, Took, released, removed, twice};
use super::pages::{Frame, Shot};
use crate::render::engine::launch::{self, AfterExit, Launch, Stderr, Tree};
use crate::render::engine::{devtools, preloads};
use crate::render::probe::PENDING;
use crate::report::XtaskError;
use crate::walk;

const SINK: &str = "sprawling-shots";

const MOST_FOLDS: usize = 512;

pub(super) const CASE_PATIENCE: Duration = Duration::from_secs(45);

const BUDGET_MS: u32 = 8000;
const POLL_MS: u32 = 100;

const TREE_PATIENCE: Duration = Duration::from_secs(2);

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(super) enum Source<'a> {
    Bundle {
        directory: &'a Path,
        document: String,
    },
    Origin {
        origin: &'a str,
    },
}

impl<'a> Source<'a> {
    pub(super) fn bundle(directory: &'a Path) -> Result<Self, XtaskError> {
        let body = walk::read_text(&directory.join("index.html"))?;
        let chunks = walk::files_with_ext(&directory.join("assets"), &["js"])?;
        let names = chunks
            .iter()
            .filter_map(|chunk| chunk.file_name().and_then(|name| name.to_str()));
        let document = instrument(&body, &preloads(&body, names));
        Ok(Self::Bundle {
            directory,
            document,
        })
    }
}

struct Exposure<'a> {
    frame: Frame,
    route: &'a str,
    fold: usize,
    theme: &'static str,
    picture: Option<&'a Path>,
}

pub(super) struct Camera<'a> {
    browser: &'a Path,
    profiles: PathBuf,
    launches: Cell<u32>,
    logs: PathBuf,

    strays: RefCell<Vec<String>>,
    source: Source<'a>,
}

impl<'a> Camera<'a> {
    pub(super) fn open(
        browser: &'a Path,
        work: &Path,
        source: Source<'a>,
    ) -> Result<Camera<'a>, XtaskError> {
        let profiles = std::env::temp_dir().join(format!("sprawling-shots-{}", std::process::id()));
        removed(&profiles)?;
        removed(&work.join("profile"))?;
        let logs = work.join(LOGS);
        removed(&logs)?;
        std::fs::create_dir_all(&logs).map_err(|source| XtaskError::Io {
            path: logs.display().to_string(),
            source,
        })?;
        Ok(Camera {
            browser,
            profiles,
            launches: Cell::new(0),
            logs,
            strays: RefCell::new(Vec::new()),
            source,
        })
    }

    pub(super) fn close(self) -> Vec<String> {
        let mut strays = self.strays.into_inner();
        if let Err(err) = released(&self.profiles) {
            strays.push(format!("the profiles were left behind: {err}"));
        }
        strays
    }

    pub(super) fn folds(
        &self,
        route: &str,
        frame: Frame,
    ) -> Result<(Vec<Vec<String>>, Took), XtaskError> {
        if let Source::Origin { .. } = self.source {
            return Ok((vec![Vec::new()], Took::First));
        }
        let case = format!("{}-{}-folds", route.replace('/', "-"), frame.width);
        let exposure = Exposure {
            frame,
            route,
            fold: 0,
            theme: "dark",
            picture: None,
        };
        let (reading, took) = twice(&case, |attempt| self.launch(&case, attempt, &exposure))?;
        Ok((folds_in(&reading), took))
    }

    pub(super) fn shoot(&self, shot: &Shot, picture: &Path) -> Result<Took, XtaskError> {
        let file = shot.file();
        let case = file.trim_end_matches(".png");
        let exposure = Exposure {
            frame: shot.frame,
            route: &shot.route,
            fold: shot.fold,
            theme: shot.lighting.name(),
            picture: Some(picture),
        };
        twice(case, |attempt| {
            self.launch(case, attempt, &exposure)?;
            if std::fs::metadata(picture).is_ok_and(|meta| meta.len() > 0) {
                Ok(())
            } else {
                Err(XtaskError::Cmd {
                    cmd: format!("cargo xtask shots, case {file}"),
                    msg: "the engine exited without writing the picture".to_owned(),
                })
            }
        })
        .map(|((), took)| took)
    }

    fn launch(
        &self,
        case: &str,
        attempt: Attempt,
        exposure: &Exposure<'_>,
    ) -> Result<String, XtaskError> {
        let launches = self.launches.get().saturating_add(1);
        self.launches.set(launches);
        let profile = self.profiles.join(launches.to_string());
        let log = self.logs.join(format!("{case}{}", attempt.log_suffix()));
        let command = format!("{} ({case})", self.browser.display());
        let input = json!({
            "browser": self.browser,
            "profile": profile,
            "diagnostics": "inherit",
            "source": self.source,
            "route": exposure.route,
            "fold": exposure.fold,
            "width": exposure.frame.width,
            "height": exposure.frame.height,
            "theme": exposure.theme,
            "budget": BUDGET_MS,
            "sink": SINK,
            "picture": exposure.picture,
        });
        let ran = devtools::command(devtools::Job::Shot, &profile, &input).and_then(|runner| {
            launch::run(
                runner,
                &Launch {
                    cmd: &command,
                    stderr: Stderr::KeptIn(&log),
                    patience: CASE_PATIENCE,
                    after_exit: AfterExit::AwaitTree(TREE_PATIENCE),
                },
            )
        });
        let mut strays = self.strays.borrow_mut();
        if let Ok(launch::Ran {
            tree: Tree::Stray(why),
            ..
        }) = &ran
        {
            strays.push(format!("{case}: {why}"));
        }
        let received = ran.and_then(|_| devtools::receipt(&profile, &command));
        if let Err(err) = released(&profile) {
            strays.push(format!("{case}: {err}"));
        }
        received
    }
}

fn instrument(body: &str, preloaded: &str) -> String {
    let body = match body.find("</head>") {
        Some(at) => {
            let (head, tail) = body.split_at(at);
            format!("{head}{preloaded}{tail}")
        }
        None => format!("{preloaded}{body}"),
    };
    match body.rfind("</body>") {
        Some(at) => {
            let (head, tail) = body.split_at(at);
            format!("{head}{}{tail}", script())
        }
        None => format!("{body}{}", script()),
    }
}

fn script() -> String {
    format!(
        r#"<pre id="{SINK}" hidden></pre>
<script>
(function () {{
  var fold = Number(new URLSearchParams(location.search).get('fold') || '0');
  var waited = {SETTLE_MS};
  function place() {{
    var main = document.querySelector('main');
    if (!main || document.querySelector('{PENDING}')) {{
      if (waited + {twice} < {BUDGET_MS}) {{
        waited += {POLL_MS};
        setTimeout(place, {POLL_MS});
      }}
      return;
    }}
    main.scrollTop = fold * main.clientHeight;
    hold(main, read);
  }}
  function read(main) {{
    var origin = main.getBoundingClientRect().top - main.scrollTop;
    var lines = [main.scrollHeight + ' ' + main.clientHeight];
    main.querySelectorAll('section[aria-label]').forEach(function (section) {{
      if (section.parentElement && section.parentElement.closest('section[aria-label]')) {{
        return;
      }}
      lines.push(Math.round(section.getBoundingClientRect().top - origin) + '\t' +
        section.getAttribute('aria-label'));
    }});
    document.getElementById('{SINK}').textContent = lines.join('\n');
  }}
  function hold(main, then) {{
    var loads = 0;
    var drawn = false;
    function load() {{
      if (drawn) {{ return; }}
      loads += 1;
      var image = new Image();
      image.onload = image.onerror = load;
      image.src = '/?hold=' + loads;
    }}
    function settle() {{
      if (waited + {twice} >= {BUDGET_MS}) {{ return; }}
      waited += {POLL_MS};
      setTimeout(function () {{
        then(main);
        settle();
      }}, {POLL_MS});
    }}
    var seen = new IntersectionObserver(function () {{
      seen.disconnect();
      requestAnimationFrame(function () {{
        requestAnimationFrame(function () {{
          drawn = true;
          then(main);
        }});
      }});
    }});
    seen.observe(main);
    load();
    settle();
  }}
  setTimeout(place, {SETTLE_MS});
}})();
</script>
"#,
        twice = POLL_MS.saturating_mul(2),
    )
}

fn folds_in(reading: &str) -> Vec<Vec<String>> {
    let mut lines = reading.lines();
    let measured = lines.next().and_then(|first| {
        let (height, visible) = first.split_once(' ')?;
        Some((
            height.parse::<usize>().ok()?,
            visible.parse::<usize>().ok()?,
        ))
    });
    let Some((height, visible)) = measured.filter(|(_, visible)| *visible > 0) else {
        return vec![Vec::new()];
    };
    let mut folds = vec![Vec::new(); height.div_ceil(visible).clamp(1, MOST_FOLDS)];
    for (top, label) in lines.filter_map(|line| line.split_once('\t')) {
        let fold = top
            .parse::<usize>()
            .ok()
            .and_then(|top| top.checked_div(visible));
        if let Some(states) = fold.and_then(|fold| folds.get_mut(fold)) {
            states.push(label.to_owned());
        }
    }
    folds
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test code")]
mod tests {
    use super::*;
    use crate::shots::pages::Lighting;

    const FRAME_LATE: &str = r#"<!doctype html>
<html><head></head><body>
<main style="display:block;height:400px;overflow:auto"><div id="view" style="height:2000px"></div></main>
<script>
setTimeout(function () {
  var view = document.getElementById('view');
  var seen = new IntersectionObserver(function () {
    seen.disconnect();
    requestAnimationFrame(function () {
      var state = document.createElement('section');
      state.setAttribute('aria-label', 'measured in view');
      view.appendChild(state);
    });
  });
  seen.observe(view);
}, SETTLE);
</script>
</body></html>
"#;

    const TIMER_LATE: &str = r#"<!doctype html>
<html><head></head><body>
<main style="display:block;height:400px;overflow:auto"><div id="view" style="height:2000px"></div></main>
<script>
setTimeout(function () {
  var state = document.createElement('section');
  state.setAttribute('aria-label', 'written late');
  document.getElementById('view').appendChild(state);
}, LATE);
</script>
</body></html>
"#;

    const LATE_MS: u32 = 3000;

    #[test]
    fn the_reading_carries_a_state_written_late_in_the_budget() {
        reads_the_state(
            TIMER_LATE.replace("LATE", &LATE_MS.to_string()),
            "written late",
        );
    }

    #[test]
    #[ignore = "a hosted runner's engine draws no frame in a dump run; `just shots-frames` runs this on a machine whose engine draws"]
    fn a_frame_after_the_scroll_writes_a_state_the_reading_carries() {
        reads_the_state(
            FRAME_LATE.replace("SETTLE", &SETTLE_MS.to_string()),
            "measured in view",
        );
    }

    fn reads_the_state(page: String, wanted: &str) {
        let Some(browser) = crate::render::engine::browser() else {
            return;
        };
        let dir = tempfile::tempdir().unwrap();
        let bundle = dir.path().join("bundle");
        std::fs::create_dir_all(bundle.join("assets")).unwrap();
        std::fs::write(bundle.join("index.html"), page).unwrap();
        let camera = Camera::open(
            &browser,
            &dir.path().join("work"),
            Source::bundle(&bundle).unwrap(),
        )
        .unwrap();
        let frame = Frame {
            width: 800,
            height: 600,
        };
        let (folds, _) = camera.folds("fixture", frame).unwrap();
        assert!(
            folds.iter().flatten().any(|state| state == wanted),
            "{wanted} is not in {folds:?}"
        );
        let picture = dir.path().join("fixture.png");
        let shot = Shot {
            route: "fixture".to_owned(),
            fold: 0,
            folds: folds.len(),
            frame,
            lighting: Lighting::Dark,
            states: Vec::new(),
        };
        camera.shoot(&shot, &picture).unwrap();
        let _strays = camera.close();
        let png = std::fs::read(&picture).unwrap();
        assert_eq!(png.get(..8), Some(b"\x89PNG\r\n\x1a\n".as_slice()));
        assert_eq!(png.get(16..20), Some(800u32.to_be_bytes().as_slice()));
        assert_eq!(png.get(20..24), Some(600u32.to_be_bytes().as_slice()));
        assert_eq!(std::fs::read_dir(&bundle).unwrap().count(), 2);
    }
}
