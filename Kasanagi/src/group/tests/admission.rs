// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use crate::project_store::BackupNotes;

use super::*;

#[test]
fn owner_reopens_before_first_welcome_is_shared() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let trust = LocalProjectTrust::in_test_directory(&directory.path().join("authority"))?;
    let passphrase = SecretString::from("synthetic Project restart fixture");
    let path = directory.path().join("owner.db");
    let mut alice = ProjectStore::create(&path, &passphrase)?;
    let mut bob = enroll(&mut alice, &directory.path().join("peer.db"), &passphrase)?;
    let carol = enroll(
        &mut alice,
        &directory.path().join("different.db"),
        &passphrase,
    )?;
    let bob_key = bob.device();
    let alice_key = alice.device();
    let plan = alice.create_plan("Membership restart")?;
    let page = alice.create_page(
        plan.id,
        "Current reader group",
        [alice_key].into_iter().collect(),
    )?;
    let (route, exact) = {
        let mut owner = alice.create_reader_group()?;
        let route = owner.group();
        alice.attach_page_group(page.id, route)?;
        let exact =
            alice.add_group_reader(&mut owner, bob_key, &bob.create_reader_key_package()?)?;
        (route, exact)
    };
    assert!(matches!(
        alice.recover_group_admission(route, bob_key),
        Err(GroupError::Store(StoreError::AuthorityRequired))
    ));
    alice.establish_trust(&trust)?;
    let archive = directory.path().join("current-archive");
    alice.export_backup(&archive, &passphrase, BackupNotes::Exclude)?;
    drop(alice);
    let mut cache = ProjectStore::restore_backup(
        &archive,
        &directory.path().join("restored.db"),
        &passphrase,
        &passphrase,
    )?;
    assert!(matches!(
        cache.recover_group_admission(route, bob_key),
        Err(GroupError::Store(StoreError::AuthorityRequired))
    ));
    let mut alice = ProjectStore::open_with_trust(&path, &passphrase, &trust)?;
    assert_eq!(alice.group_for_page(page.id)?, Some(route));
    let (_, challenge) = alice.prepare_checkpoint_exchange(route, bob_key, PublicationTime(20))?;
    assert!(matches!(
        bob.answer_checkpoint_exchange(&challenge),
        Err(GroupError::MissingGroup)
    ));
    assert!(
        alice
            .recover_group_admission(route, carol.device())?
            .is_none()
    );
    for _ in 0..2 {
        let retry = alice
            .recover_group_admission(route, bob_key)?
            .ok_or("recover exact Welcome")?;
        assert_eq!(retry.welcome, exact.welcome);
        assert_eq!(retry.commit, exact.commit);
    }
    let recovered = alice
        .recover_group_admission(route, bob_key)?
        .ok_or("recover first Welcome")?;
    assert_eq!(
        bob.accept_reader_welcome(alice_key, &recovered.welcome)?,
        route
    );
    assert!(matches!(
        bob.recover_group_admission(route, bob_key),
        Err(GroupError::WrongOwner)
    ));
    let mut proof = current(&mut alice, &mut bob, route)?;
    let owner = alice.resume_group_owner(route, &mut proof)?;
    assert_eq!(owner.epoch(), 1);
    alice.remove_member(bob_key)?;
    assert!(matches!(
        alice.recover_group_admission(route, bob_key),
        Err(GroupError::UnverifiedMember)
    ));
    Ok(())
}

#[test]
fn owner_recovery_is_limited_to_exact_current_group_reader_and_epoch() -> Result<(), Box<dyn Error>>
{
    let directory = tempfile::tempdir()?;
    let trust = LocalProjectTrust::in_test_directory(&directory.path().join("authority"))?;
    let passphrase = SecretString::from("synthetic membership turnover");
    let path = directory.path().join("owner.db");
    let mut alice = ProjectStore::create_with_trust(&path, &passphrase, &trust)?;
    let mut bob = enroll(&mut alice, &directory.path().join("peer.db"), &passphrase)?;
    let mut carol = enroll(
        &mut alice,
        &directory.path().join("different.db"),
        &passphrase,
    )?;
    let [alice_key, bob_key, carol_key] = [alice.device(), bob.device(), carol.device()];
    let mut owner = alice.create_reader_group()?;
    let other = alice.create_reader_group()?.group();
    let route = owner.group();
    let first_key_package = bob.create_reader_key_package()?;
    let first = alice.add_group_reader(&mut owner, bob_key, &first_key_package)?;
    let old_archive = directory.path().join("earlier.db");
    snapshot(&path, &old_archive)?;
    assert!(alice.recover_group_admission(other, bob_key)?.is_none());
    alice.remove_group_reader(&mut owner, bob_key)?;
    assert!(alice.recover_group_admission(route, bob_key)?.is_none());
    assert!(matches!(
        alice.add_group_reader(&mut owner, bob_key, &first_key_package),
        Err(GroupError::RequestConflict)
    ));
    let second = alice.add_group_reader(&mut owner, bob_key, &bob.create_reader_key_package()?)?;
    let recovered = alice
        .recover_group_admission(route, bob_key)?
        .ok_or("current readmission")?;
    assert_ne!(recovered.welcome, first.welcome);
    assert_eq!(recovered.welcome, second.welcome);
    assert_eq!(recovered.commit, second.commit);
    assert_eq!(
        bob.accept_reader_welcome(alice_key, &recovered.welcome)?,
        route
    );
    let next =
        alice.add_group_reader(&mut owner, carol_key, &carol.create_reader_key_package()?)?;
    assert!(alice.recover_group_admission(route, bob_key)?.is_none());
    let recovered = alice
        .recover_group_admission(route, carol_key)?
        .ok_or("latest reader Welcome")?;
    assert_eq!(recovered.commit, next.commit);
    assert_eq!(recovered.welcome, next.welcome);
    bob.accept_reader_commit(route, recovered.commit)?;
    assert_eq!(
        carol.accept_reader_welcome(alice_key, &recovered.welcome)?,
        route
    );
    drop(alice);
    assert!(matches!(
        ProjectStore::open_with_trust(&old_archive, &passphrase, &trust),
        Err(StoreError::TrustMismatch)
    ));
    Ok(())
}
