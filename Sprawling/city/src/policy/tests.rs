// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn addr(raw: &str) -> Address {
    Address::parse(raw).unwrap()
}

fn ordinary(rest: &str) -> String {
    format!("confidential = false\nwrite = \"everything\"\n{rest}")
}

fn shut(rest: &str) -> String {
    format!("confidential = true\nwrite = \"everything\"\n{rest}")
}

#[test]
fn a_building_without_a_file_is_an_ordinary_building() {
    let dir = tempfile::tempdir().unwrap();
    let rules = load(dir.path(), &addr("lab")).unwrap();
    assert!(!rules.policy().confidential);
    assert_eq!(rules.model_pool(), ModelPool::Any);

    assert_eq!(rules.write_domain().unwrap().prefixes().count(), 1);
    std::fs::write(dir.path().join("NOTES.md"), "a file, so it has no rules").unwrap();
    let file = load(dir.path(), &addr("NOTES.md")).unwrap();
    assert_eq!(file.policy(), rules.policy());
}

#[test]
fn rules_in_a_document_this_version_does_not_read_are_refused_rather_than_ignored() {
    for stale in [
        std::path::PathBuf::from("lab").join(SUPERSEDED_FILE),
        std::path::PathBuf::from("lab")
            .join(kernel::RESERVED_PREFIX)
            .join(SUPERSEDED_FILE),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let at = dir.path().join(&stale);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(&at, "`confidential: true`\n").unwrap();
        let err = load(dir.path(), &addr("lab")).unwrap_err();
        assert_eq!(err.code(), &AxCode::ConfigInvalid, "{}", stale.display());
        assert!(
            err.recovery().contains(RULES_FILE),
            "the refusal does not say where the rules go: {}",
            err.recovery()
        );
    }
}

#[test]
fn a_key_this_version_does_not_know_is_refused_rather_than_skipped() {
    let err = evaluate(&addr("lab"), &ordinary("desktopp = true\n")).unwrap_err();
    assert_eq!(err.code(), &AxCode::ConfigInvalid);
    assert!(err.subject().contains("desktopp"), "{}", err.subject());
}

fn placeholder(lines: &[&str]) -> Option<(usize, usize)> {
    let header = lines.iter().position(|line| {
        line.strip_prefix("# ")
            .is_some_and(|text| text.starts_with("[workspace_models]"))
    })?;
    let end = lines[header..]
        .iter()
        .position(|line| !line.starts_with('#'))
        .map_or(lines.len(), |stop| header.saturating_add(stop));
    Some((header, end))
}

fn uncovered(template: &str) -> Option<String> {
    let lines: Vec<&str> = template.lines().collect();
    let (start, end) = placeholder(&lines)?;
    let mut out = lines[..start].to_vec();
    out.extend(
        lines[start..end]
            .iter()
            .map(|line| line.strip_prefix("# ").unwrap_or(line)),
    );
    out.extend(lines[end..].iter().copied());
    Some(out.join("\n"))
}

#[test]
fn the_template_hands_a_building_a_working_routing_placeholder() {
    let dir = tempfile::tempdir().unwrap();
    let lab = addr("lab");
    crate::building::create(dir.path(), &lab, crate::BuildingTemplate::Minimal).unwrap();
    let template = std::fs::read_to_string(rules_path(dir.path(), &lab)).unwrap();
    let quiet = evaluate(&lab, &template).unwrap();
    assert!(
        quiet.workspace_models().is_none(),
        "a placeholder must not enable routing on its own"
    );

    let filled = uncovered(&template).expect("the template carries no routing placeholder");
    let placed = evaluate(&lab, &filled)
        .unwrap_or_else(|err| panic!("the placeholder is not a policy this reader accepts: {err}"));
    let policy = placed
        .workspace_models()
        .expect("an uncovered placeholder is a policy");
    assert!(!policy.allowed().is_empty());
    assert_eq!(policy.recommendations().len(), 3);
}

mod surfaces;
