// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![cfg(feature = "conformance")]

use super::*;
use crate::event::Payload;
use crate::locator::B3Hash;

#[test]
fn the_model_suite_passes_an_answering_adapter_and_bites_one_that_cannot_see() {
    struct Scripted {
        sees_pictures: bool,
    }
    impl Model for Scripted {
        fn call(&mut self, req: &ModelRequest) -> Result<ModelReturn, AxError> {
            let pictured = req.chat.messages.iter().any(|message| {
                message
                    .content
                    .iter()
                    .any(|block| matches!(block, ContentBlock::Image(_)))
            });
            assert!(self.sees_pictures || !pictured, "no arm for a picture");
            Ok(ModelReturn::bare(Payload::empty(), Vec::new()))
        }
    }
    let benign = ModelRequest {
        policy: BuildingPolicy::default(),
        segments: [B3Hash::digest(b"a"); 4],
        chat: ChatRequest::empty("m", Ceiling::new(64).unwrap()),
    };
    conformance::assert_model_conformance(
        &mut Scripted {
            sees_pictures: true,
        },
        &benign,
    );
    let blind = std::panic::catch_unwind(|| {
        conformance::assert_model_conformance(
            &mut Scripted {
                sees_pictures: false,
            },
            &benign,
        );
    });
    assert!(blind.is_err(), "the suite must reach the picture round");
}
