// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Deserialize;

use crate::modmap::MAP;
use crate::report::XtaskError;
use crate::walk;

pub(crate) type Edges = BTreeMap<String, BTreeSet<String>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Topology {
    pub(crate) crates: Edges,
    pub(crate) directions: BTreeMap<String, BTreeSet<String>>,
    pub(crate) seams: BTreeSet<String>,
}

#[derive(Deserialize)]
struct Registry {
    topology: Topology,
}

pub(crate) fn topology(root: &Path) -> Result<Topology, XtaskError> {
    let source = walk::read_text(&root.join(MAP))?;
    Ok(toml::from_str::<Registry>(&source)
        .map_err(|error| XtaskError::Doc {
            file: MAP.to_owned(),
            msg: error.to_string(),
        })?
        .topology)
}
