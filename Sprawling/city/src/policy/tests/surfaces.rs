// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn a_confidential_building_reaching_outside_itself_is_refused_by_name() {
    let rules = evaluate(
        &addr("vault"),
        &shut("prefixes = [\"vault/work\", \"lab/shared\"]\n"),
    )
    .unwrap();
    let err = rules.write_domain().unwrap_err();
    assert!(err.to_string().contains("lab/shared"));
    assert!(err.recovery().contains("confidential = true"));
}

#[test]
fn a_write_reach_that_reads_as_a_typo_is_refused_and_so_is_its_absence() {
    let lab = Address::parse("lab").unwrap();
    let typo = evaluate(&lab, "confidential = false\nwrite = \"anything\"\n").unwrap_err();
    assert_eq!(typo.code(), &AxCode::ConfigInvalid);
    let absent = evaluate(&lab, "confidential = false\n").unwrap_err();
    assert_eq!(absent.code(), &AxCode::ConfigInvalid);
    assert!(absent.subject().contains("write"), "{}", absent.subject());
}

#[test]
fn a_context_lock_is_read_from_rules_and_zero_is_refused() {
    let rules = evaluate(&addr("lab"), &ordinary("context_lock_tokens = 262144\n")).unwrap();
    assert_eq!(
        rules.context_lock().map(kernel::ContextLock::tokens),
        Some(kernel::Tokens::new(262_144))
    );
    let err = evaluate(&addr("lab"), &ordinary("context_lock_tokens = 0\n")).unwrap_err();
    assert_eq!(err.code(), &AxCode::InvalidArgs);
}
