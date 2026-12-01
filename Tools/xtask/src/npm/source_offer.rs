// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use crate::report::XtaskError;

const SOURCE_HEADING: &str = "Distributed under EPL-2.0. Corresponding source code:\n";

pub(super) fn published(root: &Path, heading: &str) -> Result<bool, XtaskError> {
    let file = crate::bundle::dist(root)?.join("THIRD-PARTY-NOTICES.txt");
    if !file.is_file() {
        return Ok(false);
    }
    Ok(includes(&crate::walk::read_text(&file)?, heading))
}

pub(super) fn includes(notices: &str, heading: &str) -> bool {
    let mut paragraphs = notices.split("\n\n");
    if !paragraphs.by_ref().any(|paragraph| paragraph == heading) {
        return false;
    }
    let Some(urls) = paragraphs
        .next()
        .and_then(|body| body.strip_prefix(SOURCE_HEADING))
    else {
        return false;
    };
    let licence_heading = paragraphs.next().and_then(|text| text.lines().next());
    !urls.is_empty()
        && urls.lines().all(pinned_github_source)
        && licence_heading.is_some_and(|line| {
            line.to_ascii_lowercase().contains("eclipse public license") && line.contains("2.0")
        })
}

fn pinned_github_source(url: &str) -> bool {
    let Some(path) = url.strip_prefix("https://github.com/") else {
        return false;
    };
    let segments: Vec<_> = path.split('/').collect();
    let [owner, repo, "tree", revision] = segments.as_slice() else {
        return false;
    };
    [owner, repo].into_iter().all(|segment| {
        !segment.is_empty()
            && *segment != "."
            && *segment != ".."
            && segment
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
    }) && revision.len() == 40
        && revision.bytes().all(|byte| byte.is_ascii_hexdigit())
}
