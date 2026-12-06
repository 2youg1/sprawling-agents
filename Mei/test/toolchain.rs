// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use mei::doctor::{Environment, Program, write_cache};
use serde_json::{Value, json};

fn executable(path: &Path, body: &str) {
    std::fs::write(path, format!("#!/bin/sh\n{body}")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "exercise the bundled release parser on fixed documents"
)]
fn release_lag_comes_from_the_published_dates() {
    let result = std::process::Command::new("python3")
        .args(["-I", "-c", r#"
from pathlib import Path
import sys

if sys.version_info < (3, 11):
    sys.exit(77)
module = {"__name__": "fixture"}
exec(Path(sys.argv[1]).read_text(), module)
bun = module["BUN_RELEASES"]
rust = module["RUST_CHANNELS"]
module["fetch"] = {
    bun + "/tags/bun-v1.3.8": b'{"draft":false,"prerelease":false,"tag_name":"bun-v1.3.8","published_at":"2024-01-01T00:00:00Z"}',
    bun + "/latest": b'{"draft":false,"prerelease":false,"tag_name":"bun-v1.4.0","published_at":"2024-12-31T00:00:00Z"}',
    rust + "1.60.0.toml": b'date = "2024-01-01"\n[pkg.rust]\nversion = "1.60.0 (older)"',
    rust + "stable.toml": b'date = "2024-12-30"\n[pkg.rust]\nversion = "1.100.0 (latest)"',
}.__getitem__
assert module["latest_and_lag"]("bun", "1.3.8") == {"version": "1.4.0", "lag_days": 365}
assert module["latest_and_lag"]("cargo", "1.60.0") == {"version": "1.100.0", "lag_days": 364}
"#])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/src/doctor/toolchain_upstream.py"))
        .output()
        .unwrap();
    if result.status.code() == Some(77) {
        eprintln!("release parser requires Python 3.11 or later for tomllib");
        return;
    }
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn optional_toolchain_checks_are_cached_and_repair_only_old_versions() {
    let directory = tempfile::tempdir().unwrap();
    let workspace = directory.path();
    let bin = workspace.join("bin");
    std::fs::create_dir(&bin).unwrap();
    let python = bin.join("fixture-python");
    executable(
        &python,
        r#"if [ "$1" != -I ]; then exec python3 "$@"; fi
printf '%s %s\n' "$4" "$5" >> "$MEI_TEST_CHECKS"
case "$4/$5" in
    bun/1.3.8) printf '%s\n' '{"version":"1.4.0","lag_days":364}' ;;
    bun/1.0.0) printf '%s\n' '{"version":"1.4.0","lag_days":365}' ;;
    cargo/1.60.0) printf '%s\n' '{"version":"1.100.0","lag_days":1300}' ;;
    *) exit 1 ;;
esac
"#,
    );
    executable(
        &bin.join("bun"),
        r#"case "$1" in
    --version) cat "$MEI_TEST_BUN_VERSION" ;;
    upgrade)
        [ "$2" = --stable ] || exit 1
        printf '#!/bin/sh\nprintf "1.4.0\\n"\n' > "$0" ;;
    *) exit 1 ;;
esac
"#,
    );
    executable(
        &bin.join("rustup"),
        r#"if [ "${0##*/}" = cargo ]; then
    case "$1" in
        +*) [ "$RUSTUP_HOME" = "$MEI_TEST_ORIGINAL_RUSTUP" ] || exit 1; printf 'cargo 1.62.0-nightly\n'; exit ;;
        nested) exec cargo +nightly --version ;;
    esac
    if [ -f rust-toolchain.toml ]; then printf 'cargo 1.61.0\n'; exit; fi
    printf 'cargo 1.60.0 (example)\n'; exit
fi
case "$1" in
    show)
        if [ -f rust-toolchain.toml ]; then printf 'nightly-x86_64-unknown-linux-gnu (overridden by rust-toolchain.toml)\n'; exit; fi
        if [ "$MEI_TEST_RUSTUP_MODE" = dated ]; then printf 'stable-2024-01-01-x86_64-unknown-linux-gnu (default)\n'; exit; fi
        printf 'stable-x86_64-unknown-linux-gnu (%s)\n' "${MEI_TEST_RUSTUP_MODE:-default}" ;;
    component)
        printf '%s\n' clippy-x86_64-unknown-linux-gnu rustfmt-x86_64-unknown-linux-gnu rust-src rust-std-x86_64-unknown-linux-gnu rust-std-wasm32-wasip1 ;;
    toolchain)
        [ "$2" = install ] && [ "$3" = 1.100.0-x86_64-unknown-linux-gnu ] || exit 1
        [ "$7" = --component ] && [ "$8" = clippy,rustfmt,rust-src ] && [ "$9" = --target ] && [ "${10}" = x86_64-unknown-linux-gnu,wasm32-wasip1 ] || exit 1
        out="$RUSTUP_HOME/toolchains/$3/bin"
        mkdir -p "$out"
        cat > "$out/cargo" <<'PRIVATE_CARGO'
#!/bin/sh
if [ "$1" = nested ]; then exec cargo +nightly --version; fi
printf 'cargo 1.100.0\n'
PRIVATE_CARGO
        chmod +x "$out/cargo" ;;
    which) printf '%s\n' "$RUSTUP_HOME/toolchains/$3/bin/cargo" ;;
    run)
        selected="$RUSTUP_HOME/toolchains/$2/bin/$3"
        shift 3
        exec "$selected" "$@" ;;
    *) exit 1 ;;
esac
"#,
    );
    std::fs::hard_link(bin.join("rustup"), bin.join("cargo")).unwrap();
    let pinned = workspace.join("pinned");
    std::fs::create_dir(&pinned).unwrap();
    std::fs::write(
        pinned.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"nightly\"\n",
    )
    .unwrap();
    let doctor = workspace.join("doctor");
    write_cache(
        &doctor,
        &Environment::new(
            Program::new("3.12.13", python.clone()),
            Program::new("0.12.3", python.clone()),
        ),
    )
    .unwrap();
    let template = workspace.join("MEI.md");
    std::fs::write(
        &template,
        "<toolchain>\nBun {{version:bun}}\nCargo {{version:cargo}}\n</toolchain>",
    )
    .unwrap();
    let version = workspace.join("bun-version");
    let checks = workspace.join("checks");
    let parent_path = std::env::var_os("PATH").unwrap();
    let path =
        std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&parent_path)))
            .unwrap();
    let run = |rustup_mode: &str, resume: Option<&Path>| {
        let (gateway, captured) = crate::support::serve(vec![
            json!({
                "stop_reason": "tool_use",
                "content": [{"type":"tool_use","name":"python","id":"versions",
                    "input":{"code":"import subprocess; print(*(subprocess.check_output([name, '--version'], text=True).strip() for name in ('bun', 'cargo'))); print(subprocess.check_output(['cargo', '--version'], text=True, cwd='pinned').strip()); print(subprocess.check_output(['cargo', '+nightly', '--version'], text=True).strip()); print(subprocess.check_output(['cargo', 'nested'], text=True).strip())"} }]
            }),
            json!({"stop_reason": "end_turn", "content": "ok"}),
        ]);
        let mut command = crate::support::command(&gateway, "Read the tools");
        command
            .current_dir(workspace)
            .env("MEI_DOCTOR_DIR", &doctor)
            .env("MEI_DOCTOR_TOOLCHAINS", "auto")
            .env("MEI_SYSTEM_PROMPT", &template)
            .env("MEI_TEST_CHECKS", &checks)
            .env("MEI_TEST_BUN_VERSION", &version)
            .env("MEI_TEST_RUSTUP_MODE", rustup_mode)
            .env("RUSTUP_HOME", workspace.join("original-rustup"))
            .env(
                "MEI_TEST_ORIGINAL_RUSTUP",
                workspace.join("original-rustup"),
            )
            .env_remove("RUSTUP_TOOLCHAIN")
            .env("PATH", &path);
        if let Some(resume) = resume {
            command.arg("--resume").arg(resume);
        }
        let result = command.output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        (captured.join().unwrap(), result.stderr)
    };
    let tool_versions = |records: &[Value]| {
        let messages = records[1]["messages"].as_array().unwrap();
        let result = &messages.last().unwrap()["content"][0]["content"];
        crate::support::tool_result_text(result).to_owned()
    };
    let assert_versions = |records: &[Value], bun: &str, cargo: &str| {
        assert_eq!(
            records[0]["system"],
            format!("<toolchain>\nBun {bun}\nCargo {cargo}\n</toolchain>")
        );
        let output = tool_versions(records);
        assert!(
            output.starts_with(&format!("{bun} cargo {cargo}")),
            "{output}"
        );
        assert!(
            output.contains("cargo 1.61.0\ncargo 1.62.0-nightly\ncargo 1.62.0-nightly"),
            "{output}"
        );
    };
    std::fs::write(&version, "1.3.8\n").unwrap();
    assert_versions(&run("default", None).0, "1.3.8", "1.100.0");
    assert_versions(&run("default", None).0, "1.3.8", "1.100.0");
    assert_versions(&run("dated", None).0, "1.3.8", "1.60.0");
    assert_eq!(
        std::fs::read_to_string(&checks).unwrap(),
        "bun 1.3.8\ncargo 1.60.0\n"
    );
    let copy = workspace.join("bin/cargo-copy");
    std::fs::copy(workspace.join("bin/rustup"), &copy).unwrap();
    std::fs::rename(copy, workspace.join("bin/cargo")).unwrap();
    std::fs::write(&version, "1.0.0\n").unwrap();
    let (records, managed_log) = run("default", None);
    assert_versions(&records, "1.4.0", "1.100.0");
    assert_versions(&run("workspace override", None).0, "1.4.0", "1.60.0");
    let alternate = workspace.join("alternate");
    std::fs::create_dir(&alternate).unwrap();
    executable(&alternate.join("uv"), "printf 'uv 0.12.3\\n'\n");
    executable(
        &alternate.join("cargo"),
        "exec fixture-cargo-runtime \"$@\"\n",
    );
    executable(
        &alternate.join("fixture-cargo-runtime"),
        "printf 'cargo 1.120.0\\n'\n",
    );
    executable(
        &alternate.join("widget"),
        "exec fixture-widget-runtime \"$@\"\n",
    );
    executable(
        &alternate.join("fixture-widget-runtime"),
        "printf '2.0.0\\n'\n",
    );
    let environment = |uv| {
        Environment::new(
            Program::new("3.12.13", python.clone()),
            Program::new("0.12.3", uv),
        )
    };
    write_cache(&doctor, &environment(alternate.join("uv"))).unwrap();
    std::fs::write(
        &template,
        "<toolchain>\nBun {{version:bun}}\nCargo {{version:cargo}}\nWidget {{version:widget}}\n</toolchain>",
    )
    .unwrap();
    let records = run("default", None).0;
    assert_eq!(
        records[0]["system"],
        "<toolchain>\nBun 1.4.0\nCargo 1.120.0\nWidget 2.0.0\n</toolchain>"
    );
    assert!(tool_versions(&records).starts_with("1.4.0 cargo 1.120.0"));
    write_cache(&doctor, &environment(python.clone())).unwrap();
    let log = workspace.join("session.jsonl");
    std::fs::write(&log, &managed_log).unwrap();
    let toolchain =
        doctor.join("toolchains/cargo/rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu");
    let legacy = toolchain.join("mei-cargo");
    let current = toolchain.join("mei-cargo-v2");
    if current.is_dir() {
        std::fs::rename(current, &legacy).unwrap();
    }
    let stale = legacy.join("cargo");
    if stale.is_file() {
        std::fs::remove_file(&stale).unwrap();
    }
    executable(&stale, "exit 1\n");
    std::fs::write(&template, "<toolchain>\nBun {{version:bun}}\n</toolchain>").unwrap();
    assert_versions(&run("default", Some(&log)).0, "1.4.0", "1.100.0");
    assert_eq!(
        std::fs::read_to_string(&stale).unwrap(),
        "#!/bin/sh\nexit 1\n"
    );
    let (records, unmanaged_log) = run("default", None);
    assert!(tool_versions(&records).starts_with("1.4.0 cargo 1.60.0"));
    std::fs::write(&log, unmanaged_log).unwrap();
    let resumed = run("default", Some(&log)).0;
    assert_eq!(records[0]["system"], resumed[0]["system"]);
    assert!(tool_versions(&resumed).starts_with("1.4.0 cargo 1.60.0"));
    assert_eq!(
        std::fs::read_to_string(&checks).unwrap(),
        "bun 1.3.8\ncargo 1.60.0\nbun 1.0.0\n"
    );
    assert_eq!(std::fs::read_to_string(&version).unwrap(), "1.0.0\n");
    let decision = doctor.join("toolchains/bun/environment.json");
    let mut expired: serde_json::Map<String, Value> =
        serde_json::from_slice(&std::fs::read(&decision).unwrap()).unwrap();
    expired.insert("expires_at".to_owned(), Value::from(0));
    std::fs::write(&decision, serde_json::to_vec(&expired).unwrap()).unwrap();
    assert!(tool_versions(&run("default", None).0).starts_with("1.4.0 cargo 1.60.0"));
    assert!(
        std::fs::read_to_string(&checks)
            .unwrap()
            .ends_with("bun 1.0.0\nbun 1.0.0\n")
    );
    std::fs::write(&version, "1.3.8\n").unwrap();
    assert!(tool_versions(&run("default", None).0).starts_with("1.3.8 cargo 1.60.0"));
    std::fs::write(&version, "1.5.0-canary.1\n").unwrap();
    std::fs::remove_file(workspace.join("bin/rustup")).unwrap();
    std::fs::write(&log, managed_log).unwrap();
    assert_versions(&run("default", Some(&log)).0, "1.4.0", "1.100.0");
}
