// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::float_arithmetic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use crate::worker::fixture::*;
use crate::worker::*;

type Row = (String, String, u64);

type Prefixes = Arc<Mutex<Vec<Vec<Row>>>>;

fn watch(worker: &mut RunWorker, seen: &Prefixes) {
    let seen = Arc::clone(seen);
    worker.observe(Box::new(move |record: &EventRecord| {
        if record.kind() != EventKind::PromptAssembled {
            return;
        }
        let rows = record
            .data()
            .as_map()
            .get("segments")
            .and_then(serde_json::Value::as_array)
            .map(|rows| rows.iter().filter_map(row_of).collect())
            .unwrap_or_default();
        seen.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(rows);
    }));
}

fn row_of(row: &serde_json::Value) -> Option<Row> {
    Some((
        row.get("slot")?.as_str()?.to_owned(),
        row.get("hash")?.as_str()?.to_owned(),
        row.get("len")?.as_u64()?,
    ))
}

fn bytes_of(city_root: &std::path::Path, rows: &[Row]) -> BTreeMap<String, Vec<u8>> {
    let store = storage::Cas::open(&kernel::layout::CityLayout::new(city_root).cas()).unwrap();
    rows.iter()
        .map(|(slot, hash, _)| {
            let hash: kernel::B3Hash =
                serde_json::from_value(serde_json::Value::String(hash.clone())).unwrap();
            (slot.clone(), store.get(&hash).unwrap())
        })
        .collect()
}

fn ask(addr: &Address, effort: Option<kernel::Effort>, key: &[u8]) -> wire::Command {
    wire::Command::Dispatch {
        addr: addr.clone(),
        task: "write one line".to_owned(),
        goal: "the line is written".to_owned(),
        policy: kernel::RunPolicy::of(kernel::Mode::Work),
        idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, key),
        session: None,
        resume: None,
        images: Vec::new(),
        effort,
        model: None,
    }
}

fn choose(worker: &mut RunWorker, model: &str, key: &[u8]) {
    worker
        .handle(wire::Command::SelectModel {
            endpoint: wire::ProviderName::parse("house").unwrap(),
            model: model.to_owned(),
            tag: kernel::ModelTag::Main,
            context_tokens: kernel::Window::new(32_768),
            max_output_tokens: kernel::Ceiling::new(4_096),
            input: None,
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, key),
        })
        .unwrap();
}

fn open_lab(dir: &std::path::Path) {
    crate::worker::fixture::init_city(dir).unwrap();
    city::create_building(
        dir,
        &Address::parse("lab").unwrap(),
        city::BuildingTemplate::Minimal,
    )
    .unwrap();
}

mod model;
mod shape;
