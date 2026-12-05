// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::ci::content::Key;
use crate::ci::graph::Action;

#[test]
fn scoped_gates_execute_owned_changed_files_without_unrelated_debt() {
    static LENGTH: Action = Action {
        id: "length",
        operation: Operation::ScopedGate("length"),
        inputs: &[],
        needs: &[],
        reuse: Reuse::Never,
        required: true,
    };
    static COMMENTS: Action = Action {
        id: "comments",
        operation: Operation::ScopedGate("comments"),
        inputs: &[],
        needs: &[],
        reuse: Reuse::Never,
        required: true,
    };
    static UNSAFE: Action = Action {
        id: "unsafe",
        operation: Operation::ScopedGate("unsafe"),
        inputs: &[],
        needs: &[],
        reuse: Reuse::Never,
        required: true,
    };
    for action in [&LENGTH, &COMMENTS, &UNSAFE] {
        let root = crate::root::fixture::relocated(&format!("ci-scoped-{}", action.id));
        crate::root::fixture::write(
            &root,
            crate::budget::REGISTER,
            "[function_length]\nbudget_lines = 200\n[argument_count]\nbudget_arguments = 4\n",
        );
        let (legacy_debt, later_bad_input) = if action.id == "unsafe" {
            (
                "pub fn legacy() { unsafe {} }\n".to_owned(),
                "pub fn changed() { unsafe {} }\n".to_owned(),
            )
        } else {
            (
                "// existing debt\n".repeat(501),
                "// later bad input\n".repeat(501),
            )
        };
        crate::root::fixture::write(&root, "tools/k/src/legacy.rs", &legacy_debt);
        crate::root::fixture::write(&root, "tools/k/src/changed.rs", "pub fn clear() {}\n");
        let view = Snapshot::capture(&root).unwrap();
        crate::root::fixture::write(&root, "tools/k/src/changed.rs", &later_bad_input);
        let mut prepared = PreparedAction {
            action,
            key: Key::named("scoped-fixture".to_owned()),
            variables: BTreeMap::new(),
            files: Some(crate::source::Scope::new(&["tools/k/src/changed.rs".to_owned()]).unwrap()),
        };
        let log = root.join("target/scoped.log");
        assert_eq!(
            isolated_process(&view, &prepared, &log).unwrap(),
            Outcome::Green,
            "the real scoped gate must check captured clean input, excluding unrelated legacy debt"
        );
        prepared.files = Some(crate::source::Scope::new(&[]).unwrap());
        assert_eq!(
            isolated_process(&view, &prepared, &log).unwrap(),
            Outcome::Green
        );
        prepared.files =
            Some(crate::source::Scope::new(&["tools/k/src/legacy.rs".to_owned()]).unwrap());
        assert_eq!(
            isolated_process(&view, &prepared, &log).unwrap(),
            Outcome::Refused
        );
        prepared.files = None;
        assert_eq!(
            isolated_process(&view, &prepared, &log).unwrap(),
            Outcome::Refused
        );
        let later = Snapshot::capture(&root).unwrap();
        prepared.files =
            Some(crate::source::Scope::new(&["tools/k/src/changed.rs".to_owned()]).unwrap());
        assert_eq!(
            isolated_process(&later, &prepared, &log).unwrap(),
            Outcome::Refused
        );
        later.close().unwrap();
        view.close().unwrap();
        std::fs::remove_dir_all(root).unwrap();
    }
}
