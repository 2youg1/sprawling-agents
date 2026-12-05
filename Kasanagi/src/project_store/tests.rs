// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;
use std::fs;

use super::*;
const MARKER: &str = "请在闭馆前归还借来的雨伞。";

#[test]
fn encrypted_projects_preserve_device_and_refuse_wrong_keys() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
    let a_path = dir.path().join("a.kasanagi");
    let b_path = dir.path().join("b.kasanagi");
    let a_secret = SecretString::from("第一组的 ' 测试口令");
    let b_secret = SecretString::from("第二组测试口令");
    let mut a = ProjectStore::create(&a_path, &a_secret)?;
    let mut b = ProjectStore::create(&b_path, &b_secret)?;
    let a_project = a.project();
    let a_device = a.device();
    assert_ne!(a_project, b.project());
    assert_ne!(a_device, b.device());
    assert!(matches!(
        ProjectStore::open(&a_path, &a_secret),
        Err(StoreError::Busy)
    ));
    assert!(matches!(
        ProjectStore::create(&a_path, &a_secret),
        Err(StoreError::Exists)
    ));

    let plan = a.create_plan(MARKER)?;
    assert!(matches!(
        b.list_pages(plan.id),
        Err(StoreError::WrongProject)
    ));
    let other_plan = b.create_plan("只在另一个 Project 中保存")?;
    let page = a.create_page(plan.id, MARKER, BTreeSet::from([a_device]))?;
    let paragraph = a.add_paragraph(page.id, MARKER)?;
    let draft = a.create_draft(paragraph.anchor, MARKER)?;
    for file in [&a_path, &dir.path().join("a.kasanagi-wal")] {
        let bytes = fs::read(file).map_err(|_| StoreError::Storage)?;
        assert!(!bytes.is_empty());
        assert!(
            !bytes
                .windows(MARKER.len())
                .any(|window| window == MARKER.as_bytes())
        );
        assert!(!bytes.starts_with(b"SQLite format 3\0"));
    }
    drop(a);

    assert!(matches!(
        ProjectStore::open(&a_path, &b_secret),
        Err(StoreError::BadPassphraseOrFormat)
    ));
    assert!(matches!(
        ProjectStore::open_expected(&a_path, &a_secret, b.project()),
        Err(StoreError::WrongProject)
    ));
    let reopened = ProjectStore::open_expected(&a_path, &a_secret, a_project)?;
    assert_eq!(reopened.device(), a_device);
    assert_eq!(reopened.device().fingerprint(), a_device.fingerprint());
    assert_eq!(reopened.load_draft(draft.id)?.body, MARKER);
    assert_eq!(reopened.get_paragraph(paragraph.anchor)?.body, MARKER);
    drop(reopened);

    let recovered_path = dir.path().join("recovered.kasanagi");
    fs::copy(&a_path, &recovered_path).map_err(|_| StoreError::Storage)?;
    let recovered = ProjectStore::open_expected(&recovered_path, &a_secret, a_project)?;
    assert_eq!(recovered.device(), a_device);
    assert_eq!(recovered.load_draft(draft.id)?.body, MARKER);
    assert!(matches!(
        recovered.list_pages(other_plan.id),
        Err(StoreError::WrongProject)
    ));
    Ok(())
}
