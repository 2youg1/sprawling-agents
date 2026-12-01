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

fn judged(root: &std::path::Path) -> Result<Vec<String>, String> {
    if !root.join(super::source::THREAT_MODEL).exists() {
        crate::root::fixture::write(root, super::source::THREAT_MODEL, "# Threat model\n");
    }
    judged_as_written(root)
}

fn judged_as_written(root: &std::path::Path) -> Result<Vec<String>, String> {
    for (path, text) in [
        ("architecture.toml", "module = []\n"),
        (
            "Tools/xtask/budgets.toml",
            "[spec_parts_without_theorem]\npinned = 0\n\n[rust_paths_unresolved]\npinned = 0\n",
        ),
    ] {
        if !root.join(path).exists() {
            crate::root::fixture::write(root, path, text);
        }
    }
    let found = super::check(root);
    std::fs::remove_dir_all(root).unwrap();
    let mut texts: Vec<String> = found
        .map_err(|err| err.to_string())?
        .into_iter()
        .map(|v| format!("{}: {}", v.location, v.violation))
        .collect();
    texts.sort();
    Ok(texts)
}

#[test]
fn a_package_holds_exactly_one_effective_specification() {
    let root = crate::root::fixture::relocated("spec-effective");
    crate::root::fixture::write(&root, "tools/k/k-SPEC.md", "# k\n");
    crate::root::fixture::write(&root, "tools/k/Spec.lean", "");
    assert_eq!(
        judged(&root),
        Ok(vec![
            "crates/j: crates/j holds neither a `*-SPEC.md` nor a Spec.lean".to_owned(),
            "tools/k: tools/k holds tools/k/k-SPEC.md and tools/k/Spec.lean".to_owned(),
        ])
    );
}

#[test]
fn prose_names_no_spec_the_tree_lacks() {
    let root = crate::root::fixture::relocated("spec-dangling");
    crate::root::fixture::write(&root, "tools/k/k-SPEC.md", "# k\n");
    crate::root::fixture::write(&root, "crates/j/j-SPEC.md", "# j\n");
    crate::root::fixture::write(
        &root,
        "docs/a.md",
        "Read k-SPEC §3 and gone-SPEC.md; <lib>-SPEC.md is a pattern, SPECIFIC-SPECS a word.\n",
    );
    crate::root::fixture::write(
        &root,
        "crates/j/src/lib.rs",
        "// see x-SPEC\nconst S: &str = \"y-SPEC.md\";\n",
    );
    crate::root::fixture::write(&root, "docs/CHANGELOG.md", "old-SPEC.md\n");
    assert_eq!(
        judged(&root),
        Ok(vec![
            "crates/j/src/lib.rs:1: names `x-SPEC`, and no `x-SPEC.md` is in the tree".to_owned(),
            "docs/a.md:1: names `gone-SPEC`, and no `gone-SPEC.md` is in the tree".to_owned(),
        ])
    );
}

#[test]
fn lean_imports_along_the_crate_graph_and_proves_what_it_states() {
    let root = crate::root::fixture::relocated("spec-source");
    crate::root::fixture::write(&root, "tools/k/k-SPEC.md", "# k\n");
    crate::root::fixture::write(
        &root,
        "crates/j/Spec.lean",
        "import tools.k.Spec\nimport Sprawling.Frame\n\
         /-! Specifies crates/j/src/lib.rs and crates/j/src/gone.rs; no sorry here. -/\n\
         theorem t : True := by sorry\nprivate axiom bad : False\n\
         structure S where\n  admit : Nat\ndef S.go (s : S) := s.admit\n\
         theorem u : True := by\n  admit\n",
    );
    crate::root::fixture::write(&root, "tools/k/spec/A.lean", "import crates.j.Spec\n");
    crate::root::fixture::write(
        &root,
        "Tools/adversary/src/X.lean",
        "import Lean.Data.Json\nimport crates.j.Spec\n",
    );
    assert_eq!(
        judged(&root),
        Ok(vec![
            "Tools/adversary/src/X.lean:2: the checker imports `crates.j.Spec`, and it imports \
             only `Sprawling` and the toolchain's libraries"
                .to_owned(),
            "crates/j/Spec.lean:10: leaves an `admit`".to_owned(),
            "crates/j/Spec.lean:2: imports `Sprawling.Frame`, which is neither the toolchain's \
             nor a crate's specification"
                .to_owned(),
            "crates/j/Spec.lean:3: cites `crates/j/src/gone.rs`, which is not there".to_owned(),
            "crates/j/Spec.lean:4: leaves a `sorry`".to_owned(),
            "crates/j/Spec.lean:5: declares an axiom".to_owned(),
            "tools/k/spec/A.lean:1: imports `crates.j.Spec`, a part of j, which the depmap block \
             does not let k depend on"
                .to_owned(),
        ])
    );
}

#[test]
fn the_checker_has_one_specification_that_imports_its_parts_and_never_the_checker() {
    let root = crate::root::fixture::relocated("spec-checker");
    crate::root::fixture::write(&root, "tools/k/k-SPEC.md", "# k\n");
    crate::root::fixture::write(&root, "Tools/adversary/adversary-SPEC.md", "# adversary\n");
    crate::root::fixture::write(
        &root,
        "Tools/adversary/Spec.lean",
        "import Tools.adversary.spec.Answer\n/-! Specifies crates/j/src/gone.rs. -/\n",
    );
    crate::root::fixture::write(
        &root,
        "Tools/adversary/spec/Answer.lean",
        "import Lean.Data.Json\nimport Sprawling.Door\nimport crates.j.Spec\n",
    );
    crate::root::fixture::write(
        &root,
        "Tools/adversary/src/Sprawling/X.lean",
        "import Sprawling.Frame\nimport Tools.adversary.Spec\n",
    );
    assert_eq!(
        judged(&root),
        Ok(vec![
            "Tools/adversary/Spec.lean:2: cites `crates/j/src/gone.rs`, which is not there"
                .to_owned(),
            "Tools/adversary/spec/Answer.lean:2: the checker's specification imports \
             `Sprawling.Door`, and it imports only its own parts and the toolchain's libraries"
                .to_owned(),
            "Tools/adversary/spec/Answer.lean:3: the checker's specification imports \
             `crates.j.Spec`, and it imports only its own parts and the toolchain's libraries"
                .to_owned(),
            "Tools/adversary/src/Sprawling/X.lean:2: the checker imports `Tools.adversary.Spec`, \
             and it imports only `Sprawling` and the toolchain's libraries"
                .to_owned(),
            "Tools/adversary: Tools/adversary holds Tools/adversary/adversary-SPEC.md and \
             Tools/adversary/Spec.lean"
                .to_owned(),
            "crates/j: crates/j holds neither a `*-SPEC.md` nor a Spec.lean".to_owned(),
        ])
    );
}

#[test]
fn a_part_is_text_closed_quantified_or_checked() {
    use super::theorems::Class;
    let files = |pairs: &[(&str, &str)]| -> std::collections::BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
            .collect()
    };
    let tree = super::ratchet::Tree {
        lean: files(&[
            (
                "a/spec/T.lean",
                "-- theorem fake : x\n/-! theorem prose : y -/\n",
            ),
            ("a/spec/C.lean", "theorem two : 1 + 1 = 2 := rfl\n"),
            (
                "a/spec/Q.lean",
                "theorem keeps (n : Nat) : n = n := rfl\n\
                 theorem all : ∀ n : Nat, n = n := fun _ => rfl\n",
            ),
            (
                "a/spec/D.lean",
                "@[simp] private theorem grows {s : S}\n    (h : s.ok) : P s := by\n  simp\n",
            ),
            ("Tools/adversary/src/X.lean", ""),
            ("Tools/adversary/spec/Y.lean", ""),
        ]),
        rust: files(&[
            ("a/tests.rs", "#[test]\nfn f() {} // a/spec/D.lean grows\n"),
            ("a/doc.rs", "// a/spec/Q.lean keeps\n"),
        ]),
        markdown: files(&[]),
    };
    let classes: Vec<(String, Class)> = super::ratchet::classes(&tree).into_iter().collect();
    assert_eq!(
        classes,
        vec![
            ("Tools/adversary/spec/Y.lean".to_owned(), Class::TextOnly),
            ("a/spec/C.lean".to_owned(), Class::ClosedOnly),
            ("a/spec/D.lean".to_owned(), Class::QuantifiedChecked),
            ("a/spec/Q.lean".to_owned(), Class::QuantifiedUnchecked),
            ("a/spec/T.lean".to_owned(), Class::TextOnly),
        ]
    );
}

#[test]
fn the_two_counts_are_held_to_their_pins() {
    let root = crate::root::fixture::relocated("spec-ratchet");
    let write = |path: &str, text: &str| crate::root::fixture::write(&root, path, text);
    write("tools/k/k-SPEC.md", "# k\n");
    write("crates/j/Spec.lean", "");
    write(
        "architecture.toml",
        "module = [\n\
         { name = \"j::machine (port)\", file = \"crates/j/src/machine.rs\", owns = \"m\", \
         shape = \"state machine\", status = \"built\", spec = \"crates.j.spec.Machine\" },\n\
         { name = \"j::plain\", file = \"crates/j/src/plain.rs\", owns = \"p\", \
         shape = \"decision\", status = \"planned\", spec = \"crates.j.spec.Plain\" },\n\
         ]\n",
    );
    write(
        "Tools/xtask/budgets.toml",
        "[spec_parts_without_theorem]\npinned = 1\n\n[rust_paths_unresolved]\npinned = 5\n",
    );
    write("crates/j/src/lib.rs", "pub use machine::Phase;\n");
    write(
        "crates/j/src/machine.rs",
        "pub(crate) enum Phase {\n    Idle,\n}\npub(crate) use other::{Thing, More};\n\
         /// see `j::plain::Gone`\n",
    );
    write(
        "crates/j/spec/Machine.lean",
        "/-! `j::machine::Phase::Idle`, `j::gone::X()` and `j::machine::Missing` -/\n",
    );
    write("crates/j/spec/Machine/Step.lean", "/-! steps -/\n");
    write("crates/j/spec/Plain.lean", "/-! plain -/\n");
    write(
        "docs/a.md",
        "`j::machine::Thing`, `j::Phase::Idle`, `std::mem::swap` and `j::machine`\n",
    );
    write("CHANGELOG.md", "`j::gone`\n");
    assert_eq!(
        judged(&root),
        Ok(vec![
            "Tools/xtask/budgets.toml: [rust_paths_unresolved]: [rust_paths_unresolved] counts \
             3, below its pin of 5"
                .to_owned(),
            "crates/j/spec/Machine.lean: [spec_parts_without_theorem] counts 2 against a pin of \
             1; this is one of them"
                .to_owned(),
            "crates/j/spec/Machine/Step.lean: [spec_parts_without_theorem] counts 2 against a \
             pin of 1; this is one of them"
                .to_owned(),
        ])
    );
}

#[test]
fn a_decision_number_heads_one_decision_in_its_specification() {
    let root = crate::root::fixture::relocated("spec-decisions");
    crate::root::fixture::write(&root, "tools/k/k-SPEC.md", "# k\n");
    crate::root::fixture::write(
        &root,
        "crates/j/Spec.lean",
        "/-! D3 one -/\n/-! D3a another -/\n/-! D4 four -/\n",
    );
    crate::root::fixture::write(
        &root,
        "crates/j/spec/Part.lean",
        "/-! here D4 lands -/\n/-- D4 cited -/\ndef x := 1\n/-! D3 again -/\n",
    );
    crate::root::fixture::write(&root, "RefRain/Spec.lean", "/-! D3 the client's own -/\n");
    assert_eq!(
        judged(&root),
        Ok(vec![
            "crates/j/spec/Part.lean:4: D3 also heads a decision at crates/j/Spec.lean:1"
                .to_owned(),
        ])
    );
}

#[test]
fn the_model_rejects_each_kind_of_missing_citation() {
    for (reference, kind) in [
        ("removed::part", "Rust module"),
        ("docs/missing.md", "file"),
        ("crates/j/src/check.rs::ordinary_helper", "Rust test"),
        (
            "Tools/adversary/spec/Proof.lean::imaginary",
            "Lean theorem or lemma",
        ),
    ] {
        let root = crate::root::fixture::relocated("spec-threat-model");
        let write = |path: &str, text: &str| crate::root::fixture::write(&root, path, text);
        write("tools/k/k-SPEC.md", "# k\n");
        write("crates/j/Spec.lean", "");
        write("crates/j/src/machine.rs", "");
        write(
            "architecture.toml",
            "module = [{ name = \"j::machine\", file = \"crates/j/src/machine.rs\", owns = \"m\", \
             shape = \"decision\", status = \"built\", spec = \"crates.j.Spec\" }]\n",
        );
        write(
            "crates/j/src/check.rs",
            "mod checks { #[test] fn present() {} fn ordinary_helper() {} }\n",
        );
        write(
            "tools/adversary/spec/Proof.lean",
            "theorem present : True := trivial\n-- theorem imaginary : True := trivial\n",
        );
        write(
            "threat-model.md",
            &format!(
                "| `j::machine` | `crates/j/src/machine.rs` | `crates/j/src/check.rs::present` | \
                 `Tools/adversary/spec/Proof.lean::present` |\n| `{reference}` |\n"
            ),
        );
        assert_eq!(
            judged(&root),
            Ok(vec![format!(
                "threat-model.md:2: {kind} citation `{reference}` does not resolve"
            )])
        );
    }
}

const MODEL_FILES: [&str; 8] = [
    ".github/scripts/refresh.task",
    "deps.lock",
    "install.ps1",
    "install.sh",
    "justfile",
    "scripts/check.sh",
    "scripts/inputs.lock",
    "scripts/run.cmd",
];

#[test]
fn the_model_must_exist_at_the_root_even_if_the_compatibility_page_exists() {
    let root = crate::root::fixture::relocated("spec-model-pointer-only");
    let write = |path: &str, text: &str| crate::root::fixture::write(&root, path, text);
    write("tools/k/k-SPEC.md", "# k\n");
    write("crates/j/Spec.lean", "");
    write(
        "docs/threat-model.md",
        "[Threat model](../threat-model.md)\n",
    );
    assert_eq!(
        judged_as_written(&root),
        Ok(vec![
            "threat-model.md: the repository root has no threat model".to_owned(),
        ])
    );
}

fn checked_model_files(label: &str, files_on_disk: &[&str]) -> Result<Vec<String>, String> {
    use std::fmt::Write as _;

    let root = crate::root::fixture::relocated(label);
    let write = |path: &str, text: &str| crate::root::fixture::write(&root, path, text);
    write("tools/k/k-SPEC.md", "# k\n");
    write("crates/j/Spec.lean", "");
    for path in files_on_disk {
        write(path, "");
    }
    let mut model = String::from(
        "| `cargo` | `cargo xtask gates spec` | `sh scripts/check.sh` | `--locked` | `ledger_append` | `ledger_append.budget_p50_us` | `watch/act` |\n",
    );
    for path in MODEL_FILES {
        writeln!(model, "| `{path}` |").unwrap();
    }
    write("threat-model.md", &model);
    judged(&root)
}

#[test]
fn the_model_reports_each_missing_script_lockfile_and_named_file() {
    let expected: Vec<String> = MODEL_FILES
        .iter()
        .zip(2..)
        .map(|(path, line)| {
            format!("threat-model.md:{line}: file citation `{path}` does not resolve")
        })
        .collect();
    assert_eq!(
        checked_model_files("spec-model-files-missing", &[]),
        Ok(expected)
    );
}

#[test]
fn the_model_accepts_existing_files_without_mistaking_commands_for_paths() {
    assert_eq!(
        checked_model_files("spec-model-files-present", &MODEL_FILES),
        Ok(Vec::new())
    );
}
