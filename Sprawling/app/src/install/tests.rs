// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#[cfg(target_os = "windows")]
use std::path::Path;

#[test]
fn displacing_an_external_copy_never_removes_the_running_binary() {
    let root = tempfile::tempdir().unwrap();
    let running = std::env::current_exe().unwrap();
    let target = root.path().join(super::installed_name());
    std::fs::write(&target, b"installed copy").unwrap();
    assert!(super::displace(root.path()).unwrap());
    assert!(!target.exists());
    assert!(running.exists());
    assert!(!super::displace(root.path()).unwrap());
}

#[cfg(target_os = "windows")]
const FIXTURE: &str = "SPRAWLING_INSTALL_REMOVAL_FIXTURE";

#[cfg(target_os = "windows")]
#[test]
fn windows_uninstall_removes_its_running_executable() {
    if let Some(dir) = std::env::var_os(FIXTURE) {
        let dir = Path::new(&dir);
        assert_eq!(
            std::env::current_exe().unwrap().canonicalize().unwrap(),
            dir.join(super::installed_name()).canonicalize().unwrap()
        );
        assert!(super::displace(dir).unwrap());
        return;
    }
    let root = tempfile::Builder::new()
        .prefix("uninstall fixture ")
        .tempdir()
        .unwrap();
    let dir = root.path().join("installed");
    let scratch = root.path().join("scratch");
    std::fs::create_dir(&dir).unwrap();
    std::fs::create_dir(&scratch).unwrap();
    let target = dir.join(super::installed_name());
    std::fs::copy(std::env::current_exe().unwrap(), &target).unwrap();
    run_removal_fixture(&target, &dir, &scratch);
    let names = |dir: &Path| {
        std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect::<Vec<_>>()
    };
    let mut left = names(&scratch);
    left.retain(|name| !name.ends_with(".__selfdelete__.exe"));
    assert_eq!((names(&dir), left), (Vec::new(), Vec::new()));
}

#[cfg(target_os = "windows")]
fn can_create_links(root: &Path) -> bool {
    let real = root.join("privilege-probe.txt");
    let link = root.join("privilege-probe.link");
    if std::fs::write(&real, "probe").is_err() {
        return false;
    }
    std::os::windows::fs::symlink_file(&real, &link).is_ok()
}

#[cfg(target_os = "windows")]
#[test]
fn windows_uninstall_removes_only_the_link_to_an_external_running_executable() {
    let root = tempfile::tempdir().unwrap();
    if !can_create_links(root.path()) {
        eprintln!("skipping: this account lacks the privilege to create links");
        return;
    }
    let archive = root.path().join("archive.exe");
    let dir = root.path().join("installed");
    let scratch = root.path().join("scratch");
    std::fs::create_dir(&dir).unwrap();
    std::fs::create_dir(&scratch).unwrap();
    std::fs::copy(std::env::current_exe().unwrap(), &archive).unwrap();
    let original = std::fs::read(&archive).unwrap();
    let target = dir.join(super::installed_name());
    std::os::windows::fs::symlink_file(&archive, &target).unwrap();
    assert!(std::fs::symlink_metadata(&target).unwrap().is_symlink());
    run_removal_fixture(&archive, &dir, &scratch);
    assert!(
        archive.is_file(),
        "the external running executable was removed"
    );
    assert_eq!(std::fs::read(&archive).unwrap(), original);
    assert_eq!(
        std::fs::symlink_metadata(&target).unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
    assert_eq!(std::fs::read_dir(&scratch).unwrap().count(), 0);
    assert!(!super::displace(&dir).unwrap());
}

#[cfg(target_os = "windows")]
#[test]
fn windows_uninstall_removes_a_dangling_file_link() {
    let root = tempfile::tempdir().unwrap();
    if !can_create_links(root.path()) {
        eprintln!("skipping: this account lacks the privilege to create links");
        return;
    }
    let missing = root.path().join("missing.exe");
    let dir = root.path().join("installed");
    std::fs::create_dir(&dir).unwrap();
    let target = dir.join(super::installed_name());
    std::os::windows::fs::symlink_file(&missing, &target).unwrap();
    assert!(std::fs::symlink_metadata(&target).unwrap().is_symlink());
    assert!(super::displace(&dir).unwrap());
    assert_eq!(
        std::fs::symlink_metadata(&target).unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
    assert!(!missing.exists());
    assert!(!super::displace(&dir).unwrap());
}

#[cfg(target_os = "windows")]
#[expect(clippy::disallowed_methods, reason = "test fixture (child D4)")]
fn run_removal_fixture(exe: &Path, dir: &Path, scratch: &Path) {
    let done = std::process::Command::new(exe)
        .args([
            "--exact",
            "install::tests::windows_uninstall_removes_its_running_executable",
            "--nocapture",
        ])
        .env(FIXTURE, dir)
        .env("TEMP", scratch)
        .env("TMP", scratch)
        .output()
        .unwrap();
    assert!(
        done.status.success(),
        "stdout: {}
stderr: {}",
        String::from_utf8_lossy(&done.stdout),
        String::from_utf8_lossy(&done.stderr)
    );
}
