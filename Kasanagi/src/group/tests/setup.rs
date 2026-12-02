// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;

use super::*;

#[test]
fn first_invitation_survives_both_sides_reopening_before_attachment() -> Result<(), Box<dyn Error>>
{
    let temp = tempfile::tempdir()?;
    let owner_path = temp.path().join("owner.db");
    let peer_path = temp.path().join("peer.db");
    let trust = LocalProjectTrust::in_test_directory(&temp.path().join("trust"))?;
    let secret = SecretString::from("synthetic first invitation");
    let mut owner = ProjectStore::create_with_trust(&owner_path, &secret, &trust)?;
    let mut peer = enroll(&mut owner, &peer_path, &secret)?;
    peer.establish_trust(&trust)?;
    let readers = BTreeSet::from([owner.device(), peer.device()]);
    let owner_plan = owner.create_plan("Owner pages")?;
    let owner_page = owner
        .create_page(owner_plan.id, "Shared reading", readers.clone())?
        .id;
    let peer_plan = peer.create_plan("Peer pages")?;
    let peer_page = peer
        .create_page(
            peer_plan.id,
            "Shared reading",
            BTreeSet::from([peer.device()]),
        )?
        .id;

    assert_eq!(owner.prepared_group_for_page(owner_page)?, None);
    let prior = peer.create_reader_group()?.group();
    peer.attach_page_group(peer_page, prior)?;
    assert_eq!(peer.prepared_group_for_page(peer_page)?, None);
    let mut handle = owner.create_page_reader_group(owner_page)?;
    let group = handle.group();
    assert_eq!(owner.group_for_page(owner_page)?, None);
    assert!(matches!(
        owner.attach_page_group(owner_page, group),
        Err(GroupError::Held)
    ));
    let peer_device = peer.device();
    let owner_device = owner.device();
    let package = peer.create_reader_key_package()?;
    let expected = owner.add_group_reader(&mut handle, peer_device, &package)?;
    drop(owner);

    let cached = ProjectStore::open(&owner_path, &secret)?;
    assert!(matches!(
        cached.prepared_group_for_page(owner_page),
        Err(GroupError::Store(StoreError::AuthorityRequired))
    ));
    drop(cached);
    let mut owner = ProjectStore::open_with_trust(&owner_path, &secret, &trust)?;
    assert_eq!(owner.prepared_group_for_page(owner_page)?, Some(group));
    let recovered = owner
        .recover_group_admission(group, peer_device)?
        .ok_or("missing admission")?;
    assert_eq!(recovered.welcome, expected.welcome);
    assert_eq!(recovered.commit, expected.commit);
    assert_eq!(
        peer.accept_reader_welcome_for_page(peer_page, owner_device, &recovered.welcome)?,
        group
    );
    assert_eq!(peer.group_for_page(peer_page)?, Some(prior));
    assert!(matches!(
        peer.attach_page_group(peer_page, group),
        Err(GroupError::Held)
    ));
    drop(peer);

    let mut peer = ProjectStore::open_with_trust(&peer_path, &secret, &trust)?;
    assert_eq!(peer.prepared_group_for_page(peer_page)?, Some(group));
    assert_eq!(peer.group_for_page(peer_page)?, Some(prior));
    peer.replace_readers(peer_page, readers)?;
    peer.attach_page_group(peer_page, group)?;
    owner.attach_page_group(owner_page, group)?;
    assert_eq!(owner.prepared_group_for_page(owner_page)?, None);
    assert_eq!(peer.prepared_group_for_page(peer_page)?, None);
    assert_eq!(peer.group_for_page(peer_page)?, Some(group));
    let mut checkpoint = current(&mut owner, &mut peer, group)?;
    assert_eq!(owner.resume_group_owner(group, &mut checkpoint)?.epoch(), 1);
    Ok(())
}
