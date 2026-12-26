// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::Locator;
use kernel::event::record::{RoadmapMoved, RoadmapStep};
use wire::{EventRecord, RunId};

use super::kinds::Evidence;
use super::prepared::LedgerAsk;

impl LedgerAsk {
    pub(super) fn evidence_answer(
        &self,
        run: RunId,
        before: Option<kernel::Seq>,
    ) -> Result<wire::EvidenceAnswer, kernel::AxError> {
        let page = self.run_history(run, before, wire::HISTORY_MAX)?;
        let items = page.records.iter().filter_map(evidence_in).collect();
        Ok(wire::EvidenceAnswer {
            run,
            before,
            items,
            earlier: page.earlier,
        })
    }
}

fn evidence_in(record: &EventRecord) -> Option<wire::EvidenceItem> {
    let map = record.data().as_map();
    let at = record.seq();
    match Evidence::of(record.kind()) {
        Evidence::ToolResult => {
            let result = map.get("result")?.as_object()?;
            let locator = Locator::parse(result.get("image")?.as_str()?).ok()?;
            Some(wire::EvidenceItem {
                at,
                kind: wire::EvidenceKind::Screenshot,
                locator,
                picture: picture_in(result),
            })
        }
        Evidence::Finished => {
            let RoadmapStep::Finished {
                evidence: locator, ..
            } = record.data().read::<RoadmapMoved>().ok()?.step
            else {
                return None;
            };
            Some(wire::EvidenceItem {
                at,
                kind: wire::EvidenceKind::Finished,
                locator,
                picture: None,
            })
        }
        Evidence::Nothing => None,
    }
}

fn picture_in(result: &serde_json::Map<String, serde_json::Value>) -> Option<wire::Picture> {
    let side = |name: &str| {
        result
            .get(name)
            .and_then(serde_json::Value::as_u64)
            .and_then(|held| u32::try_from(held).ok())
    };
    Some(wire::Picture {
        media_type: result.get("media_type")?.as_str()?.to_owned(),
        width: side("width")?,
        height: side("height")?,
    })
}
