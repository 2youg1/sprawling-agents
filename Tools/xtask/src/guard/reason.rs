// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;

use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{Attribute, Expr, Lit, Meta, Token};

use crate::report::{Violation, XtaskError};
use crate::walk;

pub(super) fn check(root: &Path) -> Result<Vec<Violation>, XtaskError> {
    let mut violations = Vec::new();
    for file in walk::files_with_ext(root, &["rs"])? {
        let text = walk::read_text(&file)?;
        if !text.contains("expect") {
            continue;
        }
        let rel = walk::rel(root, &file);
        let parse_failed = |err: syn::Error| XtaskError::Doc {
            file: rel.clone(),
            msg: format!(
                "Rust attribute scan could not parse the source at line {}: {err}",
                err.span().start().line
            ),
        };
        let syntax = syn::parse_file(&text).map_err(parse_failed)?;
        let mut missing = MissingReasons::default();
        missing.visit_file(&syntax);
        if let Some(error) = missing.syntax_error {
            return Err(parse_failed(error));
        }
        violations.extend(missing.lines.into_iter().map(|line| {
            super::diverged(
                format!("{rel}:{line}"),
                "every Rust lint expectation carries a nonblank reason",
                "the expect attribute has no nonblank string reason".to_owned(),
                "add reason = \"...\" explaining why the expected lint is acceptable".to_owned(),
            )
        }));
    }
    Ok(violations)
}

#[derive(Default)]
struct MissingReasons {
    lines: Vec<usize>,
    syntax_error: Option<syn::Error>,
}

impl MissingReasons {
    fn visit_lint_meta(&mut self, meta: &Meta) -> syn::Result<()> {
        if meta.path().is_ident("expect") {
            if !arguments(meta)?.iter().any(is_reason) {
                self.lines.push(meta.path().span().start().line);
            }
        } else if meta.path().is_ident("cfg_attr") {
            for nested in arguments(meta)?.iter().skip(1) {
                self.visit_lint_meta(nested)?;
            }
        }
        Ok(())
    }
}

impl<'ast> Visit<'ast> for MissingReasons {
    fn visit_attribute(&mut self, attribute: &'ast Attribute) {
        if let Err(error) = self.visit_lint_meta(&attribute.meta) {
            self.syntax_error = Some(error);
        }
    }
}

fn arguments(meta: &Meta) -> syn::Result<Punctuated<Meta, Token![,]>> {
    match meta {
        Meta::List(list) => list.parse_args_with(Punctuated::parse_terminated),
        _ => Ok(Punctuated::new()),
    }
}

fn is_reason(argument: &Meta) -> bool {
    matches!(argument, Meta::NameValue(value) if value.path.is_ident("reason")
        && matches!(&value.value, Expr::Lit(literal)
            if matches!(&literal.lit, Lit::Str(text) if !text.value().trim().is_empty())))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test code")]
mod tests {
    #[test]
    fn guard_reports_only_real_expectations_missing_a_reason() {
        let root = crate::root::fixture::relocated("guard-reason");
        crate::root::fixture::write(
            &root,
            "tools/k/src/lib.rs",
            r##"#![allow(dead_code)]
#![expect(dead_code, reason = "fixture library")]
#[cfg_attr(unix, cfg_attr(test, expect(dead_code)))]
fn absent() {}
#[expect(dead_code, reason = " \t")]
fn blank() {}
#[expect(
    dead_code,
    reason = r#"fixture covers multiline attributes"#,
)]
fn explained() {}
const TEXT: &str = "#[expect(dead_code)]";
"##,
        );
        let violations = crate::guard::check(&root).unwrap();
        let reported: Vec<_> = violations
            .iter()
            .filter(|issue| issue.rule.contains("nonblank"))
            .map(|issue| issue.location.as_str())
            .collect();
        assert_eq!(reported, ["tools/k/src/lib.rs:3", "tools/k/src/lib.rs:5"]);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
