// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::PathBuf;

use super::super::graph::Reuse;
use super::*;

const ACTION_INPUTS: &[Input] = &[Input::only("src", &["rs"])];

fn fixture(label: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("xtask-ci-content-{label}-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src")).unwrap();
    root
}

fn action() -> Action {
    Action {
        id: "unit",
        operation: Operation::Gate("header"),
        inputs: ACTION_INPUTS,
        needs: &[],
        reuse: Reuse::SuccessOnly,
        required: true,
    }
}

fn environment() -> Environment {
    Environment {
        os: "test-os".to_owned(),
        arch: "test-arch".to_owned(),
        verifier: Some("test-verifier".to_owned()),
    }
}

fn identity<'a>(
    dependencies: &'a BTreeMap<String, Key>,
    environment: &'a Environment,
) -> Identity<'a> {
    Identity {
        base: &[],
        dependencies,
        environment,
        variables: empty_variables(),
        files: None,
    }
}

fn empty_variables() -> &'static BTreeMap<String, String> {
    static VARIABLES: BTreeMap<String, String> = BTreeMap::new();
    &VARIABLES
}

#[test]
fn a_missing_declared_input_is_refused() {
    let root = fixture("missing");
    let verdict = key(
        &root,
        &action(),
        &identity(&BTreeMap::new(), &environment()),
    );
    std::fs::remove_dir_all(root).unwrap();
    assert!(verdict.is_err());
}

#[cfg(target_os = "linux")]
const EXECUTABLE_BUSY_RETRIES: usize = 50;

#[cfg(target_os = "linux")]
#[expect(
    clippy::disallowed_methods,
    reason = "test fixture re-executes its own verifier image (child D4)"
)]
fn execute_copy(
    executable: &std::path::Path,
    env: &str,
    test: &str,
) -> std::io::Result<std::process::Output> {
    let mut attempts = 0;
    loop {
        let result = std::process::Command::new(executable)
            .args(["--exact", test, "--nocapture"])
            .env(env, "1")
            .output();
        match result {
            Err(error)
                if error.kind() == std::io::ErrorKind::ExecutableFileBusy
                    && attempts < EXECUTABLE_BUSY_RETRIES =>
            {
                attempts = attempts.saturating_add(1);
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            other => return other,
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_replaced_executable_path_does_not_replace_the_loaded_identity() {
    const CHILD: &str = "XTASK_CI_IMAGE_REPLACEMENT_TEST";
    if std::env::var_os(CHILD).is_some() {
        let before = Environment::current();
        assert!(before.verifier.is_some());
        let executable = std::env::current_exe().unwrap();
        std::fs::rename(&executable, executable.with_extension("running")).unwrap();
        std::fs::write(&executable, b"replacement path bytes").unwrap();
        std::fs::remove_file(executable.with_extension("running")).unwrap();
        assert_eq!(Environment::current(), before);
        assert_ne!(
            before.verifier.unwrap(),
            blake3::hash(&std::fs::read(executable).unwrap())
                .to_hex()
                .to_string()
        );
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let executable = dir.path().join("verifier");
    std::fs::copy(std::env::current_exe().unwrap(), &executable).unwrap();
    let output = execute_copy(
        &executable,
        CHILD,
        "ci::content::tests::a_replaced_executable_path_does_not_replace_the_loaded_identity",
    )
    .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    dir.close().unwrap();
}
