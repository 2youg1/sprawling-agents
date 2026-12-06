// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use crate::architecture::{self, Edges};
use crate::lean;
use crate::members::{self, Member};
use crate::modmap;
use crate::report::XtaskError;

const HEAD: &str = "| Directory | Package | Lib | Owns | May depend on | SPEC |\n\
                    |---|---|---|---|---|---|";

pub(super) fn recount(root: &Path) -> Result<String, XtaskError> {
    let product: Vec<Member> = members::members(root)?
        .into_iter()
        .filter(Member::in_product_graph)
        .collect();
    let allowed = architecture::topology(root)?.crates;
    let duties = modmap::duties(root, &product)?;
    let rows = product
        .iter()
        .zip(&duties)
        .map(|(member, duty)| row(root, member, &allowed, duty))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(std::iter::once(HEAD.to_owned())
        .chain(rows)
        .collect::<Vec<_>>()
        .join("\n"))
}

fn row(root: &Path, member: &Member, allowed: &Edges, duty: &str) -> Result<String, XtaskError> {
    let name = member.name();
    let edges = allowed.get(name).ok_or_else(|| XtaskError::Doc {
        file: modmap::MAP.to_owned(),
        msg: format!(
            "{name} is not in `[topology.crates]`, so the crate table cannot say what it may depend \
             on; add it to the table first"
        ),
    })?;
    let spec = if lean::migrated(root, &member.dir) {
        format!("{}/{}", member.dir, lean::ENTRY)
    } else {
        format!("{}/{name}-SPEC.md", member.dir)
    };
    let present = root
        .join(&spec)
        .try_exists()
        .map_err(|source| XtaskError::Io {
            path: spec.clone(),
            source,
        })?;
    if !present {
        return Err(XtaskError::Doc {
            file: spec,
            msg: format!(
                "no such file, so the crate table would point at nothing; run `cargo xtask spec \
                 {name}`"
            ),
        });
    }
    let lib = member
        .lib
        .as_deref()
        .map_or_else(|| "no lib".to_owned(), |lib| format!("`{lib}`"));
    let may = if edges.is_empty() {
        "nothing".to_owned()
    } else {
        edges
            .iter()
            .map(|edge| format!("`{edge}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    Ok(format!(
        "| `{}` | `{}` | {lib} | {} | {may} | `{spec}` |",
        member.dir,
        member.package,
        duty.replace('|', "\\|")
    ))
}
