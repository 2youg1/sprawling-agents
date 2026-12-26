// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn render_is_deterministic_and_sorted() {
    let mut catalog = Catalog::new();
    catalog.file(&meta("zeta")).unwrap();
    catalog.file(&meta("alpha")).unwrap();
    catalog.file(&meta("zulu_mail")).unwrap();
    catalog.file(&meta("apps_mail")).unwrap();
    catalog.admit_skill(skill("review")).unwrap();
    catalog.set_mode(Mode::Work);
    let text = catalog.render();
    let block = dormant_block(&text);
    let apps = block.find("- apps (1):").unwrap();
    let sprawling = block.find("- sprawling (2):").unwrap();
    let zulu = block.find("- zulu (1):").unwrap();
    let review = block.find("- skill review:").unwrap();
    assert!(
        apps < sprawling && sprawling < zulu,
        "namespaces by name, a server's beside the city's own: {block}"
    );
    assert!(zulu < review, "namespaces, then skills");
    assert!(text.contains("- mode:work:"));
    assert_eq!(text, catalog.render(), "same content, same bytes");
    assert!(text.contains("- dev: when the work is to change"));
    assert!(!text.contains("held-out evidence"), "the detail is fetched");
    let Some(Expansion::Said { text: detail }) = catalog.expand("dev") else {
        panic!("the developer entry expands");
    };
    assert!(detail.contains("`Spec.lean`"));
    assert!(detail.contains("`spec/`"));
    assert!(!detail.contains("-SPEC.md"));
    assert!(!text.contains("exec.check"));
    assert!(detail.contains("exec.check"));
    assert!(detail.contains("held-out evidence"));
}
