// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

use browser::survey::{Declared, Drawn, Overflow, Page, PaintSource, Sampled};

fn rules(found: &[Violation]) -> String {
    found
        .iter()
        .map(|v| format!("{} :: {}", v.rule, v.violation))
        .collect::<Vec<_>>()
        .join(" | ")
}

fn el(tag: &str, name: &str, at: [i64; 4], nesting: (i64, i64)) -> Drawn {
    let [left, top, width, height] = at;
    let (depth, parent) = nesting;
    Drawn {
        across: Overflow::Shows,
        down: Overflow::Shows,
        sampled: Sampled::Frame,
        first_mark: -1,
        underlined: false,
        fill: None,
        class: String::new(),
        text: None,
        tag: tag.to_owned(),
        role: "-".to_owned(),
        name: name.to_owned(),
        left,
        top,
        width,
        height,
        depth,
        parent,
    }
}

fn good() -> Vec<Drawn> {
    vec![
        el("NAV", "去处", [0, 0, 44, 1061], (3, -1)),
        el("MAIN", "页面", [44, 0, 1372, 1061], (3, -1)),
        el("H1", "画廊", [361, 16, 728, 27], (5, 1)),
        el("SECTION", "thinking", [361, 67, 728, 113], (5, 1)),
        el("SECTION", "calling", [361, 204, 728, 113], (5, 1)),
        el("SECTION", "waiting", [361, 341, 728, 113], (5, 1)),
        el("BUTTON", "/stop", [951, 138, 51, 29], (8, 3)),
    ]
}

const AT: &str = "at 1280px, dark in the colours it authored";

fn judge(drawn: Vec<Drawn>) -> Vec<Violation> {
    let mut out = Vec::new();
    every_control_is_announceable(&drawn, AT, &mut out);
    every_landmark_is_named(&drawn, AT, &mut out);
    one_first_heading(&drawn, AT, &mut out);
    no_key_is_underlined(&drawn, AT, &mut out);
    let page = Page {
        drawn,
        declared: Declared::of(Vec::new(), Vec::new(), Vec::new()),
        painted_by: PaintSource::ThePage,
    };
    for reading in survey::judge(&page).iter().filter(refusable) {
        out.push(violation(
            AT,
            &survey::rule(reading),
            survey::says(reading),
            &survey::remedy(reading),
        ));
    }
    out
}

#[test]
fn a_section_below_the_fold_of_a_scrolling_column_is_not_an_escape() {
    let mut drawn = good();
    if let Some(column) = drawn.get_mut(1) {
        column.down = Overflow::Scrolls;
    }
    drawn.push(el("SECTION", "below", [361, 1041, 728, 412], (5, 1)));
    let found = judge(drawn);
    assert!(
        found.iter().all(|v| !v.rule.contains("outside the box")),
        "{}",
        rules(&found)
    );
}

#[test]
fn survey_keeps_the_nearest_sampled_parent_without_visiting_every_sibling()
-> Result<(), Box<dyn std::error::Error>> {
    let Some(browser) = browser() else {
        return Ok(());
    };
    let bundle = tempfile::tempdir()?;
    let fixture = r#"<!doctype html>
<style>:root { color-scheme: dark; --spacing-sample: 4px; --color-sample: CanvasText; --text-sample: 14px }</style>
<main aria-label="root">
  <div><button>first</button></div>
  <section aria-label="branch"><div><button>nested</button></div></section>
  <div><div><div><button hidden>skipped</button><button>last</button></div></div></div>
</main>
<footer>outside</footer>
<script>
for (let i = 0; i < 512; i++) document.body.insertAdjacentHTML('beforeend', '<a>sibling</a>');
const limit = 2 * document.querySelectorAll('*').length;
const contains = Node.prototype.contains;
let probes = 0;
Node.prototype.contains = function (node) {
  if (++probes > limit) throw new Error('parent search exceeded two checks per element');
  return contains.call(this, node);
};
</script>"#;
    std::fs::write(bundle.path().join("index.html"), fixture)?;
    let opening = Opening {
        root: crate::root::this_checkout(),
        browser: &browser,
        bundle: bundle.path(),
        route: "sample",
    };
    let pass = Pass {
        width: 1280,
        lighting: pass::Lighting::Dark,
        colours: pass::Colours::AsAuthored,
    };
    let measured = engine::devtools::measure(&opening, None, &[&pass])?;
    let (_, page) = measured.first().ok_or("no page measured")?;
    let rows = &page.page.drawn;
    assert_eq!(rows.len(), 518);
    let first: Vec<_> = rows
        .iter()
        .take(7)
        .map(|row| (row.name.as_str(), row.parent, row.depth))
        .collect();
    assert_eq!(
        first,
        [
            ("root", -1, 2),
            ("first", 0, 4),
            ("branch", 0, 3),
            ("nested", 2, 5),
            ("last", 0, 6),
            ("outside", -1, 2),
            ("sibling", -1, 2),
        ]
    );
    Ok(())
}
