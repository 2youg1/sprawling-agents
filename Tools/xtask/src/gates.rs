// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;
use std::process::ExitCode;
use std::thread;

use crate::report::{self, Violation, XtaskError};
use crate::{
    artifact, boundary, budget, color, comments, depmap, docnum, guard, header, length, lexicon,
    modmap, motion, npm, packaged, proof, release, render, residue, secret, spec, specalign,
    unsafe_code, unused, upstream, wire_ts, wiring, wording,
};

pub(crate) const COUNT: usize = 28;

pub(crate) struct Gate {
    pub(crate) name: &'static str,
    check: fn(&Path) -> Result<Vec<Violation>, XtaskError>,
}

pub(crate) const GATES: [Gate; COUNT] = [
    Gate {
        name: "header",
        check: header::check,
    },
    Gate {
        name: "lexicon",
        check: lexicon::check,
    },
    Gate {
        name: "modmap",
        check: modmap::check,
    },
    Gate {
        name: "length",
        check: length::check,
    },
    Gate {
        name: "comments",
        check: comments::check,
    },
    Gate {
        name: "unsafe",
        check: unsafe_code::check,
    },
    Gate {
        name: "boundary",
        check: boundary::check,
    },
    Gate {
        name: "artifact",
        check: artifact::check,
    },
    Gate {
        name: "packaged",
        check: packaged::check,
    },
    Gate {
        name: "depmap",
        check: depmap::check,
    },
    Gate {
        name: "unused",
        check: unused::check,
    },
    Gate {
        name: "npm",
        check: npm::check,
    },
    Gate {
        name: "secret",
        check: secret::check,
    },
    Gate {
        name: "color",
        check: color::check,
    },
    Gate {
        name: "motion",
        check: motion::check,
    },
    Gate {
        name: "wording",
        check: wording::check,
    },
    Gate {
        name: "render",
        check: render::check,
    },
    Gate {
        name: "wiring",
        check: wiring::check,
    },
    Gate {
        name: "wire-ts",
        check: wire_ts::check,
    },
    Gate {
        name: "docnum",
        check: docnum::check,
    },
    Gate {
        name: "upstream",
        check: upstream::check,
    },
    Gate {
        name: "proof",
        check: proof::check,
    },
    Gate {
        name: "budget",
        check: budget::check,
    },
    Gate {
        name: "specalign",
        check: specalign::check,
    },
    Gate {
        name: "spec",
        check: spec::check,
    },
    Gate {
        name: "release",
        check: release::check,
    },
    Gate {
        name: "guard",
        check: guard::check,
    },
    Gate {
        name: "residue",
        check: residue::check,
    },
];

pub(crate) fn select(names: &[String]) -> Result<Vec<&'static Gate>, XtaskError> {
    if let Some(unknown) = names
        .iter()
        .find(|name| !GATES.iter().any(|gate| gate.name == name.as_str()))
    {
        return Err(XtaskError::UnknownGate {
            name: unknown.clone(),
            known: GATES.map(|gate| gate.name).join(" "),
        });
    }
    Ok(GATES
        .iter()
        .filter(|gate| names.is_empty() || names.iter().any(|name| name == gate.name))
        .collect())
}

pub(crate) fn run(root: &Path, names: &[String], files: Option<Vec<String>>) -> ExitCode {
    let scope = match files
        .map(|paths| crate::source::Scope::new(&paths))
        .transpose()
    {
        Ok(scope) => scope,
        Err(err) => return report::internal_failure(&err),
    };
    run_scoped(root, names, scope.as_ref())
}

pub(crate) fn run_scoped(
    root: &Path,
    names: &[String],
    scope: Option<&crate::source::Scope>,
) -> ExitCode {
    let gates = match select(names) {
        Ok(gates) => gates,
        Err(err) => return report::internal_failure(&err),
    };
    if scope.is_some()
        && let Err(err) = ensure_scope_supported(&gates)
    {
        return report::internal_failure(&err);
    }
    report::finish_all(judge(&gates, root, scope))
}

fn ensure_scope_supported(gates: &[&Gate]) -> Result<(), XtaskError> {
    if let Some(gate) = gates
        .iter()
        .find(|gate| !matches!(gate.name, "comments" | "length" | "unsafe"))
    {
        return Err(XtaskError::UnsupportedFileScope { name: gate.name });
    }
    Ok(())
}

fn judge(
    gates: &[&'static Gate],
    root: &Path,
    file_scope: Option<&crate::source::Scope>,
) -> Vec<(&'static str, Result<Vec<Violation>, XtaskError>)> {
    thread::scope(|scope| {
        gates
            .iter()
            .map(|gate| {
                (
                    gate.name,
                    scope.spawn(move || match (gate.name, file_scope) {
                        ("comments", Some(scope)) => comments::check_scoped(root, scope),
                        ("length", Some(scope)) => length::check_scoped(root, scope),
                        ("unsafe", Some(scope)) => unsafe_code::check_scoped(root, scope),
                        _ => (gate.check)(root),
                    }),
                )
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|(name, verdict)| {
                (
                    name,
                    verdict.join().unwrap_or_else(|payload| {
                        Err(XtaskError::GatePanicked {
                            name,
                            message: panic_message(payload.as_ref()),
                        })
                    }),
                )
            })
            .collect()
    })
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a payload that is not text".to_owned())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code"
)]
mod tests {

    use super::select;
    use crate::report::XtaskError;

    #[test]
    fn a_named_gate_runs_alone_and_an_unknown_name_is_refused() {
        let named: Vec<&str> = select(&["modmap".to_owned()])
            .unwrap()
            .iter()
            .map(|gate| gate.name)
            .collect();
        assert_eq!(named, ["modmap"]);
        assert!(matches!(
            select(&["modmpa".to_owned()]),
            Err(XtaskError::UnknownGate { name, .. }) if name == "modmpa"
        ));
    }
}
