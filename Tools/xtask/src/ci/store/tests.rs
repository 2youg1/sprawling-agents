// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn key() -> Key {
    Key::named("same-content".to_owned())
}

#[test]
fn local_round_trip_and_corruption_fail_closed() {
    let root = std::env::temp_dir().join(format!("xtask-ci-store-{}", std::process::id()));
    let store = Store::local(root.clone());
    let environment = Environment {
        os: "test".to_owned(),
        arch: "test".to_owned(),
        verifier: Some("test-verifier".to_owned()),
    };
    store.save_green("gate", &key(), &environment).unwrap();
    assert!(
        store
            .restore("gate", &key(), &environment, Reuse::SuccessOnly)
            .unwrap()
            .is_some()
    );
    assert!(
        store
            .restore(
                "gate",
                &Key::named("other".to_owned()),
                &environment,
                Reuse::SuccessOnly
            )
            .unwrap()
            .is_none()
    );
    let record = root.join(local_entry("gate", &key()));
    std::fs::write(&record, "not json").unwrap();
    assert!(
        store
            .restore("gate", &key(), &environment, Reuse::SuccessOnly)
            .unwrap()
            .is_none()
    );
    store.save_green("gate", &key(), &environment).unwrap();
    assert!(
        store
            .restore("gate", &key(), &environment, Reuse::SuccessOnly)
            .unwrap()
            .is_some(),
        "publishing over a corrupted entry must heal it"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_remote_adapter_round_trip_preserves_each_content_generation() {
    let root = std::env::temp_dir().join(format!("xtask-ci-remote-store-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let adapter = root.join("adapter.ts");
    let store = serde_json::to_string(&root.join("objects")).unwrap();
    std::fs::write(
        &adapter,
        format!(
            r#"import {{ join }} from "node:path";
const [operation, key, directory] = process.argv.slice(2);
const object = join({store}, `${{key}}.json`);
if (operation === "save") {{
  await Bun.write(object, await Bun.file(join(directory, "verdict.json")).text());
}} else if (await Bun.file(object).exists()) {{
  await Bun.write(join(directory, "verdict.json"), await Bun.file(object).text());
  console.log("hit");
}} else {{
  console.log("miss");
}}
"#
        ),
    )
    .unwrap();
    std::fs::create_dir_all(root.join("objects")).unwrap();
    let store = Store::Remote(RemoteStore {
        adapter,
        work: root.join("work"),
    });
    let environment = Environment {
        os: "test".to_owned(),
        arch: "test".to_owned(),
        verifier: Some("test-verifier".to_owned()),
    };
    for key in [key(), Key::named("next-generation".to_owned())] {
        store.save_green("gate", &key, &environment).unwrap();
        assert!(
            store
                .restore("gate", &key, &environment, Reuse::SuccessOnly)
                .unwrap()
                .is_some()
        );
    }
    std::fs::remove_dir_all(root).unwrap();
}
