// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::ci::content::Key;

const FIXTURE: &str = "XTASK_FMT_FIXTURE_ROOT";
const BAD: &str = "const value=1\n";
const GOOD: &str = "const value = 1;\n";

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "isolated formatter fixture (child D4)"
)]
fn fmt_snapshot_uses_its_own_ignore_rules() {
    if let Some(root) = std::env::var_os(FIXTURE) {
        checks_captured_formats(Path::new(&root));
        return;
    }
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path();
    crate::ci::baseline::git(root, &["init", "--quiet", "--template="]).unwrap();
    std::fs::write(root.join(".gitignore"), "scratch/\n").unwrap();
    let scratch = root.join("scratch");
    std::fs::create_dir(&scratch).unwrap();
    let ambient = root.join("ambient-git");
    std::fs::create_dir(&ambient).unwrap();
    let status = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "ci::execute::fmt_tests::fmt_snapshot_uses_its_own_ignore_rules",
            "--nocapture",
        ])
        .env(FIXTURE, root)
        .env("TMPDIR", &scratch)
        .env("TEMP", &scratch)
        .env("TMP", &scratch)
        .env("GIT_COMMON_DIR", &ambient)
        .status()
        .unwrap();
    assert!(status.success(), "formatter fixture failed: {status}");
    assert_eq!(std::fs::read_dir(ambient).unwrap().count(), 0);
}

fn checks_captured_formats(parent: &Path) {
    let source = parent.join("source");
    std::fs::create_dir(&source).unwrap();
    std::fs::write(source.join("justfile"), "fmt-check:\n    bun fmt --check\n").unwrap();
    std::fs::write(source.join(".gitignore"), "ignored.mjs\n").unwrap();
    std::fs::write(source.join("ignored.mjs"), BAD).unwrap();
    let checked = source.join("checked.mjs");
    let action = crate::ci::suite::ACTIONS
        .iter()
        .find(|action| action.id == "fmt")
        .unwrap();
    let prepared = PreparedAction {
        action,
        key: Key::named("fmt-fixture".to_owned()),
        variables: BTreeMap::new(),
        files: None,
    };
    for (text, expected) in [(BAD, Outcome::Refused), (GOOD, Outcome::Green)] {
        std::fs::write(&checked, text).unwrap();
        let view = Snapshot::capture(&source).unwrap();
        assert_eq!(
            isolated_process(&view, &prepared, &parent.join("logs")).unwrap(),
            expected
        );
        view.close().unwrap();
    }
    assert_eq!(std::fs::read_to_string(checked).unwrap(), GOOD);
    assert_eq!(
        std::fs::read_to_string(source.join("ignored.mjs")).unwrap(),
        BAD
    );
}
