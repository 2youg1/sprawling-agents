// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::error::Error;

use crate::modmap::MAP;
use crate::root::fixture;

use super::*;

#[test]
fn a_relocated_package_uses_the_topology_without_markdown() -> Result<(), Box<dyn Error>> {
    let root = fixture::relocated("depmap");
    let found = check(&root);
    let drawn = graph(&root);
    std::fs::remove_dir_all(&root)?;
    assert!(matches!(&found, Ok(v) if v.is_empty()), "{found:?}");
    assert_eq!(drawn?, "```mermaid\nflowchart TD\n    j --> k\n    k\n```");
    Ok(())
}

#[test]
fn a_public_trait_a_hidden_edge_and_an_inward_reference_are_refused() -> Result<(), Box<dyn Error>>
{
    let root = fixture::relocated("depmap-boundaries");
    fixture::write(
        &root,
        MAP,
        r#"[topology]
seams = ["tools/k/src/a.rs"]
[topology.crates]
k = []
j = []
[topology.directions]
"crates/j/src/view" = ["crate::assembly"]
"#,
    );
    fixture::write(&root, "tools/k/src/a.rs", "pub trait Allowed {}\n");
    fixture::write(
        &root,
        "crates/j/src/view.rs",
        "use crate::assembly::Things;\npub trait Unexpected {}\n",
    );
    let found = check(&root);
    std::fs::remove_dir_all(&root)?;
    let found = found?;
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found.iter().any(|v| v.violation == "hidden edge j -> k"));
    assert!(found.iter().any(|v| {
        v.location == "crates/j/src/view.rs:1" && v.violation.contains("crate::assembly")
    }));
    assert!(
        found.iter().any(|v| {
            v.location == "crates/j/src/view.rs:2" && v.violation.contains("pub trait")
        })
    );
    Ok(())
}

#[test]
fn absent_or_mistyped_topology_is_a_doc_error() -> Result<(), Box<dyn Error>> {
    let root = fixture::relocated("depmap-typed-input");
    for invalid in [
        "module = []",
        "[topology]\nseams = []\n[topology.crates]\nk = []\n",
        "[topology]\nseams = []\n[topology.crates]\nk = \"j\"\n[topology.directions]\n",
        "[topology]\nseams = []\nextra = []\n[topology.crates]\n[topology.directions]\n",
    ] {
        fixture::write(&root, MAP, invalid);
        let found = check(&root);
        assert!(
            matches!(&found, Err(XtaskError::Doc { file, .. }) if file == MAP),
            "{found:?}",
        );
    }
    std::fs::remove_dir_all(&root)?;
    Ok(())
}
