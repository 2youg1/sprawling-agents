// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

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
    let oversized = publish_at(&mut alice, anchor, &"x".repeat(64 * 1024))?;
    assert!(matches!(
        send(&mut alice, &mut bob, (route, oversized), &mut relay),
        Err(GroupError::InvalidWire)
    ));
    assert_eq!(relay.0.len(), 3);
    Ok(())
}
