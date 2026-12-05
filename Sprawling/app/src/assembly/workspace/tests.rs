// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![cfg(target_os = "linux")]

use std::fs;

use wire::WorkspaceInfo;

use super::*;

struct Library {
    _volume: tempfile::TempDir,
    city: PathBuf,
    root: PathBuf,
}

impl Library {
    fn temporary() -> Self {
        let volume = tempfile::tempdir().unwrap();
        let city = volume.path().canonicalize().unwrap().join("city");
        let root = volume.path().join("papers");
        fs::create_dir_all(city.join(kernel::RESERVED_PREFIX)).unwrap();
        fs::create_dir_all(root.join("Archive")).unwrap();
        Self {
            _volume: volume,
            city,
            root,
        }
    }

    fn register(&self, registry: &mut Registry) -> WorkspaceInfo {
        match request(
            registry,
            WorkspaceRequest::Register {
                root: self.root.display().to_string(),
            },
        )
        .unwrap()
        {
            WorkspaceReply::Registered(info) => info,
            _ => panic!("expected a registration reply"),
        }
    }
}

fn request(registry: &mut Registry, request: WorkspaceRequest) -> Result<WorkspaceReply, AxError> {
    registry.act(WorkspaceOperation::Request(request), TimeMs::new(1_234))
}

#[tokio::test]
async fn workspace_native_watch_wakes_for_renames_without_reenumerating() {
    let fixture = Library::temporary();
    let from = fixture.root.join("before.md");
    fs::write(&from, b"a note").unwrap();
    let mut registry = Registry::new(fixture.city.clone());
    let workspace = fixture.register(&mut registry).id;
    let page = registry.list(workspace, "", None).unwrap();
    let revision = page
        .revision
        .expect("inotify accepts the open scoped directory");
    let mut signal = registry
        .observe(workspace, "", revision.clone())
        .unwrap()
        .observed
        .unwrap();
    assert_eq!(signal.borrow().as_ref(), Some(&revision));
    fs::rename(from, fixture.root.join("after.md")).unwrap();
    let received = tokio::time::timeout(
        std::time::Duration::from_secs(3),
        signal.wait_for(|new| new.as_ref() != Some(&revision)),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(received.is_some());
    drop(received);
    assert!(
        registry
            .list(workspace, "", None)
            .unwrap()
            .entries
            .iter()
            .any(|entry| entry.name == "after.md")
    );
}
