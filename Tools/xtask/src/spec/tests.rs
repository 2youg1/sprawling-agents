// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#[test]
fn a_relocated_package_gets_its_spec_skeleton_in_its_own_directory() {
    let root = crate::root::fixture::relocated("spec");
    let made = super::run(&root, Some("k"));
    let landed = root.join("tools/k/Spec.lean").is_file();
    std::fs::remove_dir_all(&root).unwrap();
    assert!(made.is_ok() && landed, "{made:?}");
}

#[test]
fn the_skeleton_opens_with_the_notice_and_numbers_the_seventeen_sections_in_order() {
    let text = super::skeleton("k");
    let head: Vec<String> = text.lines().take(4).map(str::to_owned).collect();
    let numbers: Vec<String> = text
        .lines()
        .filter_map(|line| line.strip_prefix("/-! ## "))
        .map(|rest| rest.split(' ').next().unwrap().to_owned())
        .collect();
    assert_eq!(
        (head, numbers),
        (
            crate::header::notice(crate::header::Leader::Lean).to_vec(),
            (1..=17).map(|n: u8| n.to_string()).collect::<Vec<_>>()
        )
    );
}

#[test]
fn lean_imports_follow_the_same_one_way_crate_edge() -> Result<(), Box<dyn std::error::Error>> {
    use crate::root::fixture;

    let root = fixture::relocated("spec-topology");
    fixture::write(&root, "crates/j/Spec.lean", "import tools.k.Spec\n");
    fixture::write(&root, "tools/k/Spec.lean", "import crates.j.Spec\n");
    let mut findings = Vec::new();
    let result = super::source::check(&root, &mut findings);
    std::fs::remove_dir_all(&root)?;
    result?;
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert!(findings.iter().any(|finding| {
        finding.location == "tools/k/Spec.lean:1"
            && finding.violation.contains("`[topology.crates]`")
    }));
    Ok(())
}

#[test]
fn lean_spec_citations_must_follow_moved_evidence() -> Result<(), Box<dyn std::error::Error>> {
    use crate::root::fixture;

    let root = fixture::relocated("spec-evidence");
    fixture::write(&root, "tools/k/tests/scenarios/dispatch.rs", "");
    fixture::write(
        &root,
        "tools/k/Spec.lean",
        "/-! Dispatch evidence lives in `tools/k/tests/scenarios/dispatch.rs`.\n\
         The old citation was `tools/k/tests/dispatch.rs`. -/\n",
    );
    let mut findings = Vec::new();
    let result = super::source::check(&root, &mut findings);
    std::fs::remove_dir_all(&root)?;
    result?;

    let [finding] = findings.as_slice() else {
        return Err(format!("expected one stale citation, got {findings:?}").into());
    };
    assert_eq!(finding.location, "tools/k/Spec.lean:2");
    assert!(finding.violation.contains("`tools/k/tests/dispatch.rs`"));
    Ok(())
}
