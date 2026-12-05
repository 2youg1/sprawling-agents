// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::plan::Processor;
use super::{MODULE, notice};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Did {
    #[cfg_attr(
        not(windows),
        expect(
            dead_code,
            reason = "only Windows takes the process into a job whose affinity limit this is"
        )
    )]
    Pinned {
        group: u16,
        mask: u64,
        runs: runtime::backlog::RunAffinity,
    },

    #[cfg_attr(
        not(target_os = "linux"),
        expect(dead_code, reason = "only Linux answers with a taskset list")
    )]
    External {
        list: String,
    },

    Nothing {
        reason: String,
    },
}

static TAKEN: std::sync::OnceLock<Did> = std::sync::OnceLock::new();

#[cfg(windows)]
static JOB: std::sync::OnceLock<win32job::Job> = std::sync::OnceLock::new();

pub(crate) fn take(seats: &[Processor]) -> Did {
    let did = TAKEN.get_or_init(|| acted(seats)).clone();
    if !matches!(did, Did::Pinned { .. }) {
        notice(
            MODULE,
            &format!(
                "[core] placement = \"pinned\": {}",
                words(&did, seats.len())
            ),
        );
    }
    did
}

pub(crate) fn run_affinity() -> runtime::backlog::RunAffinity {
    match TAKEN.get() {
        Some(Did::Pinned { runs, .. }) => *runs,
        Some(Did::External { .. } | Did::Nothing { .. }) | None => {
            runtime::backlog::RunAffinity::Os
        }
    }
}

pub(crate) fn clause(seats: &[Processor]) -> String {
    let did = match TAKEN.get() {
        Some(did) => did.clone(),
        None => would(seats),
    };
    words(&did, seats.len())
}

fn words(did: &Did, cores: usize) -> String {
    match did {
        Did::Pinned { .. } => format!(
            "hard affinity: the process is held to the {cores} planned cores by a Job Object"
        ),
        Did::External { list } => format!(
            "hard affinity: start the binary under `taskset -c {list}`; this arm sets nothing inside the process"
        ),
        Did::Nothing { reason } => format!("hard affinity: nothing is pinned ({reason})"),
    }
}

#[cfg(windows)]
fn acted(seats: &[Processor]) -> Did {
    let (group, mask, runs) = match would(seats) {
        Did::Pinned { group, mask, runs } => (group, mask, runs),
        external @ Did::External { .. } | external @ Did::Nothing { .. } => return external,
    };
    let Ok(wide) = usize::try_from(mask) else {
        return Did::Nothing {
            reason: "the plan's mask does not fit this build's word".to_owned(),
        };
    };
    let mut info = win32job::ExtendedLimitInfo::default();
    info.limit_affinity(wide).limit_silent_breakaway_ok();
    let job = match win32job::Job::create_with_limit_info(&info) {
        Ok(job) => job,
        Err(err) => {
            return Did::Nothing {
                reason: format!("a job with that affinity limit was refused ({err})"),
            };
        }
    };
    if let Err(err) = job.assign_current_process() {
        return Did::Nothing {
            reason: format!("this process could not join the job ({err})"),
        };
    }
    if JOB.set(job).is_err() {
        return Did::Nothing {
            reason: "the process was already taken".to_owned(),
        };
    }
    if runs == runtime::backlog::RunAffinity::Os {
        notice(
            MODULE,
            "[core] placement = \"pinned\": no remaining processors for run affinity",
        );
    }
    Did::Pinned { group, mask, runs }
}

#[cfg(not(windows))]
fn acted(seats: &[Processor]) -> Did {
    would(seats)
}

fn would(seats: &[Processor]) -> Did {
    if seats.is_empty() {
        return Did::Nothing {
            reason: "the plan leaves every processor to the operating system".to_owned(),
        };
    }
    #[cfg(windows)]
    {
        let group = match desktop_ffi::cpu::thread_group() {
            Ok(group) => group,
            Err(err) => {
                return Did::Nothing {
                    reason: format!("this thread's processor group is unreadable ({err:?})"),
                };
            }
        };

        let mask = seats
            .iter()
            .filter(|seat| seat.group == group.group)
            .filter_map(|seat| 1_u64.checked_shl(seat.number))
            .fold(0, |mask, bit| mask | bit)
            & group.mask;
        if mask == 0 {
            return Did::Nothing {
                reason: "the plan names no processor of this thread's group".to_owned(),
            };
        }
        Did::Pinned {
            group: group.group,
            mask,
            runs: remaining(group.mask, mask),
        }
    }
    #[cfg(target_os = "linux")]
    {
        Did::External {
            list: seats
                .iter()
                .map(|seat| seat.number.to_string())
                .collect::<Vec<_>>()
                .join(","),
        }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Did::Nothing {
            reason: "this platform has no hard-affinity call".to_owned(),
        }
    }
}

#[cfg(windows)]
fn remaining(available: u64, core: u64) -> runtime::backlog::RunAffinity {
    match usize::try_from(available & !core) {
        Ok(mask) => match std::num::NonZeroUsize::new(mask) {
            Some(mask) => runtime::backlog::RunAffinity::Mask(mask),
            None => runtime::backlog::RunAffinity::Os,
        },
        Err(_beyond) => runtime::backlog::RunAffinity::Os,
    }
}
