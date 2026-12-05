// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::*;

#[test]
fn a_city_opens_past_an_ignorable_line_from_a_newer_vocabulary() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let segment = storage::ledger_segments_at(&report.ledger_dir)
        .unwrap()
        .pop()
        .unwrap();
    let mut bytes = std::fs::read(&segment).unwrap();
    let lines: Vec<&[u8]> = bytes
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .collect();
    let future = format!(
        "{{\"v\":1,\"run\":\"00000000-0000-0000-0000-000000000000\",\"seq\":{},\
         \"prev\":\"{}\",\"t\":0,\"who\":\"city\",\"kind\":\"kind_from_the_future\",\
         \"data\":{{}},\"ig\":true}}\n",
        lines.len(),
        kernel::ledger::chain_hash(lines.last().unwrap())
    );
    bytes.extend_from_slice(future.as_bytes());
    std::fs::write(&segment, &bytes).unwrap();

    let views = crate::views::Views::rebuild(&report.ledger_dir).map(|_| ());
    let standing = Standing::fold(&report.ledger_dir).map(|_| ());
    assert_eq!((views, standing), (Ok(()), Ok(())));
}
