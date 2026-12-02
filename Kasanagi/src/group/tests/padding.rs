// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::project_store::MAX_ORIGINAL_PASSAGE_BYTES;

#[test]
fn private_note_padding_preserves_delivery_and_bounds() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let passphrase = SecretString::from("temporary fixture passphrase");
    let mut alice = ProjectStore::create(&directory.path().join("alice.db"), &passphrase)?;
    let mut bob = enroll(&mut alice, &directory.path().join("bob.db"), &passphrase)?;
    let alice_key = alice.device();
    let bob_key = bob.device();
    let mut owner = alice.create_reader_group()?;
    let route = owner.group();
    let welcome = alice.add_group_reader(&mut owner, bob_key, &bob.create_reader_key_package()?)?;
    bob.accept_reader_welcome(alice_key, &welcome.welcome)?;
    let plan = alice.create_plan("Padding check")?;
    let page = alice.create_page(
        plan.id,
        "Shared test page",
        [alice_key, bob_key].into_iter().collect(),
    )?;
    alice.attach_page_group(page.id, route)?;
    let anchor = alice.add_paragraph(page.id, "One source version")?.anchor;
    let texts = [
        "a".to_owned(),
        "different note length ".repeat(7),
        "x".repeat(60 * 1024),
    ];
    let mut relay = Relay::default();
    let held = publish_at(&mut alice, anchor, "awaiting a peer checkpoint")?;
    assert!(matches!(
        alice.send_page_note(
            page.id,
            held,
            &mut GroupFreshness::missing(bob_key),
            &mut |wire| relay.submit(wire)
        ),
        Err(GroupError::StaleCheckpoint)
    ));
    let mut proof = current(&mut alice, &mut bob, route)?;
    assert!(matches!(
        alice.dispatch_group_note(route, held, &mut proof, &mut |wire| relay.submit(wire)),
        Err(GroupError::Held)
    ));
    for text in &texts {
        let request = publish_at(&mut alice, anchor, text)?;
        send(&mut alice, &mut bob, (route, request), &mut relay)?;
    }
    assert_eq!(relay.0.len(), texts.len());
    let [first_wire, second_wire, _] = relay.0.as_slice() else {
        return Err("three relay deliveries were expected".into());
    };
    assert!(matches!(
        bob.accept_reader_commit(route, first_wire.ciphertext().to_vec()),
        Err(GroupError::InvalidWire)
    ));
    let mut proof = current(&mut alice, &mut bob, route)?;
    assert!(
        alice
            .receive_page_group_note(page.id, first_wire, &mut proof)?
            .is_none()
    );
    let mismatched = WireEnvelope::from_ciphertext(
        route,
        first_wire.request(),
        second_wire.ciphertext().to_vec(),
    )?;
    let mut proof = current(&mut alice, &mut bob, route)?;
    assert!(matches!(
        alice.receive_page_group_note(page.id, &mismatched, &mut proof),
        Err(GroupError::InvalidWire | GroupError::RequestConflict)
    ));
    let sizes = relay
        .0
        .iter()
        .map(|envelope| envelope.ciphertext().len())
        .collect::<Vec<_>>();
    let [first, second, larger] = sizes.as_slice() else {
        return Err("three padded ciphertexts were expected".into());
    };
    assert_eq!(first, second);
    assert!(*larger > *second && *larger <= MAX_WIRE_BYTES);
    for (envelope, text) in relay.0.iter().zip(texts) {
        let delivered = read(&mut bob, &mut alice, envelope)?.ok_or("padded group note")?;
        assert_eq!(delivered.body, text);
        assert_eq!(delivered.anchor, anchor);
        assert!(delivered.original_passage.is_none() && delivered.attachment.is_none());
    }
    let passage = "雨".repeat(MAX_ORIGINAL_PASSAGE_BYTES / "雨".len());
    let anchor = alice.add_paragraph(page.id, &passage)?.anchor;
    let body = "界".repeat(MAX_NOTE_BODY_BYTES / "界".len())
        + &"x".repeat(MAX_NOTE_BODY_BYTES % "界".len());
    assert_eq!(body.len(), MAX_NOTE_BODY_BYTES);
    let draft = alice.create_draft(anchor, &format!("{body}x"))?;
    alice.set_draft_passage(draft.id, true)?;
    let name = "图".repeat(85);
    let attachment = alice.attach_draft_file(draft.id, &name, &vec![1; MAX_ATTACHMENT_BYTES])?;
    assert!(matches!(
        alice.preview_draft(draft.id, PublicationTime(1), PublicationTime(50)),
        Err(StoreError::InvalidNoteBody)
    ));
    assert!(alice.list_notes(anchor)?.is_empty());
    assert!(!alice.load_draft(draft.id)?.published);
    assert_eq!(relay.0.len(), 3);

    alice.update_draft(draft.id, &body)?;
    let preview = alice.preview_draft(draft.id, PublicationTime(1), PublicationTime(50))?;
    assert_eq!(preview.original_passage(), Some(passage.as_str()));
    assert_eq!(preview.attachment(), Some(&attachment));
    let confirmed = alice.confirm_publish(&preview, PublicationTime(2))?;
    let PublicationOutcome::Recorded(receipt) = alice.publish(&confirmed, PublicationTime(3))?
    else {
        return Err("expected a new boundary-sized note".into());
    };
    send(&mut alice, &mut bob, (route, receipt.request), &mut relay)?;
    let envelope = relay.0.last().ok_or("missing boundary-sized delivery")?;
    assert!(envelope.ciphertext().len() <= MAX_WIRE_BYTES);
    let delivered = read(&mut bob, &mut alice, envelope)?.ok_or("boundary-sized note")?;
    assert_eq!(delivered.body, body);
    assert_eq!(delivered.original_passage, Some(passage));
    assert_eq!(delivered.attachment, Some(attachment));
    Ok(())
}

#[test]
fn mailbox_advances_over_a_different_valid_private_reader_group() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let passphrase = SecretString::from("two reader group fixture passphrase");
    let mut author = ProjectStore::create(&directory.path().join("author.db"), &passphrase)?;
    let mut reader = enroll(
        &mut author,
        &directory.path().join("reader.db"),
        &passphrase,
    )?;
    let author_key = author.device();
    let reader_key = reader.device();
    let plan = author.create_plan("Two reader groups")?;
    let mut mailbox = Relay::default();
    for title in ["Earlier other group", "Current group"] {
        let mut owner = author.create_reader_group()?;
        let group = owner.group();
        let welcome = author.add_group_reader(
            &mut owner,
            reader_key,
            &reader.create_reader_key_package()?,
        )?;
        reader.accept_reader_welcome(author_key, &welcome.welcome)?;
        let page = author.create_page(
            plan.id,
            title,
            [author_key, reader_key].into_iter().collect(),
        )?;
        author.attach_page_group(page.id, group)?;
        let anchor = author.add_paragraph(page.id, title)?.anchor;
        let request = publish_at(&mut author, anchor, title)?;
        send(&mut author, &mut reader, (group, request), &mut mailbox)?;
    }
    let [foreign, eligible] = mailbox.0.as_slice() else {
        return Err("expected one message from each independent reader group".into());
    };
    crate::relay_client::assert_mailbox_scan(foreign, eligible);
    Ok(())
}

#[test]
fn mailbox_separates_an_unread_obsolete_note_from_a_pending_membership_update()
-> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let passphrase = SecretString::from("mailbox epoch fixture passphrase");
    let mut alice = ProjectStore::create(&directory.path().join("alice.db"), &passphrase)?;
    let mut bob = enroll(&mut alice, &directory.path().join("bob.db"), &passphrase)?;
    let mut carol = enroll(&mut alice, &directory.path().join("carol.db"), &passphrase)?;
    let first_readers = [alice.device(), bob.device()];
    let next_readers = [alice.device(), bob.device(), carol.device()];

    let mut owner = alice.create_reader_group()?;
    let group = owner.group();
    let bob_join =
        alice.add_group_reader(&mut owner, bob.device(), &bob.create_reader_key_package()?)?;
    bob.accept_reader_welcome(alice.device(), &bob_join.welcome)?;
    let bob_plan = bob.create_plan("Mailbox retry")?;
    let bob_page = bob.create_page(
        bob_plan.id,
        "Retained reader page",
        first_readers.into_iter().collect(),
    )?;
    bob.attach_page_group(bob_page.id, group)?;
    let (earlier, _) = publish(
        &mut alice,
        &first_readers,
        "Unread before membership changed",
        group,
    )?;
    let mut mailbox = Relay::default();
    send(&mut alice, &mut bob, (group, earlier), &mut mailbox)?;
    let mut before_commit = current(&mut bob, &mut alice, group)?;

    let carol_join = alice.add_group_reader(
        &mut owner,
        carol.device(),
        &carol.create_reader_key_package()?,
    )?;
    carol.accept_reader_welcome(alice.device(), &carol_join.welcome)?;
    let (middle, _) = publish(
        &mut alice,
        &next_readers,
        "Pending membership update",
        group,
    )?;
    send(&mut alice, &mut carol, (group, middle), &mut mailbox)?;
    let [_, future] = mailbox.0.as_slice() else {
        return Err("expected two messages around a membership change".into());
    };
    assert!(matches!(
        bob.receive_page_group_note(bob_page.id, future, &mut before_commit),
        Err(GroupError::FutureEpoch)
    ));
    assert!(bob.cached_page_notes(bob_page.id, 10)?.is_empty());

    bob.accept_reader_commit(group, carol_join.commit)?;
    let removal = alice.remove_group_reader(&mut owner, carol.device())?;
    bob.accept_reader_commit(group, removal)?;
    let current_body = "Current after membership changed";
    let (next, _) = publish(&mut alice, &first_readers, current_body, group)?;
    send(&mut alice, &mut bob, (group, next), &mut mailbox)?;
    let [obsolete, _, eligible] = mailbox.0.as_slice() else {
        return Err("expected messages before and after membership changed".into());
    };
    assert!(matches!(
        bob.receive_page_group_note(
            bob_page.id,
            obsolete,
            &mut GroupFreshness::missing(alice.device())
        ),
        Err(GroupError::StaleCheckpoint)
    ));
    let mut proof = current(&mut bob, &mut alice, group)?;
    assert!(matches!(
        bob.receive_page_group_note(bob_page.id, obsolete, &mut proof),
        Err(GroupError::ObsoleteEpoch)
    ));
    assert!(bob.cached_page_notes(bob_page.id, 10)?.is_empty());
    assert!(matches!(
        bob.receive_page_group_note(bob_page.id, eligible, &mut proof),
        Err(GroupError::StaleCheckpoint)
    ));

    let mut proof = current(&mut bob, &mut alice, group)?;
    let note = bob
        .receive_page_group_note(bob_page.id, eligible, &mut proof)?
        .ok_or("current epoch note")?;
    assert_eq!(note.body, current_body);
    assert_eq!(note.author, alice.device());
    assert_eq!(bob.cached_page_notes(bob_page.id, 10)?, [note]);
    Ok(())
}
