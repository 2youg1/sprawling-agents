// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code"
)]

use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use super::Cgroups;
use crate::backlog::ceiling::{Mark, verdict};
use crate::{Ceiling, Shares};

static ROOTS: AtomicU64 = AtomicU64::new(0);

struct FakeRoot(PathBuf);

impl FakeRoot {
    fn delegated() -> FakeRoot {
        let root = FakeRoot::fresh();
        for name in ["cgroup.procs", "cgroup.subtree_control"] {
            std::fs::write(root.path().join(name), "").unwrap();
        }
        root
    }

    fn fresh() -> FakeRoot {
        let path = std::env::temp_dir().join(format!(
            "sprawling-cgroup-{}-{}",
            std::process::id(),
            ROOTS.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        FakeRoot(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for FakeRoot {
    fn drop(&mut self) {
        if let Err(kept) = std::fs::remove_dir_all(&self.0) {
            eprintln!(
                "the fake cgroup root stayed at {}: {kept}",
                self.0.display()
            );
        }
    }
}

#[test]
fn the_oom_line_alone_tells_a_hit_from_a_reclaim() {
    let root = FakeRoot::delegated();
    let run = kernel::RunId::from_bytes([10; 16]);
    let limit = NonZeroU64::new(64 << 20).unwrap();
    let events = root.path().join(format!("run-{run}/memory.events"));
    std::fs::create_dir_all(events.parent().unwrap()).unwrap();
    std::fs::write(&events, "low 0\nhigh 0\nmax 0\noom 0\noom_kill 0\n").unwrap();
    let mut cgroups = Cgroups::adopt(root.path(), 4242);
    let mark = cgroups.enter(run, 111, Shares::CpuAndMemory { limit });
    assert_eq!(mark, Mark::Watching { limit, before: 0 });

    std::fs::write(&events, "low 0\nhigh 0\nmax 4\noom 0\noom_kill 0\n").unwrap();
    assert_eq!(verdict(mark, cgroups.refusals(run)), None);

    std::fs::write(&events, "low 0\nhigh 0\nmax 5\noom 1\noom_kill 1\n").unwrap();
    assert_eq!(
        verdict(mark, cgroups.refusals(run)),
        Some(Ceiling::Hit { limit })
    );

    std::fs::remove_file(&events).unwrap();
    assert_eq!(
        verdict(mark, cgroups.refusals(run)),
        Some(Ceiling::Unread { limit })
    );
}
