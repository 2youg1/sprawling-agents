// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code"
)]

use super::*;
use crate::keys::SEED_BYTES;

fn city() -> SigningKey {
    SigningKey::from_seed(&[1; SEED_BYTES]).unwrap()
}

fn device() -> SigningKey {
    SigningKey::from_seed(&[2; SEED_BYTES]).unwrap()
}

fn entropy() -> [u8; CODE_BYTES] {
    [7; CODE_BYTES]
}

fn invitation(city: &SigningKey) -> Invitation {
    Invitation {
        city: CityFingerprint::of(&city.public()),
        code: PairingCode::mint(entropy()).1,
    }
}

fn opened(city: &SigningKey) -> Result<(DevicePairing, PairReply, CityPairing), AxError> {
    let device_side = device_pair_hello([4; NONCE_BYTES])?;
    let (reply, city_side) = city_pair_reply(device_side.hello(), city, [5; NONCE_BYTES])?;
    Ok((device_side, reply, city_side))
}

fn code_of<T>(outcome: Result<T, AxError>) -> Result<(), AxCode> {
    outcome.map(|_| ()).map_err(|refusal| *refusal.code())
}

#[test]
fn a_city_opens_only_a_claim_sealed_to_this_pairing_and_signed_by_its_key() {
    let changed = opened(&city()).and_then(|(device_side, reply, city_side)| {
        let mut claimed = device_side.claim(&reply, &invitation(&city()), &device())?;
        claimed.sealed[0] ^= 1;
        city_side.open_claim(&claimed.sealed)
    });
    let foreign = opened(&city()).and_then(|(device_side, reply, _)| {
        let claimed = device_side.claim(&reply, &invitation(&city()), &device())?;
        let (_, _, other_city_side) = opened(&city())?;
        other_city_side.open_claim(&claimed.sealed)
    });
    let unproven = opened(&city()).and_then(|(device_side, reply, city_side)| {
        let transcript = record(PAIRING, device_side.hello.as_bytes(), reply.unsigned());
        let [_, x_peer, ciphertext, _] = reply.parts();
        let keys = device_side
            .ephemeral
            .keys(&transcript, x_peer, ciphertext)?;
        let thief = SigningKey::from_seed(&[8; SEED_BYTES])?;
        let proof = thief.sign(&signed(PAIRING, DEVICE_SIGNS, &transcript))?;
        let claim = [
            code_text(&invitation(&city()).code)?.as_bytes(),
            device().public().as_bytes().as_slice(),
            proof.as_bytes().as_slice(),
        ]
        .concat();
        let sealed = keys.device_session()?.sealer.seal(&claim)?;
        city_side.open_claim(&sealed)
    });
    assert_eq!(
        [code_of(changed), code_of(foreign), code_of(unproven)],
        [const { Err(AxCode::GateDenied) }; 3]
    );
}
