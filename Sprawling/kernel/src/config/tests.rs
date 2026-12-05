// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn a_credential_shaped_variable_name_is_refused_where_the_config_is_read() {
    for shaped in [
        "AWS_SECRET_ACCESS_KEY",
        "GITHUB_TOKEN",
        "OPENAI_API_KEY",
        "npm_password",
        "SESSION_COOKIE",
    ] {
        let err = EnvVarName::parse(shaped).expect_err(shaped);
        assert_eq!(*err.code(), crate::AxCode::InvalidArgs, "{shaped}");
        assert!(!err.recovery().is_empty(), "{shaped}");
    }
    for spelled in ["", "HAS=EQUALS", "HAS\u{7}CONTROL"] {
        assert!(EnvVarName::parse(spelled).is_err(), "{spelled:?}");
    }
    for plain in ["PATH", "ProgramFiles(x86)", "VSINSTALLDIR", "CARGO_HOME"] {
        assert_eq!(
            EnvVarName::parse(plain).expect(plain).as_str(),
            plain,
            "a name that names no credential is admitted as written"
        );
    }
}
