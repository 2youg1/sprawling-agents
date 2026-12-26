// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{Address, AxCode, AxError, Locator, Payload, TimeMs, Version};
use serde::{Deserialize, Serialize};

use crate::fanin::{Artifact, Claim, FanIn};
use crate::inbox::Signal;
use crate::workshop::{NodeId, Underway};
use kernel::event::record::{SignalId, SignalKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Handback {
    Finished(Artifact),

    Stopped { claim: Claim, because: String },
}

impl Handback {
    #[must_use]
    pub fn of(claim: Claim, done_check_passed: bool, verifier: &str) -> Handback {
        match claim.clone().verified(done_check_passed, verifier) {
            Ok(artifact) => Handback::Finished(artifact),
            Err(refusal) => Handback::Stopped {
                claim,
                because: refusal.to_string(),
            },
        }
    }

    #[must_use]
    pub fn from_completion(claim: Claim, ending: &kernel::Completion, verifier: &str) -> Self {
        let because = match ending {
            kernel::Completion::Done(_) => return Self::of(claim, true, verifier),
            kernel::Completion::Limit => {
                "the run ended with a limit, an empty answer, or a refusal"
            }
            kernel::Completion::Cancelled => "the run was cancelled",
        };
        Self::Stopped {
            claim,
            because: because.to_owned(),
        }
    }

    #[must_use]
    pub fn unstarted(claim: Claim, refusal: &AxError) -> Handback {
        Handback::Stopped {
            claim,
            because: format!("it could not start: {refusal}; {}", refusal.recovery()),
        }
    }

    #[must_use]
    pub fn node(&self) -> &NodeId {
        match self {
            Handback::Finished(artifact) => artifact.node(),
            Handback::Stopped { claim, .. } => claim.node(),
        }
    }

    #[must_use]
    pub fn by(&self) -> &str {
        match self {
            Handback::Finished(artifact) => artifact.by(),
            Handback::Stopped { claim, .. } => claim.by(),
        }
    }

    #[must_use]
    pub fn in_workshop(mut self, workshop: Option<&Underway>, joined: Option<&FanIn>) -> Self {
        if let (Self::Stopped { claim, because }, Some(graph)) = (&mut self, workshop) {
            let done = joined
                .into_iter()
                .flat_map(FanIn::artifacts)
                .map(Artifact::node)
                .collect();
            for node in graph.waiting_for(claim.node(), &done) {
                because.push_str(&format!(
                    "\n{} waits for {} (owner: {}).",
                    node.write_domain().as_str(),
                    claim.node().as_str(),
                    node.owner()
                ));
            }
        }
        self
    }

    pub fn signal(&self, id: SignalId, to: Address, at: TimeMs) -> Result<Signal, AxError> {
        let body = match self {
            Handback::Finished(artifact) => HandbackBody::Finished {
                room: artifact.node().clone(),
                at: artifact.at().clone(),
                verified_by: artifact.verified_by().to_owned(),
                text: format!(
                    "{} finished its run.\nAccount: {}",
                    artifact.node().as_str(),
                    artifact.at()
                ),
            },
            Handback::Stopped { claim, because } => HandbackBody::Stopped {
                room: claim.node().clone(),
                at: claim.at().clone(),
                because: because.clone(),
                text: format!(
                    "No result was accepted from {} because {because}\nAccount: {}",
                    claim.node().as_str(),
                    claim.at()
                ),
            },
        };
        Signal::new(
            id,
            SignalKind::Thread,
            self.by().to_owned(),
            to,
            Version::FIRST,
            Payload::of(&body)?,
            at,
        )
    }

    pub fn from_signal(signal: &Signal) -> Result<Option<Handback>, AxError> {
        if !signal.payload().as_map().contains_key(HandbackBody::TAG) {
            return Ok(None);
        }
        let body: HandbackBody = signal.payload().read()?;
        let (room, at) = match &body {
            HandbackBody::Finished { room, at, .. } | HandbackBody::Stopped { room, at, .. } => {
                (room.clone(), at.clone())
            }
        };
        let Locator::Cas { hash, .. } = at else {
            return Err(AxError::failure(
                AxCode::WireMismatch,
                "read a handback",
                at.to_string(),
            )
            .with_recovery("a handback's account is a `cas:b3-…` locator; replay with the build that wrote this line"));
        };
        let claim = Claim::new(room, at.clone(), hash, signal.from().to_owned());
        match body {
            HandbackBody::Finished { verified_by, .. } => Ok(Some(Handback::Finished(
                claim.verified(true, &verified_by)?,
            ))),
            HandbackBody::Stopped { because, .. } => Ok(Some(Handback::Stopped { claim, because })),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "handback", rename_all = "snake_case")]
enum HandbackBody {
    Finished {
        #[serde(deserialize_with = "read_room")]
        room: NodeId,
        at: Locator,
        verified_by: String,
        text: String,
    },
    Stopped {
        #[serde(deserialize_with = "read_room")]
        room: NodeId,
        at: Locator,
        because: String,
        text: String,
    },
}

fn read_room<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<NodeId, D::Error> {
    let raw = String::deserialize(reader)?;
    NodeId::parse(&raw)
        .or_else(|_| Address::parse(&raw).map(|room| NodeId::for_room(&room)))
        .map_err(serde::de::Error::custom)
}

impl HandbackBody {
    const TAG: &'static str = "handback";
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
    use kernel::{B3Hash, Locator};

    fn claim(by: &str) -> Claim {
        let digest = B3Hash::digest(b"the account of a delegate");
        Claim::new(
            NodeId::parse("lab/helper").unwrap(),
            Locator::parse(&format!("cas:b3-{digest}")).unwrap(),
            digest,
            by.to_owned(),
        )
    }

    #[test]
    fn the_parent_receives_a_run_ending_and_a_locator_without_a_project_verdict() {
        let claim = claim("delegate");
        let at = claim.at().to_string();
        let back = Handback::of(claim, true, "city");
        let signal = back
            .signal(
                SignalId::parse("handback-4").unwrap(),
                Address::parse("lab/room1").unwrap(),
                TimeMs::new(94),
            )
            .unwrap();
        let text = signal.payload().as_map()["text"].as_str().unwrap();
        assert!(text.contains("lab/helper finished its run"), "{text}");
        assert_eq!(signal.from(), "delegate");
        assert!(text.contains(&at));
        assert!(!text.contains("finished the work"));
        assert_eq!(Handback::from_signal(&signal).unwrap(), Some(back));
    }

    #[test]
    fn a_limit_also_covers_a_refusal_and_cannot_certify_the_state_of_the_work() {
        let back = Handback::from_completion(claim("delegate"), &kernel::Completion::Limit, "city");
        let signal = back
            .signal(
                SignalId::parse("handback-5").unwrap(),
                Address::parse("lab/room1").unwrap(),
                TimeMs::new(95),
            )
            .unwrap();
        let text = signal.payload().as_map()["text"].as_str().unwrap();
        assert!(text.contains("lab/helper"), "{text}");
        assert_eq!(signal.from(), "delegate");
        for reason in ["limit", "empty answer", "refusal"] {
            assert!(text.contains(reason), "{text}");
        }
        assert!(!text.contains("did not finish the work"), "{text}");
        assert_eq!(Handback::from_signal(&signal).unwrap(), Some(back));
    }

    #[test]
    fn a_child_that_could_not_start_comes_back_stopped_with_the_refusal() {
        let refusal = AxError::failure(
            AxCode::ModelUnchosen,
            "choose the main model",
            "no model is chosen for this tag",
        )
        .with_recovery("pick a model for this tag");
        let back = Handback::unstarted(claim("lab/helper"), &refusal);
        let signal = back
            .signal(
                SignalId::parse("handback-5").unwrap(),
                Address::parse("lab/room1").unwrap(),
                TimeMs::new(95),
            )
            .unwrap();
        let text = signal.payload().as_map()["text"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(text.contains("E_MODEL_UNCHOSEN"), "{text}");
        assert!(text.contains("pick a model for this tag"), "{text}");
        assert_eq!(Handback::from_signal(&signal).unwrap(), Some(back));
    }

    #[test]
    fn handbacks_can_name_rooms_without_relaxing_branch_ids() {
        let body = |room: &str| {
            serde_json::json!({
                "handback": "finished", "room": room,
                "at": Locator::cas(B3Hash::digest(b"the account")),
                "text": "finished", "verified_by": "city",
            })
        };
        for room in [
            "lab/helper east",
            "lab/校对　东",
            "lab/helper%20east",
            "legacy:node",
        ] {
            let original = body(room);
            let back = serde_json::from_value::<HandbackBody>(original.clone()).unwrap();
            assert_eq!(serde_json::to_value(back).unwrap(), original);
        }
        for room in ["", "lab/a b ", "lab/a b/../here", "lab/a\tb", "lab/a b:bad"] {
            assert!(
                serde_json::from_value::<HandbackBody>(body(room)).is_err(),
                "{room}"
            );
        }
        assert!(NodeId::parse("lab/helper east").is_err());
        assert!(serde_json::from_value::<NodeId>(serde_json::json!("lab/helper east")).is_err());
    }
}
