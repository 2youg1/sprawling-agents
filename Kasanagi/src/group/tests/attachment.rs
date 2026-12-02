// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn a_restricted_attachment_needs_a_review_and_a_current_reader() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let passphrase = SecretString::from("temporary fixture passphrase");
    let alice_path = directory.path().join("alice.db");
    let bob_path = directory.path().join("bob.db");
    let trust = LocalProjectTrust::in_test_directory(&directory.path().join("authority"))?;
    let mut alice = ProjectStore::create(&alice_path, &passphrase)?;
    let mut bob = enroll(&mut alice, &bob_path, &passphrase)?;
    bob.establish_trust(&trust)?;
    let mut carol = enroll(&mut alice, &directory.path().join("carol.db"), &passphrase)?;
    let alice_key = alice.device();
    let bob_key = bob.device();
    let mut owner = alice.create_reader_group()?;
    let group = owner.group();
    let welcome = alice
        .add_group_reader(&mut owner, bob_key, &bob.create_reader_key_package()?)?
        .welcome;
    bob.accept_reader_welcome(alice_key, &welcome)?;
    assert!(matches!(
        carol.accept_reader_welcome(alice_key, &welcome),
        Err(GroupError::InvalidWire)
    ));
    let readers = [alice_key, bob_key];
    let alice_plan = alice.create_plan("Limited material")?;
    let alice_page = alice.create_page(
        alice_plan.id,
        "Bound attachment",
        readers.into_iter().collect(),
    )?;
    let original = "Review the synthetic file";
    let paragraph = alice.add_paragraph(alice_page.id, original)?;
    alice.attach_page_group(alice_page.id, group)?;
    let draft = alice.create_draft(paragraph.anchor, "Published binary attachment")?;
    let old_preview = alice.preview_draft(draft.id, PublicationTime(1), PublicationTime(20))?;
    assert!(old_preview.original_passage().is_none());
    assert!(!alice.draft_passage(draft.id)?);
    let marker = b"\0local test binary payload\xff";
    let name = "sample-photo.raw";
    assert!(matches!(
        alice.attach_draft_file(draft.id, "../unwanted", marker),
        Err(StoreError::InvalidAttachment)
    ));
    alice.attach_draft_file(draft.id, name, marker)?;
    assert!(matches!(
        alice.confirm_publish(&old_preview, PublicationTime(2)),
        Err(StoreError::DraftChanged)
    ));
    let preview = alice.preview_draft(draft.id, PublicationTime(2), PublicationTime(20))?;
    assert_eq!(
        preview.attachment(),
        Some(&AttachmentInfo {
            name: name.into(),
            size: marker.len()
        })
    );
    let receipt = alice.confirm_publish(&preview, PublicationTime(3))?;
    alice.attach_draft_file(draft.id, name, marker)?;
    assert!(matches!(
        alice.publish(&receipt, PublicationTime(4)),
        Err(StoreError::DraftChanged)
    ));
    let preselection = alice.preview_draft(draft.id, PublicationTime(4), PublicationTime(20))?;
    alice.set_draft_passage(draft.id, true)?;
    assert!(alice.draft_passage(draft.id)?);
    assert!(matches!(
        alice.confirm_publish(&preselection, PublicationTime(5)),
        Err(StoreError::DraftChanged)
    ));
    let preview = alice.preview_draft(draft.id, PublicationTime(4), PublicationTime(20))?;
    assert_eq!(preview.original_passage(), Some(original));
    let confirmed = alice.confirm_publish(&preview, PublicationTime(5))?;
    let PublicationOutcome::Recorded(receipt) = alice.publish(&confirmed, PublicationTime(6))?
    else {
        return Err("one publication was expected".into());
    };
    assert!(matches!(
        alice.remove_draft_file(draft.id),
        Err(StoreError::AlreadyPublished)
    ));
    assert!(matches!(
        alice.set_draft_passage(draft.id, false),
        Err(StoreError::AlreadyPublished)
    ));
    let request = receipt.request;
    let mut relay = Relay::default();
    let mut proof = current(&mut alice, &mut bob, group)?;
    alice.send_page_note(alice_page.id, request, &mut proof, &mut |wire| {
        relay.submit(wire)
    })?;
    let envelope = relay.0.pop().ok_or("encrypted attachment envelope")?;
    assert_no_plaintext(envelope.ciphertext(), marker);
    assert_no_plaintext(envelope.ciphertext(), name.as_bytes());
    assert_no_plaintext(envelope.ciphertext(), original.as_bytes());
    assert!(matches!(
        read(&mut carol, &mut alice, &envelope),
        Err(GroupError::MissingGroup)
    ));
    let bob_plan = bob.create_plan("Limited material")?;
    let bob_page = bob.create_page(
        bob_plan.id,
        "Bound attachment",
        readers.into_iter().collect(),
    )?;
    bob.attach_page_group(bob_page.id, group)?;
    let mut proof = current(&mut bob, &mut alice, group)?;
    let note = bob
        .receive_page_group_note(bob_page.id, &envelope, &mut proof)?
        .ok_or("authorized attachment metadata")?;
    assert_eq!(note.attachment.as_ref(), preview.attachment());
    assert_eq!(note.anchor, paragraph.anchor);
    assert_eq!(note.original_passage.as_deref(), Some(original));
    let another_page = bob.create_page(
        bob_plan.id,
        "Separate local page",
        readers.into_iter().collect(),
    )?;
    bob.attach_page_group(another_page.id, group)?;
    let mut proof = current(&mut bob, &mut alice, group)?;
    assert!(
        bob.receive_page_group_note(bob_page.id, &envelope, &mut proof)?
            .is_none()
    );
    let mut proof = current(&mut bob, &mut alice, group)?;
    assert!(
        bob.receive_page_group_note(another_page.id, &envelope, &mut proof)?
            .is_none()
    );
    drop(bob);
    let cache = ProjectStore::open(&bob_path, &passphrase)?;
    assert!(cache.is_cache_only());
    assert_eq!(cache.cached_page_notes(bob_page.id, 10)?, [note]);
    assert!(cache.cached_page_notes(another_page.id, 10)?.is_empty());
    drop(cache);
    let mut bob = ProjectStore::open_with_trust(&bob_path, &passphrase, &trust)?;
    let mut proof = current(&mut bob, &mut alice, group)?;
    assert!(
        bob.download_page_attachment(another_page.id, alice_key, request, &mut proof)?
            .is_none()
    );
    assert!(matches!(
        bob.download_page_attachment(
            bob_page.id,
            alice_key,
            request,
            &mut GroupFreshness::missing(alice_key)
        ),
        Err(GroupError::StaleCheckpoint)
    ));
    let mut proof = current(&mut bob, &mut alice, group)?;
    let downloaded = bob
        .download_page_attachment(bob_page.id, alice_key, request, &mut proof)?
        .ok_or("authorized download")?;
    assert_eq!(downloaded.as_slice(), marker);
    for path in [
        alice_path.clone(),
        alice_path.with_extension("db-wal"),
        bob_path.clone(),
        bob_path.with_extension("db-wal"),
    ] {
        let protected = fs::read(path)?;
        assert_no_plaintext(&protected, marker);
        assert_no_plaintext(&protected, name.as_bytes());
        assert_no_plaintext(&protected, original.as_bytes());
    }
    let removal = alice.remove_group_reader(&mut owner, bob_key)?;
    let (_, question) = bob.prepare_checkpoint_exchange(group, alice_key, PublicationTime(22))?;
    assert!(matches!(
        alice.answer_checkpoint_exchange(&question),
        Err(GroupError::NotReader)
    ));
    let mut proof = GroupFreshness::missing(alice_key);
    assert!(matches!(
        bob.download_page_attachment(bob_page.id, alice_key, request, &mut proof),
        Err(GroupError::StaleCheckpoint)
    ));
    bob.accept_reader_commit(group, removal)?;
    let mut proof = GroupFreshness::missing(alice_key);
    assert!(matches!(
        bob.download_page_attachment(bob_page.id, alice_key, request, &mut proof),
        Err(GroupError::Held | GroupError::NotReader)
    ));
    Ok(())
}

fn assert_no_plaintext(bytes: &[u8], marker: &[u8]) {
    assert!(!bytes.windows(marker.len()).any(|part| part == marker));
}

#[test]
fn a_source_selection_must_be_explicit_after_each_reanchor() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let passphrase = SecretString::from("temporary fixture passphrase");
    let path = directory.path().join("local.db");
    let mut store = ProjectStore::create(&path, &passphrase)?;
    let plan = store.create_plan("Local passage choices")?;
    let page = store.create_page(
        plan.id,
        "Two original passages",
        [store.device()].into_iter().collect(),
    )?;
    store.add_paragraph(page.id, "The first source")?;
    store.add_paragraph(page.id, "The second source")?;
    let paragraphs = store.list_paragraphs(page.id)?;
    let [first, second] = paragraphs.as_slice() else {
        return Err("two source paragraphs were expected".into());
    };
    let draft = store.create_draft(first.anchor, "A local note")?;
    assert!(!store.draft_passage(draft.id)?);
    store.set_draft_passage(draft.id, true)?;
    assert!(store.draft_passage(draft.id)?);
    store.reanchor_draft(draft.id, second.anchor)?;
    assert!(!store.draft_passage(draft.id)?);
    store.reanchor_draft(draft.id, first.anchor)?;
    assert!(!store.draft_passage(draft.id)?);
    store.set_draft_passage(draft.id, true)?;
    drop(store);
    let cache = ProjectStore::open(&path, &passphrase)?;
    assert!(cache.draft_passage(draft.id)?);
    Ok(())
}
