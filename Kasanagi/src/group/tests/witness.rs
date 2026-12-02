// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn disconnected_readers_cannot_prove_freshness_after_owner_removes_a_reader()
-> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let passphrase = SecretString::from("independent project fixture");
    let mut alice = ProjectStore::create(&directory.path().join("alice.db"), &passphrase)?;
    let mut bob = enroll(&mut alice, &directory.path().join("bob.db"), &passphrase)?;
    let mut dana = enroll(&mut alice, &directory.path().join("dana.db"), &passphrase)?;
    let mut carol = enroll(&mut alice, &directory.path().join("carol.db"), &passphrase)?;
    let [alice_key, bob_key, dana_key, carol_key] =
        [alice.device(), bob.device(), dana.device(), carol.device()];
    let readers = [alice_key, bob_key, dana_key, carol_key];
    for member in [&mut bob, &mut dana, &mut carol] {
        let (mut pending, query) = member.prepare_membership_roster(PublicationTime(8))?;
        let answer = alice.answer_membership_roster(&query, PublicationTime(9))?;
        let preview = pending.review(&answer, PublicationTime(10))?;
        assert_eq!(preview.members(), &readers.into_iter().collect());
        member.apply_membership_roster(preview, PublicationTime(11))?;
    }
    let mut owner = alice.create_reader_group()?;
    let group = owner.group();
    let first = alice.add_group_reader(&mut owner, bob_key, &bob.create_reader_key_package()?)?;
    bob.accept_reader_welcome(alice_key, &first.welcome)?;
    let second =
        alice.add_group_reader(&mut owner, dana_key, &dana.create_reader_key_package()?)?;
    bob.accept_reader_commit(group, second.commit)?;
    dana.accept_reader_welcome(alice_key, &second.welcome)?;
    let third =
        alice.add_group_reader(&mut owner, carol_key, &carol.create_reader_key_package()?)?;
    bob.accept_reader_commit(group, third.commit.clone())?;
    dana.accept_reader_commit(group, third.commit)?;
    carol.accept_reader_welcome(alice_key, &third.welcome)?;

    let mut relay = Relay::default();
    let (prior, _) = publish(&mut alice, &readers, "Before the reader update", group)?;
    send(&mut alice, &mut bob, (group, prior), &mut relay)?;
    let prior_wire = relay.0.pop().ok_or("prior encrypted note")?;
    let removal = alice.remove_group_reader(&mut owner, carol_key)?;
    assert!(matches!(
        bob.prepare_checkpoint_exchange(group, dana_key, PublicationTime(20)),
        Err(GroupError::StaleCheckpoint)
    ));
    let (pending, question) =
        bob.prepare_checkpoint_exchange(group, alice_key, PublicationTime(20))?;
    assert!(matches!(
        dana.answer_checkpoint_exchange(&question),
        Err(GroupError::StaleCheckpoint)
    ));
    let response = alice.answer_checkpoint_exchange(&question)?;
    assert!(matches!(
        bob.receive_group_note(
            &prior_wire,
            &mut pending.complete(&response, || PublicationTime(21))?
        ),
        Err(GroupError::StaleCheckpoint)
    ));
    let (request, page) = publish(&mut bob, &readers, "Held while out of date", group)?;
    let mut proof = current(&mut bob, &mut alice, group)?;
    assert!(matches!(
        bob.send_page_note(page, request, &mut proof, &mut |envelope| relay
            .submit(envelope)),
        Err(GroupError::StaleCheckpoint)
    ));
    assert!(relay.0.is_empty());
    assert!(matches!(
        current(&mut carol, &mut alice, group),
        Err(GroupError::NotReader)
    ));

    bob.accept_reader_commit(group, removal.clone())?;
    dana.accept_reader_commit(group, removal)?;
    let (next, _) = publish(
        &mut bob,
        &[alice_key, bob_key, dana_key],
        "After the reader update",
        group,
    )?;
    send(&mut bob, &mut alice, (group, next), &mut relay)?;
    let next_wire = relay.0.pop().ok_or("current encrypted note")?;
    let owner_note = read(&mut alice, &mut dana, &next_wire)?.ok_or("owner recipient")?;
    let member_note = read(&mut dana, &mut alice, &next_wire)?.ok_or("member recipient")?;
    assert_eq!(owner_note.author, bob_key);
    assert_eq!(member_note.body, "After the reader update");
    Ok(())
}
