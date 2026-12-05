// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeMap;

use kernel::{RunId, SecretRef, Seq, TimeMs};
use wire::{PrivacyControl, PrivacyCurrent, PrivacyValue, PrivacyWindows};

use super::super::fault::{ReadFault, WriteFault};
use super::super::state::fixtures::{dword, owner};
use super::super::target::{RawValue, Reading};
use super::*;

#[derive(Default)]
struct World {
    values: BTreeMap<PrivacyControl, Snapshot>,
    foreign: bool,
    not_windows: bool,
    identities: usize,
    reads: usize,
    writes: usize,

    on_identity: Option<Box<dyn FnOnce() + Send>>,
}

#[derive(Clone, Default)]
struct TestMachine(Arc<Mutex<World>>);

impl TestMachine {
    fn world(&self) -> MutexGuard<'_, World> {
        self.0.lock().unwrap()
    }
}

impl accounting::Clock for TestMachine {
    fn now(&self) -> Result<TimeMs, AxError> {
        Ok(TimeMs::new(1_000))
    }
}

impl Host for TestMachine {
    type Identity = ();

    fn identity(&mut self) -> Result<(), AxError> {
        let hook = {
            let mut world = self.world();
            world.identities += 1;
            world.on_identity.take()
        };
        if let Some(hook) = hook {
            hook();
        }
        Ok(())
    }

    fn owner(&mut self, _: Option<&SecretRef>, (): &()) -> Result<SecretRef, AxError> {
        if self.world().foreign {
            Err(AxError::failure(
                AxCode::ConfigInvalid,
                "verify privacy owner",
                "another identity",
            )
            .with_recovery("fixture"))
        } else {
            Ok(owner())
        }
    }

    fn read(&mut self, control: PrivacyControl) -> Result<Reading, ReadFault> {
        let mut world = self.world();
        world.reads += 1;
        Ok(Reading {
            value: world
                .values
                .get(&control)
                .cloned()
                .unwrap_or(Snapshot::Registry(RawValue::Absent)),
            key_existed: true,
        })
    }

    fn write(&mut self, control: PrivacyControl, value: &Snapshot) -> Result<(), WriteFault> {
        let mut world = self.world();
        world.writes += 1;
        world.values.insert(control, value.clone());
        Ok(())
    }
}

impl Machine for TestMachine {
    fn facts(&mut self) -> PrivacyHost {
        if self.world().not_windows {
            PrivacyHost::NotWindows
        } else {
            PrivacyHost::Windows(PrivacyWindows {
                edition_id: "Professional".to_owned(),
                edition: Some(wire::PrivacyEdition::Pro),
                build: "26100.1".to_owned(),
                display_version: Some("24H2".to_owned()),
            })
        }
    }
}

type Fixture = (tempfile::TempDir, TestMachine, Arc<Service<TestMachine>>);

fn served() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let machine = TestMachine::default();
    let made = machine.clone();
    let path = accounting::home::Home::at(dir.path()).privacy_history();
    let service = Arc::new(Service::new(move || made.clone(), path));
    (dir, machine, service)
}

fn idem(n: u64) -> IdemKey {
    IdemKey::derive(&RunId::CITY, Seq::FIRST, &n.to_le_bytes())
}

const CONTROL: PrivacyControl = PrivacyControl::StartLaunchTracking;

fn apply(expected: PrivacyValue) -> PrivacyAction {
    PrivacyAction::Apply {
        control: CONTROL,
        expected,
    }
}

fn run(service: &Service<TestMachine>, action: PrivacyAction, idem: IdemKey) {
    let operation = service.accept(action, idem).unwrap().unwrap();
    service.perform(operation);
}

fn result(service: &Service<TestMachine>, idem: IdemKey) -> PrivacyResult {
    let answer = service.answer();
    let outcome = answer.outcomes.iter().find(|outcome| outcome.idem == idem);
    outcome.unwrap().result.clone()
}

#[test]
fn only_the_owning_account_is_shown_a_recorded_value() {
    let (_dir, machine, service) = served();
    machine.world().values.insert(CONTROL, dword(1));
    run(&service, apply(PrivacyValue::Dword { number: 1 }), idem(1));
    assert_eq!(
        result(&service, idem(1)),
        PrivacyResult::Applied { operation: 1 }
    );

    let mine = service.answer();
    let PrivacyHistory::Disclosed { owned, unresolved } = &mine.history else {
        panic!("the owner is shown the history: {:?}", mine.history);
    };
    assert_eq!(unresolved, &None);
    let found: Vec<_> = owned
        .iter()
        .map(|intent| (intent.control, &intent.original))
        .collect();
    assert_eq!(found, [(CONTROL, &PrivacyValue::Dword { number: 1 })]);

    machine.world().foreign = true;
    let theirs = service.answer();
    assert!(matches!(theirs.history, PrivacyHistory::Withheld { .. }));
    let entry = theirs
        .controls
        .iter()
        .find(|entry| entry.control == CONTROL)
        .unwrap();
    assert_eq!(
        entry.current,
        PrivacyCurrent::Read {
            value: PrivacyValue::Dword { number: 0 }
        }
    );
}
