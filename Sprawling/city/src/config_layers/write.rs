// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeMap;
use std::path::Path;

use kernel::config::{ExposureTable, SecondThreshold};
use kernel::{
    Address, AxError, B3Hash, LayeredValue, McpDefinition, McpReference, McpServer, SandboxLimits,
};

use super::{ConfigLayer, Layer, LayerFile, stated_city_config};
use crate::document;

mod change;
pub(super) use change::{Change, change, change_at};
use change::{
    change_checked, parse_document, read_text, reference_rows, refused_content, replace_document,
    rows,
};

#[derive(Default)]
pub struct BuildingConfig<'a> {
    pub catalog: Option<&'a ExposureTable>,
    pub sandbox: Option<&'a SandboxLimits>,
    pub mcp: Option<&'a [McpServer]>,
    pub mcp_references: Option<&'a [McpReference]>,
    pub skill_pins: Option<&'a BTreeMap<String, B3Hash>>,
    pub second_threshold: Option<SecondThreshold>,
    pub reading_room: Option<&'a [String]>,
}

pub fn write_building_config(
    city_root: &Path,
    building: &crate::Building,
    patch: BuildingConfig<'_>,
) -> Result<(), AxError> {
    let BuildingConfig {
        catalog,
        sandbox,
        mcp,
        mcp_references,
        skill_pins,
        second_threshold,
        reading_room,
    } = patch;
    let addr = building.addr();
    let file = LayerFile::at(city_root, addr, Layer::Building)?;
    if let Some(table) = catalog {
        super::catalog::check(table)?;
    }
    if let Some(servers) = mcp {
        super::mcp::validate(servers)?;
    }
    let changes = [
        catalog.map(Change::Catalog),
        sandbox.map(Change::Sandbox),
        mcp.map(Change::Mcp),
        mcp_references.map(Change::McpReferences),
        skill_pins.map(Change::SkillPins),
        second_threshold.map(Change::SecondThreshold),
    ];
    let write = || {
        change_checked(&file, changes.into_iter().flatten(), |config| {
            if mcp.is_some() || mcp_references.is_some() {
                super::check_mcp_layers(LayeredValue {
                    city: stated_city_config(city_root)?.mcp().cloned(),
                    building: config.mcp().cloned(),
                    resident: None,
                })
                .map_err(|err| refused_content(file.path(), &err))?;
            }
            Ok(())
        })
    };
    match reading_room {
        Some(names) => {
            crate::policy::write_reading_room_with(city_root, addr, names, write).map(drop)
        }
        None => write(),
    }
}

pub fn migrate_mcp(city_root: &Path, building: &Address) -> Result<bool, AxError> {
    let file = LayerFile::at(city_root, building, Layer::Building)?;
    document::edit(file.path(), |held| {
        let Some(original) = read_text(file.path())? else {
            return Ok(false);
        };
        let city = stated_city_config(city_root)?;
        let layer =
            ConfigLayer::parse(&original).map_err(|err| refused_content(file.path(), &err))?;
        let mut references = layer
            .mcp()
            .and_then(|mcp| mcp.references.clone())
            .unwrap_or_default();
        let mut changed = false;
        let mut definitions = Vec::new();
        for definition in layer
            .mcp()
            .and_then(|mcp| mcp.definitions.clone())
            .unwrap_or_default()
        {
            let farther = city.mcp().and_then(|mcp| {
                mcp.definitions
                    .as_ref()?
                    .iter()
                    .find(|candidate| candidate.server.label == definition.server.label)
            });
            match farther {
                Some(candidate) if candidate.server == definition.server => {
                    references.push(McpReference::legacy(definition.server.label));
                    changed = true;
                }
                Some(_) if !definition.conflict => {
                    definitions.push(McpDefinition {
                        conflict: true,
                        ..definition
                    });
                    changed = true;
                }
                Some(_) | None => definitions.push(definition),
            }
        }
        if !changed {
            return Ok(false);
        }
        let mut document = parse_document(file.path(), &original)?;
        references.sort_by(|left, right| left.label.as_str().cmp(right.label.as_str()));
        references.dedup_by(|left, right| left.label == right.label);
        document.insert(
            super::mcp::MCP_REFERENCE_FIELD.to_owned(),
            toml::Value::Array(reference_rows(&references)),
        );
        if definitions.is_empty() {
            document.remove("mcp");
        } else {
            let servers = definitions
                .iter()
                .map(|definition| definition.server.clone())
                .collect::<Vec<_>>();
            let mut rows = rows(&servers);
            for (row, definition) in rows.iter_mut().zip(definitions.iter()) {
                if definition.conflict
                    && let toml::Value::Table(row) = row
                {
                    row.insert("conflict".to_owned(), toml::Value::Boolean(true));
                }
            }
            document.insert("mcp".to_owned(), toml::Value::Array(rows));
        }
        replace_document(&file, held, &document, |_| Ok(()))?;
        Ok(true)
    })
}

pub fn write_sandbox(
    city_root: &Path,
    addr: &Address,
    layer: Layer,
    limits: &SandboxLimits,
) -> Result<(), AxError> {
    change(city_root, addr, layer, Change::Sandbox(limits))
}

pub fn write_second_threshold(
    city_root: &Path,
    addr: &Address,
    layer: Layer,
    threshold: SecondThreshold,
) -> Result<(), AxError> {
    change(city_root, addr, layer, Change::SecondThreshold(threshold))
}

pub fn write_mcp(
    city_root: &Path,
    addr: &Address,
    layer: Layer,
    servers: &[McpServer],
) -> Result<(), AxError> {
    super::mcp::validate(servers)?;
    change(city_root, addr, layer, Change::Mcp(servers))
}

pub fn write_mcp_references(
    city_root: &Path,
    building: &Address,
    references: &[McpReference],
) -> Result<(), AxError> {
    super::check_mcp_references(city_root, building, references)?;
    change(
        city_root,
        building,
        Layer::Building,
        Change::McpReferences(references),
    )
}

pub fn write_skill_pins(
    city_root: &Path,
    building: &Address,
    pins: &std::collections::BTreeMap<String, B3Hash>,
) -> Result<(), AxError> {
    change(
        city_root,
        building,
        Layer::Building,
        Change::SkillPins(pins),
    )
}

pub fn migrate_mcp_reference(
    city_root: &Path,
    building: &Address,
    reference: &McpReference,
) -> Result<(), AxError> {
    change(
        city_root,
        building,
        Layer::Building,
        Change::MigrateMcpReference(reference),
    )
}

pub fn migrate_skill_pin(
    city_root: &Path,
    building: &Address,
    name: &str,
    digest: B3Hash,
) -> Result<(), AxError> {
    change(
        city_root,
        building,
        Layer::Building,
        Change::MigrateSkillPin { name, digest },
    )
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests;
