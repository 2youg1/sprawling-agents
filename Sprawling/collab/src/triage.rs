// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{Address, AxCode, AxError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reflex {
    Discard,

    Notify,

    Light,

    Full,
}

impl Reflex {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Reflex::Discard => "discard",
            Reflex::Notify => "notify",
            Reflex::Light => "light",
            Reflex::Full => "full",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arrival {
    pub source: String,
    pub subject: String,

    pub tainted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub matches: String,
    pub landing: Address,
    pub reflex: Reflex,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Landing {
    pub addr: Address,
    pub reflex: Reflex,

    pub because: String,
}

pub struct Routed<'a> {
    pub landing: Landing,
    pub matched: Option<&'a Rule>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Triage {
    rules: Vec<Rule>,
    fallback: Address,
}

impl Triage {
    pub fn new(rules: Vec<Rule>, fallback: Address) -> Result<Triage, AxError> {
        for rule in &rules {
            if rule.matches.trim().is_empty() {
                return Err(AxError::failure(
                    AxCode::ConfigInvalid,
                    "build a triage table",
                    "a rule with nothing to match".to_owned(),
                )
                .with_recovery(
                    "give the rule something to match, or change the fallback address, which is \
                     what catches everything else",
                ));
            }
        }
        Ok(Triage { rules, fallback })
    }

    #[must_use]
    pub fn decide(&self, arrival: &Arrival) -> Landing {
        self.decide_with_rule(arrival).landing
    }

    #[must_use]
    pub fn decide_with_rule(&self, arrival: &Arrival) -> Routed<'_> {
        let haystack = format!("{} {}", arrival.source, arrival.subject).to_lowercase();
        for rule in &self.rules {
            if !haystack.contains(&rule.matches.trim().to_lowercase()) {
                continue;
            }

            let reflex = if arrival.tainted && matches!(rule.reflex, Reflex::Light | Reflex::Full) {
                Reflex::Notify
            } else {
                rule.reflex
            };
            let because = if reflex == rule.reflex {
                format!("rule `{}`", rule.matches)
            } else {
                format!(
                    "rule `{}`, held at notify because it came from outside",
                    rule.matches
                )
            };
            return Routed {
                landing: Landing {
                    addr: rule.landing.clone(),
                    reflex,
                    because,
                },
                matched: Some(rule),
            };
        }
        Routed {
            landing: Landing {
                addr: self.fallback.clone(),
                reflex: Reflex::Notify,
                because: "no rule matched, so the User reads it".to_owned(),
            },
            matched: None,
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_that_matches_everything_is_refused_at_the_table() {
        let refused = Triage::new(
            vec![Rule {
                matches: "  ".to_owned(),
                landing: Address::parse("lab").unwrap(),
                reflex: Reflex::Full,
            }],
            Address::parse("hall").unwrap(),
        );
        assert!(refused.is_err());
    }
}
