// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
fn sample_token() -> String {
    ["sk-ant-api03-", "Zx9yQ2mK4pL7", "vB1nC5tR8sD3"].concat()
}

#[test]
fn a13_a_stored_credential_is_redeemable_and_never_rendered() {
    let mut custodian = Custodian::in_memory();
    let reference = SecretRef::parse("secret:anthropic/api-key").unwrap();
    custodian
        .set(&reference, Zeroizing::new(sample_token()))
        .unwrap();
    assert!(custodian.resolve(&reference).is_ok());
    let described = custodian.describe(&reference);
    assert!(described.configured);
    assert_eq!(described.persistence, Persistence::ThisProcess);
    let rendered = format!("{} {}", described.source, described.configured);
    assert!(!rendered.contains("Zx9yQ2mK4pL7"), "{rendered}");
}

#[test]
fn a_key_the_environment_supplies_is_not_forgotten_and_the_refusal_names_the_variable() {
    let reference = SecretRef::parse("secret:acme/key").unwrap();
    let mut stored = Custodian::in_memory();
    stored
        .set(&reference, Zeroizing::new("stored".to_owned()))
        .unwrap();
    let mut custodian = stored.with_env_reader(Box::new(|key| {
        (key == "SPRAWLING_SECRET_ACME_KEY")
            .then(|| "from-env".to_owned())
            .ok_or(std::env::VarError::NotPresent)
    }));
    let refused = custodian.forget(&reference).unwrap_err();
    assert_eq!(
        (
            *refused.code(),
            refused.action().to_owned(),
            refused.subject().to_owned(),
            refused.recovery().to_owned()
        ),
        (
            AxCode::ConfigInvalid,
            "forget credential".to_owned(),
            "secret:acme/key is supplied by the environment variable SPRAWLING_SECRET_ACME_KEY"
                .to_owned(),
            "unset SPRAWLING_SECRET_ACME_KEY in the environment the city starts from; \
             the stored copy is kept until then"
                .to_owned()
        )
    );
    let mut unshaded = custodian.with_env_reader(Box::new(|_| Err(std::env::VarError::NotPresent)));
    assert!(unshaded.resolve(&reference).is_ok());
    unshaded.forget(&reference).unwrap();
}
