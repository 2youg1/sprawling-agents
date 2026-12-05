// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use syn::spanned::Spanned;

use super::{EXCUSED, Harness};
use crate::report::XtaskError;

pub(super) fn module_base(rel: &str) -> Option<String> {
    let stem = rel.strip_suffix(".rs")?;
    match stem {
        "lib" => Some(String::new()),
        "main" => None,
        _ => {
            let trimmed = stem.strip_suffix("/mod").unwrap_or(stem);
            Some(trimmed.replace('/', "::"))
        }
    }
}

pub(super) fn in_file(
    text: &str,
    package: &str,
    rel: &str,
    base: &str,
) -> Result<Vec<Harness>, XtaskError> {
    if !text.contains("kani") || !text.contains("proof") {
        return Ok(Vec::new());
    }
    let syntax = syn::parse_file(text).map_err(|error| XtaskError::Doc {
        file: rel.to_owned(),
        msg: format!("cannot read Kani proof declarations: {error}"),
    })?;
    let source = Source {
        package,
        rel,
        lines: text.lines().collect(),
    };
    let mut found = Vec::new();
    source.collect(&syntax.items, base, &mut found);
    Ok(found)
}

struct Source<'a> {
    package: &'a str,
    rel: &'a str,
    lines: Vec<&'a str>,
}

impl Source<'_> {
    fn collect(&self, items: &[syn::Item], path: &str, found: &mut Vec<Harness>) {
        for item in items {
            match item {
                syn::Item::Mod(module) => {
                    if let Some((_, items)) = &module.content {
                        self.collect(items, &qualified(path, &module.ident), found);
                    }
                }
                syn::Item::Fn(function) => {
                    if let Some(attribute) = function.attrs.iter().find(|attr| is_proof(attr)) {
                        let line = attribute.span().start().line;
                        let excuse = line
                            .checked_sub(2)
                            .and_then(|index| self.lines.get(index))
                            .and_then(|line| line.trim().strip_prefix(EXCUSED))
                            .map(|reason| reason.trim().to_owned());
                        found.push(Harness {
                            package: self.package.to_owned(),
                            location: format!("{}:{line}", self.rel),
                            name: qualified(path, &function.sig.ident),
                            excuse,
                        });
                    }
                }
                _ => {}
            }
        }
    }
}

fn qualified(path: &str, name: &syn::Ident) -> String {
    if path.is_empty() {
        name.to_string()
    } else {
        format!("{path}::{name}")
    }
}

fn is_proof(attribute: &syn::Attribute) -> bool {
    let mut segments = attribute.path().segments.iter();
    matches!((segments.next(), segments.next(), segments.next()),
        (Some(krate), Some(harness), None) if krate.ident == "kani" && harness.ident == "proof")
}
