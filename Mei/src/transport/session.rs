// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use serde_json::{Value, json};

use crate::catalog;
use crate::error::{Code, Diagnostic, Error, Result};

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

impl super::Client {
    pub(super) fn route_observation(&self) -> Result<Value> {
        let Some(session) = &self.session else {
            return Err(Error::Diagnostic(Diagnostic::new(
                Code::Protocol,
                "observe a Magpie route without a session",
                "the client has no X-Magpie-Session id",
                "use discover before post, or leave HARNESS_MODEL explicit",
            )));
        };
        let target = format!("/v1/magpie/route?session={}", session.as_str());
        let answer = self.get(&target, &self.probe, Some(&self.key))?;
        let route = catalog::route(&answer)?;
        let effort_source = if route.effort.is_some() {
            "actual"
        } else {
            "unstated"
        };
        Ok(json!({
            "type": "mei.obs",
            "kind": "route",
            "available": true,
            "model": route.model,
            "effort": route.effort,
            "effort_source": effort_source,
        }))
    }
}
