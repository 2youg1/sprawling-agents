// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use kernel::{Address, AxError};
use serde::Deserialize;

use super::ladder::{Ladder, Layer};
use super::own_layer;
use super::refuse::{refuse, two_residents};

pub(super) const MODEL_NAME_KEY: &str = "`[model] name`";

pub(super) const HARNESS_KEY: &str = "`[resident] harness`";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ResidentSection {
    #[serde(default)]
    pub(super) harness: Option<String>,
}

pub(super) fn stated_name(raw: Option<String>, key: &str) -> Result<Option<String>, AxError> {
    if raw.as_deref().is_some_and(|name| name.trim().is_empty()) {
        return Err(refuse(format!(
            "{key} is empty: leave the key out to state none"
        )));
    }
    Ok(raw)
}

pub(super) fn one_resident(model: Option<&str>, harness: Option<&str>) -> Result<(), AxError> {
    match (model, harness) {
        (Some(model), Some(harness)) => Err(two_residents(model, harness)),
        (Some(_), None) | (None, Some(_)) | (None, None) => Ok(()),
    }
}

pub fn settled_harness(
    city_root: &Path,
    addr: &Address,
) -> Result<Option<(String, Layer)>, AxError> {
    let ladder = Ladder::read(city_root, addr)?;
    if own_layer(city_root, addr)?.model().is_some() {
        return Ok(None);
    }
    Ok(ladder
        .tagged(|layer| layer.harness.clone())
        .resolve()
        .cloned())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test code")]
mod tests {

    use crate::config_layers::ConfigLayer;
    use crate::config_layers::refuse::refuse;

    #[test]
    fn an_empty_harness_states_nothing_and_is_refused() {
        assert_eq!(
            ConfigLayer::parse("[resident]\nharness = \"\"\n"),
            Err(refuse(
                "`[resident] harness` is empty: leave the key out to state none".to_owned()
            ))
        );
    }
}
