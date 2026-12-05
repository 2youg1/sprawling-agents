// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::architecture::{self, Edges};
use crate::members::{self, Member, Role};
use crate::report::{Violation, XtaskError};
use crate::walk;

mod directions;

pub(crate) fn check(root: &Path) -> Result<Vec<Violation>, XtaskError> {
    let topology = architecture::topology(root)?;
    let found = members::members(root)?;
    let mut violations = Vec::new();

    check_edges(&found, &topology.crates, &mut violations);
    check_pub_traits(root, &found, &topology.seams, &mut violations)?;
    directions::check(root, &topology.directions, &mut violations)?;
    Ok(violations)
}

pub(crate) fn graph(root: &Path) -> Result<String, XtaskError> {
    let lines = architecture::topology(root)?
        .crates
        .into_iter()
        .flat_map(|(name, deps)| {
            if deps.is_empty() {
                vec![format!("    {name}")]
            } else {
                deps.into_iter()
                    .map(|dep| format!("    {name} --> {dep}"))
                    .collect()
            }
        });
    Ok(["```mermaid".to_owned(), "flowchart TD".to_owned()]
        .into_iter()
        .chain(lines)
        .chain(["```".to_owned()])
        .collect::<Vec<_>>()
        .join("\n"))
}

fn check_edges(found: &[Member], allowed: &Edges, violations: &mut Vec<Violation>) {
    let names: BTreeMap<&str, &str> = found
        .iter()
        .map(|member| (member.package.as_str(), member.name()))
        .collect();
    for member in found.iter().filter(|member| member.in_product_graph()) {
        let name = member.name();
        let Some(allowed_deps) = allowed.get(name) else {
            violations.push(Violation {
                gate: "depmap",
                location: member.dir.clone(),
                rule: "every product crate is registered in `[topology.crates]` in architecture.toml"
                    .to_owned(),
                violation: format!("crate {name} missing from `[topology.crates]`"),
                alternative: "register the crate and only the edges its responsibility needs in `[topology.crates]`"
                    .to_owned(),
            });
            continue;
        };
        let deps = member
            .depends_on
            .iter()
            .filter_map(|package| names.get(package.as_str()));
        for dep in deps.filter(|dep| !allowed_deps.contains(**dep)) {
            violations.push(Violation {
                gate: "depmap",
                location: format!("{}/Cargo.toml", member.dir),
                rule: "crate edges are a subset of `[topology.crates]`; dependencies point inward only"
                    .to_owned(),
                violation: format!("hidden edge {name} -> {dep}"),
                alternative: "remove the dependency, or record the allowed edge in `[topology.crates]` and move the responsibility it serves"
                    .to_owned(),
            });
        }
    }
}

fn check_pub_traits(
    root: &Path,
    found: &[Member],
    seams: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<(), XtaskError> {
    for member in found.iter().filter(|member| member.role == Role::Product) {
        for file in walk::files_with_ext(&root.join(&member.dir), &["rs"])? {
            let rel = walk::rel(root, &file);
            let text = walk::read_text(&file)?;
            for (index, line) in text.lines().enumerate() {
                if line.trim_start().starts_with("pub trait ") && !seams.contains(&rel) {
                    violations.push(Violation {
                        gate: "depmap",
                        location: format!("{rel}:{}", index.saturating_add(1)),
                        rule: "pub trait only in files listed in `[topology].seams`"
                            .to_owned(),
                        violation: "pub trait outside the seam list".to_owned(),
                        alternative: "use pub(crate) trait, or add the file to `[topology].seams` once its SPEC records a real second adapter"
                            .to_owned(),
                    });
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
