// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::error::Error;
use std::fs;
use std::io;
use std::path::Path;

use secrecy::SecretString;

use super::*;
use crate::project_store::{LocalProjectTrust, PageRef, PendingEnrollment};
use crate::publication::{NoteAnchor, PublicationOutcome, PublicationTime, RequestKey};

mod admission;
mod attachment;
mod padding;
mod readmission;
mod setup;
mod witness;

fn current(
    requester: &mut ProjectStore,
    witness: &mut ProjectStore,
    group: GroupRef,
) -> Result<GroupFreshness, GroupError> {
    let (pending, question) =
        requester.prepare_checkpoint_exchange(group, witness.device(), PublicationTime(20))?;
    let answer = witness.answer_checkpoint_exchange(&question)?;
    pending.complete(&answer, || PublicationTime(21))
}

#[derive(Default)]
struct Relay(Vec<WireEnvelope>);

impl Relay {
    fn submit(&mut self, envelope: &WireEnvelope) -> Result<(), GroupError> {
        self.0.push(envelope.clone());
        Ok(())
    }

    fn submit_with_lost_reply(&mut self, envelope: &WireEnvelope) -> Result<(), GroupError> {
        match self.0.first() {
            Some(previous) if previous == envelope => Ok(()),
            Some(_) => Err(GroupError::RequestConflict),
            None => {
                self.submit(envelope)?;
                Err(GroupError::RelayUnavailable)
            }
        }
    }
}

fn publish(
    store: &mut ProjectStore,
    readers: &[ProjectPublicKey],
    text: &str,
    route: GroupRef,
) -> Result<(RequestKey, PageRef), Box<dyn Error>> {
    let plan = store.create_plan("Synthetic collaboration")?;
    let page = store.create_page(
        plan.id,
        "Slotted readers",
        readers.iter().copied().collect(),
    )?;
    store.attach_page_group(page.id, route)?;
    assert_eq!(store.group_for_page(page.id)?, Some(route));
    let paragraph = store.add_paragraph(page.id, "Retained source paragraph")?;
    Ok((publish_at(store, paragraph.anchor, text)?, page.id))
}

fn publish_at(
    store: &mut ProjectStore,
    anchor: NoteAnchor,
    text: &str,
) -> Result<RequestKey, Box<dyn Error>> {
    let draft = store.create_draft(anchor, text)?;
    let preview = store.preview_draft(draft.id, PublicationTime(1), PublicationTime(50))?;
    let confirmation = store.confirm_publish(&preview, PublicationTime(2))?;
    match store.publish(&confirmation, PublicationTime(3))? {
        PublicationOutcome::Recorded(receipt) => Ok(receipt.request),
        PublicationOutcome::Replayed(_) => Err("publication already exists".into()),
    }
}

fn enroll(
    owner: &mut ProjectStore,
    path: &Path,
    passphrase: &SecretString,
) -> Result<ProjectStore, StoreError> {
    let offer = owner.issue_invitation(PublicationTime(1), PublicationTime(20))?;
    let mut pending =
        PendingEnrollment::prepare(&offer, &owner.device().fingerprint(), PublicationTime(2))?;
    let admission = owner.accept_enrollment(
        pending.request_card(),
        &pending.fingerprint(),
        PublicationTime(3),
    )?;
    pending.complete(path, passphrase, &admission, PublicationTime(4))
}

fn send(
    sender: &mut ProjectStore,
    witness: &mut ProjectStore,
    (group, request): (GroupRef, RequestKey),
    relay: &mut Relay,
) -> Result<(), GroupError> {
    let mut stage = current(sender, witness, group)?;
    sender.stage_group_note(group, request, &mut stage)?;
    let mut dispatch = current(sender, witness, group)?;
    let mut submit = |wire: &WireEnvelope| relay.submit(wire);
    sender.dispatch_group_note(group, request, &mut dispatch, &mut submit)?;
    sender.dispatch_group_note(group, request, &mut dispatch, &mut submit)
}

fn read(
    receiver: &mut ProjectStore,
    witness: &mut ProjectStore,
    envelope: &WireEnvelope,
) -> Result<Option<GroupNote>, GroupError> {
    let mut proof = current(receiver, witness, envelope.group())?;
    receiver.receive_group_note(envelope, &mut proof)
}

fn snapshot(source: &Path, archive: &Path) -> io::Result<()> {
    fs::copy(source, archive)?;
    let wal = source.with_extension("db-wal");
    if wal.try_exists()? {
        fs::copy(wal, archive.with_extension("db-wal"))?;
    }
    Ok(())
}

#[test]
fn trusted_reopen_resumes_only_a_never_shared_singleton() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("owner.db");
    let snapshot_path = directory.path().join("old.db");
    let trust = LocalProjectTrust::in_test_directory(&directory.path().join("trust"))?;
    let secret = SecretString::from("synthetic reader-group passphrase");
    let mut store = ProjectStore::create(&path, &secret)?;
    let route = store.create_reader_group()?.group();
    assert!(matches!(
        store.resume_initial_group_owner(route),
        Err(GroupError::Store(StoreError::AuthorityRequired))
    ));
    store.establish_trust(&trust)?;
    let author = store.device();
    let (request, page) = publish(&mut store, &[author], "Private note", route)?;
    drop(store);
    snapshot(&path, &snapshot_path)?;

    let mut store = ProjectStore::open_with_trust(&path, &secret, &trust)?;
    let group = store.group_for_page(page)?.ok_or("missing page group")?;
    let mut owner = store
        .resume_initial_group_owner(group)?
        .ok_or("missing owner")?;
    assert_eq!(owner.group(), route);
    assert_eq!(owner.epoch(), 0);
    let mut missing = GroupFreshness::missing(author);
    assert!(matches!(
        store.stage_group_note(route, request, &mut missing),
        Err(GroupError::StaleCheckpoint)
    ));

    let mut peer = enroll(&mut store, &directory.path().join("peer.db"), &secret)?;
    let change = store.add_group_reader(
        &mut owner,
        peer.device(),
        &peer.create_reader_key_package()?,
    )?;
    peer.accept_reader_welcome(author, &change.welcome)?;
    assert!(store.resume_initial_group_owner(route)?.is_none());
    let mut witness = current(&mut store, &mut peer, route)?;
    let mut owner = store.resume_group_owner(route, &mut witness)?;
    assert_eq!(owner.epoch(), 1);
    store.remove_group_reader(&mut owner, peer.device())?;
    assert!(store.resume_initial_group_owner(route)?.is_none());
    drop(store);

    assert!(matches!(
        ProjectStore::open_with_trust(&snapshot_path, &secret, &trust),
        Err(StoreError::TrustMismatch)
    ));
    let mut cached = ProjectStore::open(&snapshot_path, &secret)?;
    assert!(matches!(
        cached.resume_initial_group_owner(route),
        Err(GroupError::Store(StoreError::AuthorityRequired))
    ));
    Ok(())
}

const HISTORY_NOTE: &str = "刚开始两台设备读得到的材料";

fn establish_history(
    alice: &mut ProjectStore,
    bob: &mut ProjectStore,
    relay: &mut Relay,
) -> Result<(GroupOwner, WireEnvelope), Box<dyn Error>> {
    let project = alice.project();
    let alice_key = alice.device();
    let bob_key = bob.device();
    let mut all_owner = alice.create_reader_group()?;
    let all = all_owner.group();
    assert_eq!(GroupRef::from_card(project, &all.card())?, all);
    let package = GroupCard::parse(&GroupCard::key_package(&bob.create_reader_key_package()?)?)?;
    assert_eq!(package.kind(), GroupCardKind::KeyPackage);
    let first_join = alice.add_group_reader(&mut all_owner, bob_key, package.bytes())?;
    let welcome = GroupCard::parse(&GroupCard::welcome(&first_join.welcome)?)?;
    assert_eq!(welcome.kind(), GroupCardKind::Welcome);
    assert_eq!(bob.accept_reader_welcome(alice_key, welcome.bytes())?, all);
    let prior_text = HISTORY_NOTE;
    let (prior_request, page) = publish(alice, &[alice_key, bob_key], prior_text, all)?;
    let (pending, question) =
        alice.prepare_checkpoint_exchange(all, bob_key, PublicationTime(10))?;
    assert!(matches!(
        alice.answer_checkpoint_exchange(&question),
        Err(GroupError::NotReader)
    ));
    let answer = bob.answer_checkpoint_exchange(&question)?;
    let mut proof = pending.complete(&answer, || PublicationTime(11))?;
    alice.stage_group_note(all, prior_request, &mut proof)?;
    assert!(matches!(
        alice.dispatch_group_note(all, prior_request, &mut proof, &mut |wire| relay
            .submit(wire)),
        Err(GroupError::StaleCheckpoint)
    ));
    let (pending, question) =
        alice.prepare_checkpoint_exchange(all, bob_key, PublicationTime(12))?;
    let answer = bob.answer_checkpoint_exchange(&question)?;
    assert!(matches!(
        alice.send_page_note(
            page,
            prior_request,
            &mut pending.complete(&answer, || PublicationTime(13))?,
            &mut |wire| relay.submit_with_lost_reply(wire)
        ),
        Err(GroupError::RelayUnavailable)
    ));
    let (pending, question) =
        alice.prepare_checkpoint_exchange(all, bob_key, PublicationTime(14))?;
    let answer = bob.answer_checkpoint_exchange(&question)?;
    alice.send_page_note(
        page,
        prior_request,
        &mut pending.complete(&answer, || PublicationTime(15))?,
        &mut |wire| relay.submit_with_lost_reply(wire),
    )?;
    assert_eq!(relay.0.len(), 1);
    let prior_wire = relay.0.pop().ok_or("prior note ciphertext")?;
    let (_, earlier_question) =
        bob.prepare_checkpoint_exchange(all, alice_key, PublicationTime(16))?;
    let earlier_answer = alice.answer_checkpoint_exchange(&earlier_question)?;
    let (pending, _) = bob.prepare_checkpoint_exchange(all, alice_key, PublicationTime(17))?;
    let mut replay = pending.complete(&earlier_answer, || PublicationTime(18))?;
    assert!(matches!(
        bob.receive_group_note(&prior_wire, &mut replay),
        Err(GroupError::StaleCheckpoint)
    ));
    let bob_plan = bob.create_plan("Synthetic collaboration")?;
    let bob_page = bob.create_page(
        bob_plan.id,
        "Slotted readers",
        [alice_key, bob_key].into_iter().collect(),
    )?;
    let mut proof = current(bob, alice, all)?;
    assert!(matches!(
        bob.receive_page_group_note(bob_page.id, &prior_wire, &mut proof),
        Err(GroupError::Held)
    ));
    bob.attach_page_group(bob_page.id, all)?;
    let mut proof = current(bob, alice, all)?;
    let received = bob
        .receive_page_group_note(bob_page.id, &prior_wire, &mut proof)?
        .ok_or("prior note")?;
    assert_eq!(received.author, alice_key);
    assert_eq!(received.body, prior_text);
    assert_ne!(received.anchor.page, bob_page.id.page_id());
    assert!(read(bob, alice, &prior_wire)?.is_none());

    Ok((all_owner, prior_wire))
}

#[test]
fn encrypted_managed_reader_sets_survive_reopen_and_refuse_stale_delivery()
-> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let trust = LocalProjectTrust::in_test_directory(&directory.path().join("authority"))?;
    let passphrase = SecretString::from("temporary synthetic probe only");
    let alice_path = directory.path().join("first.db");
    let bob_path = directory.path().join("second.db");
    let mut alice = ProjectStore::create_with_trust(&alice_path, &passphrase, &trust)?;
    let project = alice.project();
    let mut bob = enroll(&mut alice, &bob_path, &passphrase)?;
    bob.establish_trust(&trust)?;
    let carol_path = directory.path().join("third.db");
    let mut carol = enroll(&mut alice, &carol_path, &passphrase)?;
    carol.establish_trust(&trust)?;
    let keys = [alice.device(), bob.device(), carol.device()];
    let [alice_key, bob_key, carol_key] = keys;
    let mut relay = Relay::default();
    let (mut all_owner, prior_wire) = establish_history(&mut alice, &mut bob, &mut relay)?;
    let all = all_owner.group();
    let prior_request = prior_wire.request();
    let (question_for_bob, request_for_bob) =
        alice.prepare_checkpoint_exchange(all, bob_key, PublicationTime(20))?;
    let (question_for_alice, request_for_alice) =
        bob.prepare_checkpoint_exchange(all, alice_key, PublicationTime(20))?;
    assert!(
        question_for_bob
            .complete(&bob.answer_checkpoint_exchange(&request_for_bob)?, || {
                PublicationTime(21)
            })
            .is_ok()
    );
    assert!(
        question_for_alice
            .complete(
                &alice.answer_checkpoint_exchange(&request_for_alice)?,
                || PublicationTime(21)
            )
            .is_ok()
    );
    let archived_alice = directory.path().join("first-archive.db");
    let archived_bob = directory.path().join("second-archive.db");
    snapshot(&alice_path, &archived_alice)?;
    snapshot(&bob_path, &archived_bob)?;

    let second_join = alice.add_group_reader(
        &mut all_owner,
        carol_key,
        &carol.create_reader_key_package()?,
    )?;
    let commit = GroupCard::parse(&GroupCard::commit(&second_join.commit)?)?;
    assert_eq!(commit.kind(), GroupCardKind::Commit);
    assert!(matches!(
        WireEnvelope::from_mailbox(all, prior_request, commit.bytes().to_vec()),
        Err(GroupError::InvalidWire)
    ));
    bob.accept_reader_commit(all, commit.bytes().to_vec())?;
    assert_eq!(
        carol.accept_reader_welcome(alice_key, &second_join.welcome)?,
        all
    );
    assert!(matches!(
        read(&mut carol, &mut alice, &prior_wire),
        Err(GroupError::ObsoleteEpoch)
    ));
    let all_text = "三台设备届时均可读取的材料";
    let (all_request, _) = publish(&mut alice, &keys, all_text, all)?;
    send(&mut alice, &mut bob, (all, all_request), &mut relay)?;
    let all_wire = relay.0.pop().ok_or("full audience ciphertext")?;
    assert_eq!(
        read(&mut carol, &mut alice, &all_wire)?
            .ok_or("all readers note")?
            .body,
        all_text
    );
    let mut restored_alice = ProjectStore::open_expected(&archived_alice, &passphrase, project)?;
    let mut restored_bob = ProjectStore::open_expected(&archived_bob, &passphrase, project)?;
    assert_eq!(
        restored_bob
            .cached_group_note(all, alice_key, prior_request)?
            .ok_or("old cache")?
            .body,
        HISTORY_NOTE
    );
    assert!(matches!(
        restored_bob.answer_checkpoint_exchange(&request_for_bob),
        Err(GroupError::Store(StoreError::AuthorityRequired))
    ));
    assert!(matches!(
        restored_alice.answer_checkpoint_exchange(&request_for_alice),
        Err(GroupError::Store(StoreError::AuthorityRequired))
    ));

    let mut limited_owner = alice.create_reader_group()?;
    let limited = limited_owner.group();
    let limited_join = alice.add_group_reader(
        &mut limited_owner,
        bob_key,
        &bob.create_reader_key_package()?,
    )?;
    assert_eq!(
        bob.accept_reader_welcome(alice_key, &limited_join.welcome)?,
        limited
    );
    assert!(matches!(
        carol.accept_reader_welcome(alice_key, &limited_join.welcome),
        Err(GroupError::InvalidWire)
    ));
    let limited_text = "两台获准设备读得到的另一份材料";
    let (limited_request, _) = publish(&mut alice, &[alice_key, bob_key], limited_text, limited)?;
    let mut proof = current(&mut alice, &mut bob, all)?;
    assert!(matches!(
        alice.stage_group_note(all, limited_request, &mut proof),
        Err(GroupError::Held)
    ));
    send(&mut alice, &mut bob, (limited, limited_request), &mut relay)?;
    let limited_wire = relay.0.pop().ok_or("limited ciphertext")?;
    assert_eq!(
        read(&mut bob, &mut alice, &limited_wire)?
            .ok_or("limited note")?
            .body,
        limited_text
    );
    assert!(matches!(
        read(&mut carol, &mut alice, &limited_wire),
        Err(GroupError::MissingGroup)
    ));

    let (held, _) = publish(&mut alice, &keys, "在移除成员前进入待发箱的材料", all)?;
    let mut proof = current(&mut alice, &mut bob, all)?;
    alice.stage_group_note(all, held, &mut proof)?;
    let removal = alice.remove_group_reader(&mut all_owner, carol_key)?;
    assert_eq!(
        alice.group_commit_for_retry(&all_owner, all_owner.epoch())?,
        Some(removal.clone())
    );
    bob.accept_reader_commit(all, removal.clone())?;
    bob.accept_reader_commit(all, removal.clone())?;
    let mut proof = current(&mut alice, &mut bob, all)?;
    assert!(matches!(
        alice.dispatch_group_note(all, held, &mut proof, &mut |wire| relay.submit(wire)),
        Err(GroupError::Held)
    ));
    assert!(relay.0.is_empty());
    let next_text = "移除生效后留任设备读到的新材料";
    let (next_request, _) = publish(&mut alice, &[alice_key, bob_key], next_text, all)?;
    send(&mut alice, &mut bob, (all, next_request), &mut relay)?;
    let next_wire = relay.0.pop().ok_or("new epoch ciphertext")?;
    assert_eq!(
        read(&mut bob, &mut alice, &next_wire)?
            .ok_or("new epoch note")?
            .body,
        next_text
    );
    assert!(matches!(
        read(&mut carol, &mut alice, &next_wire),
        Err(GroupError::NotReader)
    ));
    carol.accept_reader_commit(all, removal)?;
    assert!(matches!(
        read(&mut carol, &mut alice, &next_wire),
        Err(GroupError::NotReader)
    ));
    drop(carol);
    let mut restored = ProjectStore::open_expected(&carol_path, &passphrase, project)?;
    assert_eq!(
        restored
            .cached_group_note(all, alice_key, all_request)?
            .ok_or("retained cached note")?
            .body,
        all_text
    );
    assert!(matches!(
        read(&mut restored, &mut alice, &next_wire),
        Err(GroupError::Store(StoreError::AuthorityRequired))
    ));
    drop(alice);
    drop(bob);
    drop(restored_alice);
    drop(restored_bob);
    assert!(matches!(
        ProjectStore::open_with_trust(&archived_alice, &passphrase, &trust),
        Err(StoreError::TrustMismatch)
    ));
    assert!(matches!(
        ProjectStore::open_with_trust(&archived_bob, &passphrase, &trust),
        Err(StoreError::TrustMismatch)
    ));
    assert!(!ProjectStore::open_with_trust(&alice_path, &passphrase, &trust)?.is_cache_only());
    assert!(!ProjectStore::open_with_trust(&bob_path, &passphrase, &trust)?.is_cache_only());
    Ok(())
}
