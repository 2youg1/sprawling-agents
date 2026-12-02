// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use kernel::config::{SearchConfiguration, SecondThreshold};
use kernel::{
    Address, AxCode, AxError, B3Hash, Effort, KeepWarm, McpReference, McpServer, McpTransport,
    SandboxLimits,
};

use super::super::{ConfigLayer, Layer, LayerFile};
use crate::document;

pub enum Change<'a> {
    Session {
        model: &'a str,
        endpoint: Option<&'a str>,
        effort: Option<Effort>,
        generation: Option<&'a kernel::FrozenGeneration>,
    },

    Forget,
    Sandbox(&'a SandboxLimits),
    Mcp(&'a [McpServer]),
    McpReferences(&'a [McpReference]),
    SkillPins(&'a std::collections::BTreeMap<String, B3Hash>),

    SkillShelves(&'a [String]),
    MigrateMcpReference(&'a McpReference),
    MigrateSkillPin {
        name: &'a str,
        digest: B3Hash,
    },

    SecondThreshold(SecondThreshold),

    Naming(B3Hash),

    KeepWarm(KeepWarm),

    Effort(Effort),

    Search(&'a SearchConfiguration),

    Agent(&'a super::super::AgentRow),

    Seat(&'a str),

    Catalog(&'a kernel::config::ExposureTable),
}

impl Change<'_> {
    fn state(&self, document: &mut toml::Table, file: &Path) -> Result<(), AxError> {
        match self {
            Change::Session {
                endpoint,
                model,
                effort,
                generation,
            } => {
                let section = table(document, "model", file)?;
                section.insert("name".to_owned(), toml::Value::String((*model).to_owned()));
                if let Some(endpoint) = endpoint {
                    section.insert(
                        "endpoint".to_owned(),
                        toml::Value::String((*endpoint).to_owned()),
                    );
                } else {
                    section.remove("endpoint");
                }
                if let Some(effort) = effort {
                    section.insert("effort".to_owned(), spelled(*effort, file)?);
                }
                state_generation(section, *generation, file)?;
            }
            Change::Forget => {
                let emptied = match document.get_mut("model") {
                    Some(toml::Value::Table(section)) => {
                        section.remove("name");
                        section.remove("endpoint");
                        section.remove("effort");
                        for key in GENERATION_KEYS {
                            section.remove(key);
                        }
                        section.is_empty()
                    }
                    Some(_) => return Err(refuse_file(file, "`[model]` is not a section")),
                    None => false,
                };

                if emptied {
                    document.remove("model");
                }

                document.remove("identity");
            }
            Change::Sandbox(limits) => {
                let spelled = toml::Value::try_from(*limits)
                    .map_err(|err| refuse_file(file, &err.to_string()))?;
                document.insert("sandbox".to_owned(), spelled);
            }
            Change::Search(configuration) => {
                document.insert(
                    "search".to_owned(),
                    super::super::search::spelled(configuration, file)?,
                );
            }
            Change::Catalog(table) => match super::super::catalog::spelled(table, file)? {
                Some(spelled) => {
                    document.insert("catalog".to_owned(), spelled);
                }
                None => {
                    document.remove("catalog");
                }
            },
            Change::Mcp(servers) => {
                document.insert("mcp".to_owned(), toml::Value::Array(rows(servers)));
            }
            Change::McpReferences(references) => {
                document.insert(
                    super::super::mcp::MCP_REFERENCE_FIELD.to_owned(),
                    toml::Value::Array(reference_rows(references)),
                );
            }
            Change::SkillPins(pins) => {
                let spelled = pins
                    .iter()
                    .map(|(name, digest)| (name.clone(), toml::Value::String(digest.to_string())))
                    .collect();
                table(document, "skills", file)?
                    .insert("pins".to_owned(), toml::Value::Table(spelled));
            }
            Change::SkillShelves(shelves) => {
                table(document, "skills", file)?.insert(
                    "shelves".to_owned(),
                    toml::Value::Array(
                        shelves
                            .iter()
                            .map(|path| toml::Value::String(path.clone()))
                            .collect(),
                    ),
                );
            }
            Change::MigrateMcpReference(reference) => {
                migrate_reference(document, reference, file)?;
            }
            Change::MigrateSkillPin { name, digest } => {
                let pins = table(document, "skills", file)?;
                let toml::Value::Table(pins) = pins
                    .entry("pins".to_owned())
                    .or_insert_with(|| toml::Value::Table(toml::Table::new()))
                else {
                    return Err(refuse_file(file, "`[skills.pins]` is not a table"));
                };
                pins.entry((*name).to_owned())
                    .or_insert_with(|| toml::Value::String(digest.to_string()));
            }
            Change::SecondThreshold(threshold) => {
                let percent = i64::try_from(u64::from(*threshold))
                    .map_err(|err| refuse_file(file, &err.to_string()))?;
                table(document, "context", file)?
                    .insert("second_threshold".to_owned(), toml::Value::Integer(percent));
            }
            Change::KeepWarm(setting) => {
                let spelled = toml::Value::try_from(*setting)
                    .map_err(|err| refuse_file(file, &err.to_string()))?;
                table(document, "cache", file)?.insert("keep_warm".to_owned(), spelled);
            }
            Change::Effort(effort) => {
                table(document, "model", file)?
                    .insert("effort".to_owned(), spelled(*effort, file)?);
            }
            Change::Agent(row) => {
                let rows = document
                    .entry("agent".to_owned())
                    .or_insert_with(|| toml::Value::Array(Vec::new()));
                let toml::Value::Array(rows) = rows else {
                    return Err(refuse_file(
                        file,
                        "`agent` is not a list of `[[agent]]` rows",
                    ));
                };
                let spelled = toml::Value::Table(super::super::agents::spelled(row));
                let same = |held: &toml::Value| {
                    held.get("id").and_then(toml::Value::as_str) == Some(row.id.as_str())
                };
                match rows.iter_mut().find(|held| same(held)) {
                    Some(held) => *held = spelled,
                    None => rows.push(spelled),
                }
            }
            Change::Seat(id) => {
                Change::Forget.state(document, file)?;
                table(document, "resident", file)?
                    .insert("harness".to_owned(), toml::Value::String((*id).to_owned()));
            }
            Change::Naming(version) => {
                table(document, "identity", file)?.insert(
                    "version".to_owned(),
                    toml::Value::String(version.to_string()),
                );
            }
        }
        Ok(())
    }
}

const GENERATION_KEYS: [&str; 5] = ["temperature", "top_p", "top_k", "max_tokens", "overrides"];

fn state_generation(
    section: &mut toml::Table,
    generation: Option<&kernel::FrozenGeneration>,
    file: &Path,
) -> Result<(), AxError> {
    for key in GENERATION_KEYS {
        section.remove(key);
    }
    let Some(frozen) = generation else {
        return Ok(());
    };
    for (key, value) in [
        ("temperature", &frozen.settings.temperature),
        ("top_p", &frozen.settings.top_p),
        ("top_k", &frozen.settings.top_k),
    ] {
        if let Some(text) = value {
            section.insert(key.to_owned(), toml::Value::String(text.clone()));
        }
    }
    if let Some(ceiling) = frozen.max_tokens {
        let count =
            i64::try_from(ceiling.get()).map_err(|err| refuse_file(file, &err.to_string()))?;
        section.insert("max_tokens".to_owned(), toml::Value::Integer(count));
    }
    if !frozen.overrides.is_empty() {
        section.insert(
            "overrides".to_owned(),
            toml::Value::Array(
                frozen
                    .overrides
                    .iter()
                    .map(|(pointer, value)| {
                        toml::Value::Array(vec![
                            toml::Value::String(pointer.clone()),
                            toml::Value::String(value.clone()),
                        ])
                    })
                    .collect(),
            ),
        );
    }
    Ok(())
}

fn table<'d>(
    document: &'d mut toml::Table,
    name: &str,
    file: &Path,
) -> Result<&'d mut toml::Table, AxError> {
    let section = document
        .entry(name.to_owned())
        .or_insert_with(|| toml::Value::Table(toml::Table::new()));
    let toml::Value::Table(held) = section else {
        return Err(refuse_file(file, &format!("`[{name}]` is not a section")));
    };
    Ok(held)
}

fn spelled(effort: Effort, file: &Path) -> Result<toml::Value, AxError> {
    toml::Value::try_from(effort).map_err(|err| refuse_file(file, &err.to_string()))
}

pub fn change(
    city_root: &Path,
    addr: &Address,
    layer: Layer,
    change: Change<'_>,
) -> Result<(), AxError> {
    change_at(&LayerFile::at(city_root, addr, layer)?, change)
}

pub fn change_at(file: &LayerFile, change: Change<'_>) -> Result<(), AxError> {
    change_checked(file, [change], |_| Ok(()))
}

pub(super) fn change_checked<'a>(
    file: &LayerFile,
    changes: impl IntoIterator<Item = Change<'a>>,
    validate: impl FnOnce(&ConfigLayer) -> Result<(), AxError>,
) -> Result<(), AxError> {
    let mut changes = changes.into_iter().peekable();
    if changes.peek().is_none() {
        return Ok(());
    }
    document::edit(file.path(), |held| {
        let mut document = match read_text(file.path())? {
            Some(text) => parse_document(file.path(), &text)?,
            None => toml::Table::new(),
        };
        for change in changes {
            change.state(&mut document, file.path())?;
        }
        replace_document(file, held, &document, validate)
    })
}

pub(super) fn replace_document(
    file: &LayerFile,
    held: &document::Held<'_>,
    document: &toml::Table,
    validate: impl FnOnce(&ConfigLayer) -> Result<(), AxError>,
) -> Result<(), AxError> {
    let text = toml::to_string_pretty(document)
        .map_err(|err| refuse_file(file.path(), &err.to_string()))?;
    let config = file
        .parse(&text)
        .map_err(|err| refused_content(file.path(), &err))?;
    validate(&config)?;
    held.replace(text.as_bytes())
}

pub(super) fn rows(servers: &[McpServer]) -> Vec<toml::Value> {
    let mut rows = Vec::with_capacity(servers.len());
    for server in servers {
        let mut row = toml::Table::new();
        row.insert(
            "label".to_owned(),
            toml::Value::String(server.label.as_str().to_owned()),
        );
        match &server.transport {
            McpTransport::Stdio { command, args, env } => {
                row.insert("command".to_owned(), toml::Value::String(command.clone()));
                row.insert(
                    "args".to_owned(),
                    toml::Value::Array(args.iter().cloned().map(toml::Value::String).collect()),
                );
                row.insert("env".to_owned(), toml::Value::Table(tabled(env)));
            }
            McpTransport::Http { url, headers } => {
                row.insert("url".to_owned(), toml::Value::String(url.clone()));
                row.insert("headers".to_owned(), toml::Value::Table(tabled(headers)));
            }
            McpTransport::Sse { url, headers } => {
                row.insert("url".to_owned(), toml::Value::String(url.clone()));

                row.insert(
                    "transport".to_owned(),
                    toml::Value::String("sse".to_owned()),
                );
                row.insert("headers".to_owned(), toml::Value::Table(tabled(headers)));
            }
        }
        rows.push(toml::Value::Table(row));
    }
    rows
}

pub(super) fn reference_rows(references: &[McpReference]) -> Vec<toml::Value> {
    references
        .iter()
        .map(|reference| {
            let mut row = toml::Table::new();
            row.insert(
                "label".to_owned(),
                toml::Value::String(reference.label.as_str().to_owned()),
            );
            if let Some(definition) = reference.definition {
                row.insert(
                    "definition".to_owned(),
                    toml::Value::String(definition.to_string()),
                );
            }
            if let Some(tools) = &reference.tools {
                row.insert(
                    "tools".to_owned(),
                    toml::Value::Table(
                        tools
                            .iter()
                            .map(|(name, digest)| {
                                (name.clone(), toml::Value::String(digest.to_string()))
                            })
                            .collect(),
                    ),
                );
            }
            toml::Value::Table(row)
        })
        .collect()
}

fn migrate_reference(
    document: &mut toml::Table,
    reference: &McpReference,
    file: &Path,
) -> Result<(), AxError> {
    let rows = document
        .entry(super::super::mcp::MCP_REFERENCE_FIELD.to_owned())
        .or_insert_with(|| toml::Value::Array(Vec::new()));
    let toml::Value::Array(rows) = rows else {
        return Err(refuse_file(
            file,
            &format!(
                "`{0}` is not a list of `[[{0}]]` rows",
                super::super::mcp::MCP_REFERENCE_FIELD
            ),
        ));
    };
    let label = reference.label.as_str();
    if let Some(row) = rows
        .iter_mut()
        .find(|row| row.get("label").and_then(toml::Value::as_str) == Some(label))
    {
        let toml::Value::Table(row) = row else {
            return Err(refuse_file(
                file,
                &format!(
                    "a `[[{}]]` row is not a table",
                    super::super::mcp::MCP_REFERENCE_FIELD
                ),
            ));
        };
        if !row.contains_key("definition")
            && let Some(definition) = reference.definition
        {
            row.insert(
                "definition".to_owned(),
                toml::Value::String(definition.to_string()),
            );
        }
        if !row.contains_key("tools")
            && let Some(tools) = &reference.tools
        {
            row.insert(
                "tools".to_owned(),
                toml::Value::Table(
                    tools
                        .iter()
                        .map(|(name, digest)| {
                            (name.clone(), toml::Value::String(digest.to_string()))
                        })
                        .collect(),
                ),
            );
        }
    } else {
        rows.extend(reference_rows(std::slice::from_ref(reference)));
    }
    Ok(())
}

fn tabled(pairs: &[(String, String)]) -> toml::Table {
    let mut table = toml::Table::new();
    for (name, value) in pairs {
        table.insert(name.clone(), toml::Value::String(value.clone()));
    }
    table
}

pub(super) fn read_text(file: &Path) -> Result<Option<String>, AxError> {
    match std::fs::read_to_string(file) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(refuse_file(file, &err.to_string())),
    }
}

pub(super) fn parse_document(file: &Path, text: &str) -> Result<toml::Table, AxError> {
    toml::from_str(text).map_err(|err| refuse_file(file, &err.to_string()))
}

pub(super) fn refused_content(file: &Path, error: &AxError) -> AxError {
    refuse_file(file, error.subject()).rewrite_recovery(error.recovery())
}

pub(super) fn refuse_file(path: &Path, why: &str) -> AxError {
    AxError::failure(
        AxCode::ConfigInvalid,
        "write a configuration layer",
        format!("{}: {why}", path.display()),
    )
    .with_recovery("fix that file by hand, or delete it and choose again")
}
