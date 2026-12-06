// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use crate::error::{Code, Diagnostic, Result};

#[derive(Clone, Debug)]
pub struct SessionId(String);

impl SessionId {
    pub fn generate() -> Result<Self> {
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes).map_err(|error| {
            Diagnostic::new(
                Code::Session,
                "generate a Mei session identifier",
                error.to_string(),
                "start Mei with access to the operating-system random source",
            )
        })?;
        Ok(Self(format!("mei-{:032x}", u128::from_ne_bytes(bytes))))
    }

    pub(crate) fn parse(text: &str) -> Option<Self> {
        let hex = text.strip_prefix("mei-")?;
        (hex.len() == 32 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
