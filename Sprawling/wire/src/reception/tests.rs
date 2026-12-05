// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn no_face_is_served_without_a_key() {
    let digest = B3Hash::digest(b"pairing-code");
    for raw in ["203.0.113.7:2501", "127.0.0.1:2501", "0.0.0.0:2501"] {
        let addr: SocketAddr = raw.parse().unwrap();
        let BindVerdict::Refuse(err) = decide_bind(&addr, None) else {
            panic!("{raw} with no key refuses to start");
        };
        assert_eq!(*err.code(), AxCode::ConfigInvalid);
        assert!(!err.recovery().is_empty());
        let BindVerdict::Serve(face) = decide_bind(&addr, Some(digest)) else {
            panic!("{raw} with a key is served");
        };
        assert_eq!(face.key(), &digest, "the key comes back inside the verdict");
    }
}
