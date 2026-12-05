// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]

use std::time::Duration;

use super::*;

const NOW: u64 = 1_780_000_000;

fn program(root: &Path, name: &str, version: &str) -> Program {
    Program::new(version, root.join(name))
}

fn environment(root: &Path, python: &str, uv: &str) -> Environment {
    Environment::new(program(root, "python", python), program(root, "uv", uv))
}

fn observed(root: &Path) -> Observed {
    let environment = environment(root, "3.12.13", "0.12.3");
    Observed {
        python: Some(environment.python),
        uv: Some(environment.uv),
    }
}

fn observed_environment(root: &Path) -> Environment {
    let observed = observed(root);
    Environment::new(observed.python.unwrap(), observed.uv.unwrap())
}

fn check(
    root: PathBuf,
    probe: impl FnMut(&Paths) -> Result<Observed>,
    repair: impl FnMut(Repair, &Paths, Observed) -> Result<Environment>,
) -> Result<Environment> {
    ensure_with(Request::new(root, "current", NOW), probe, repair)
}

fn writable(environment: &Environment) {
    std::fs::write(&environment.python.executable, []).unwrap();
    std::fs::write(&environment.uv.executable, []).unwrap();
}

#[cfg(unix)]
#[expect(clippy::disallowed_methods, reason = "compile a standalone uv fixture")]
fn compile_uv_fixture(directory: &Path) {
    std::fs::create_dir_all(directory).unwrap();
    let source = directory.join("fixture.rs");
    std::fs::write(&source, "fn main() { println!(\"uv 0.12.3\"); }").unwrap();
    let executable = directory.join(uv_program());
    let status = Command::new("rustc")
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn concurrent_first_starts_share_one_probe_and_cache() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    writable(&observed_environment(root));
    let probes = std::sync::atomic::AtomicUsize::new(0);
    let barrier = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        for _ in 0..2 {
            let probes = &probes;
            let barrier = &barrier;
            scope.spawn(move || {
                barrier.wait();
                check(
                    root.to_path_buf(),
                    |_| {
                        probes.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        std::thread::sleep(Duration::from_millis(100));
                        Ok(observed(root))
                    },
                    |_, _, _| panic!("no install needed"),
                )
                .unwrap();
            });
        }
    });
    assert_eq!(probes.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[cfg(unix)]
#[test]
fn a_python_probe_permission_error_is_not_missing_python() {
    use std::os::unix::fs::PermissionsExt as _;
    let directory = tempfile::tempdir().unwrap();
    let program = directory.path().join("python");
    std::fs::write(&program, []).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(probe_python(program.as_os_str()).is_err());
}

#[test]
fn the_lean_environment_vectors_replay() {
    for vector in include_str!("doctor_vectors.txt").lines() {
        let vector = vector.trim();
        if vector.is_empty() || vector.starts_with('#') {
            continue;
        }
        let mut fields = vector.split_whitespace();
        let python = match fields.next() {
            Some("none") => {
                fields.next();
                fields.next();
                None
            }
            Some("python") => {
                let major = fields.next().unwrap();
                let minor = fields.next().unwrap();
                Some(program(
                    Path::new("."),
                    "python3",
                    &format!("{major}.{minor}.0"),
                ))
            }
            other => panic!("unexpected python field {other:?}: {vector}"),
        };
        let now = fields.next().unwrap().parse::<u64>().unwrap();
        let uv = match fields.next() {
            Some("none") => None,
            Some("uv") => Some(program(Path::new("."), "uv", "0.0.0")),
            other => panic!("unexpected uv field {other:?}: {vector}"),
        };
        let expected = match fields.next() {
            Some("none") => None,
            Some("uv") => Some(Repair::Uv),
            Some("python") => Some(Repair::Python),
            other => panic!("unexpected repair {other:?}: {vector}"),
        };
        assert_eq!(fields.next(), None, "trailing fields: {vector}");
        let actual = plan(&Observed { python, uv }, now);
        assert_eq!(actual, expected, "{vector}");
    }
}

#[cfg(unix)]
#[test]
fn cache_paths_preserve_non_unicode_unix_bytes() {
    use std::os::unix::ffi::OsStringExt as _;
    let path = PathBuf::from(OsString::from_vec(vec![b'p', 0xff]));
    assert_eq!(cache::decode_path(&cache::encode_path(&path)), Some(path));
}

#[cfg(windows)]
#[test]
fn cache_paths_preserve_windows_unicode() {
    let path = PathBuf::from("C:\\工作区\\python.exe");
    assert_eq!(cache::decode_path(&cache::encode_path(&path)), Some(path));
}

#[path = "doctor_tests/tests.rs"]
mod review;
