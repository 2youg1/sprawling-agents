// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use openmls::prelude::{LeafNodeParameters, MlsGroupCreateConfig};

use super::*;
use crate::group::storage::Provider;

#[test]
fn returning_reader_uses_a_new_welcome_and_preserves_verified_history() -> Result<(), Box<dyn Error>>
{
    for apply_removal in [false, true] {
        check_readmission(apply_removal)?;
    }
    Ok(())
}

fn check_readmission(apply_removal: bool) -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let secret = SecretString::from("synthetic returning-reader Project");
    let bob_path = directory.path().join("bob.db");
    let trust = LocalProjectTrust::in_test_directory(&directory.path().join("independent"))?;
    let mut alice = ProjectStore::create(&directory.path().join("alice.db"), &secret)?;
    let mut other = enroll(&mut alice, &directory.path().join("other.db"), &secret)?;
    let mut bob = enroll(&mut alice, &bob_path, &secret)?;
    bob.establish_trust(&trust)?;
    let [alice_key, bob_key, other_key] = [alice.device(), bob.device(), other.device()];
    let (mut pending, request) = bob.prepare_membership_roster(PublicationTime(5))?;
    let roster = alice.answer_membership_roster(&request, PublicationTime(6))?;
    bob.apply_membership_roster(
        pending.review(&roster, PublicationTime(7))?,
        PublicationTime(8),
    )?;
    assert!(bob.verified_members()?.contains(&other_key));
    let mut owner = alice.create_reader_group()?;
    let route = owner.group();
    let initial = alice.add_group_reader(&mut owner, bob_key, &bob.create_reader_key_package()?)?;
    let plan = bob.create_plan("Reader-side Project")?;
    let page = bob
        .create_page(plan.id, "Reader-side page", [alice_key, bob_key].into())?
        .id;
    assert_eq!(
        bob.accept_reader_welcome_for_page(page, alice_key, &initial.welcome)?,
        route
    );
    bob.attach_page_group(page, route)?;
    let (request, _) = publish(&mut alice, &[alice_key, bob_key], "Before removal", route)?;
    let mut relay = Relay::default();
    send(&mut alice, &mut bob, (route, request), &mut relay)?;
    let envelope = relay.0.first().ok_or("missing delivery before removal")?;
    let mut proof = current(&mut bob, &mut alice, route)?;
    bob.receive_page_group_note(page, envelope, &mut proof)?
        .ok_or("missing verified note before removal")?;

    let removal = alice.remove_group_reader(&mut owner, bob_key)?;
    if apply_removal {
        bob.accept_reader_commit(route, removal)?;
    }
    assert!(matches!(
        current(&mut bob, &mut alice, route),
        Err(GroupError::NotReader | GroupError::StaleCheckpoint)
    ));

    let package = bob.create_reader_key_package()?;
    let stale = alternate_welcome(&mut alice, route, &package, 0)?;
    let wrong_owner = alternate_welcome(&mut other, route, &package, 3)?;
    let exact = alice.add_group_reader(&mut owner, bob_key, &package)?;
    let previous = directory.path().join("old.db");
    snapshot(&bob_path, &previous)?;
    drop(bob);
    let mut cache = ProjectStore::open(&bob_path, &secret)?;
    assert!(matches!(
        cache.accept_reader_welcome_for_page(page, alice_key, &exact.welcome),
        Err(GroupError::Store(StoreError::AuthorityRequired))
    ));
    drop(cache);

    let mut bob = ProjectStore::open_with_trust(&bob_path, &secret, &trust)?;
    assert!(matches!(
        bob.accept_reader_welcome_for_page(page, alice_key, &initial.welcome),
        Err(GroupError::InvalidWire)
    ));
    assert!(matches!(
        bob.accept_reader_welcome_for_page(page, alice_key, &stale),
        Err(GroupError::InvalidWire)
    ));
    let mut invalid = exact.welcome.clone();
    let last = invalid.last_mut().ok_or("empty Welcome")?;
    *last ^= 1;
    assert!(matches!(
        bob.accept_reader_welcome_for_page(page, alice_key, &invalid),
        Err(GroupError::InvalidWire)
    ));
    assert!(matches!(
        bob.accept_reader_welcome_for_page(page, other_key, &wrong_owner),
        Err(GroupError::WrongOwner)
    ));
    assert_eq!(bob.group_for_page(page)?, Some(route));
    assert_eq!(
        bob.cached_page_notes(page, 100)?
            .first()
            .map(|note| note.body.as_str()),
        Some("Before removal")
    );
    assert_eq!(
        bob.accept_reader_welcome_for_page(page, alice_key, &exact.welcome)?,
        route
    );
    assert!(matches!(
        bob.accept_reader_welcome_for_page(page, alice_key, &exact.welcome),
        Err(GroupError::InvalidWire)
    ));
    assert_eq!(
        bob.cached_page_notes(page, 100)?
            .first()
            .map(|note| note.body.as_str()),
        Some("Before removal")
    );

    let (request, _) = publish(
        &mut alice,
        &[alice_key, bob_key],
        "After readmission",
        route,
    )?;
    let mut relay = Relay::default();
    send(&mut alice, &mut bob, (route, request), &mut relay)?;
    let envelope = relay
        .0
        .first()
        .ok_or("missing delivery after readmission")?;
    let mut absent = GroupFreshness::missing(alice_key);
    assert!(matches!(
        bob.receive_page_group_note(page, envelope, &mut absent),
        Err(GroupError::StaleCheckpoint)
    ));
    let mut proof = current(&mut bob, &mut alice, route)?;
    let note = bob
        .receive_page_group_note(page, envelope, &mut proof)?
        .ok_or("missing verified note after readmission")?;
    assert_eq!(note.body, "After readmission");
    drop(bob);
    assert!(matches!(
        ProjectStore::open_with_trust(&previous, &secret, &trust),
        Err(StoreError::TrustMismatch)
    ));
    let bob = ProjectStore::open_with_trust(&bob_path, &secret, &trust)?;
    assert_eq!(bob.cached_page_notes(page, 100)?.len(), 2);
    Ok(())
}

fn alternate_welcome(
    apparent_owner: &mut ProjectStore,
    route: GroupRef,
    package: &[u8],
    advances: usize,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let provider = Provider::new()?;
    let (_tx, _, device) = apparent_owner.capability_transaction()?;
    let mut group = MlsGroup::new_with_group_id(
        &provider,
        &DeviceSigner(device),
        &MlsGroupCreateConfig::builder()
            .ciphersuite(cipher_suite()?)
            .use_ratchet_tree_extension(true)
            .build(),
        route.mls_id(),
        credential(device.public_key()),
    )?;
    for _ in 0..advances {
        group.self_update(
            &provider,
            &DeviceSigner(device),
            LeafNodeParameters::default(),
        )?;
        group.merge_pending_commit(&provider)?;
    }
    let package = KeyPackageIn::tls_deserialize_exact(package)?
        .validate(provider.crypto(), ProtocolVersion::Mls10)?;
    let (_, welcome, _) = group.add_members(&provider, &DeviceSigner(device), &[package])?;
    Ok(to_wire(&welcome)?)
}
