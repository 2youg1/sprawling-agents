// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::{Path, PathBuf};
use std::time::Duration;

use wtransport::Endpoint;
use wtransport::endpoint::ConnectOptions;
use wtransport::endpoint::endpoint_side::Client;

use super::{Duplex, PATIENCE, PublicDoor};

const PATH: &str = "/kasanagi/mailbox/v1";
const FIRST: [u8; 32] = [19; 32];
const SECOND: [u8; 32] = [29; 32];

pub(crate) fn configure(home: &Path) -> PathBuf {
    let path = home.join("mailbox-settings.toml");
    let storage = home.join("mailbox-queue");
    std::fs::create_dir(&storage).unwrap();
    let settings = format!(
        "storage = '{}'\n[mailboxes.one]\ncapability = '{}'\nmax_bytes = 16\nttl_seconds = 3600\n\
         [mailboxes.two]\ncapability = '{}'\nmax_bytes = 16\nttl_seconds = 2\n",
        storage.display(),
        blake3::Hash::from_bytes(FIRST),
        blake3::Hash::from_bytes(SECOND)
    );
    std::fs::write(&path, settings).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    path
}

impl PublicDoor {
    pub(crate) fn check_mailbox_disabled(&self) {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        runtime.block_on(async {
            let connect = self
                .client()
                .connect(format!("{}{PATH}", self.origin))
                .await;
            assert!(connect.is_err());
        });
    }

    pub(crate) fn check_mailbox(&self) {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        runtime.block_on(async {
            tokio::time::timeout(PATIENCE, self.mailbox_scenario())
                .await
                .unwrap();
        });
    }

    async fn mailbox_scenario(&self) {
        let client = self.client();
        let forbidden = ConnectOptions::builder(format!("{}{PATH}", self.origin))
            .add_header("origin", &self.origin)
            .build();
        assert!(client.connect(forbidden).await.is_err());
        let mut refused = self.native_socket(&client).await;
        refused.send(&[0; 32]).await;
        assert_eq!(refused.receive().await, [2]);

        let request = [11_u8; 16];
        let mut put = vec![1];
        put.extend_from_slice(&request);
        put.extend_from_slice(b"ciphertext");
        assert_eq!(self.mailbox_exchange(&client, &FIRST, &put).await, [0]);
        assert_eq!(self.mailbox_exchange(&client, &FIRST, &put).await, [0]);
        put.push(0);
        assert_eq!(self.mailbox_exchange(&client, &FIRST, &put).await, [1]);

        let mut full = vec![1];
        full.extend_from_slice(&[22; 16]);
        full.extend_from_slice(b"would exhaust quota");
        assert_eq!(self.mailbox_exchange(&client, &FIRST, &full).await, [2]);

        let mut get = vec![2];
        get.extend_from_slice(&0u64.to_be_bytes());
        assert_eq!(self.mailbox_exchange(&client, &SECOND, &get).await, [3]);
        let mut expected = vec![0];
        expected.extend_from_slice(&1u64.to_be_bytes());
        expected.extend_from_slice(&request);
        expected.extend_from_slice(b"ciphertext");
        assert_eq!(self.mailbox_exchange(&client, &FIRST, &get).await, expected);

        let mut cursor = vec![2];
        cursor.extend_from_slice(&1u64.to_be_bytes());
        assert_eq!(self.mailbox_exchange(&client, &FIRST, &cursor).await, [3]);

        let settings = PathBuf::from(std::env::var_os("KASANAGI_RELAY_CONFIG").unwrap());
        let queue = settings.parent().unwrap().join("mailbox-queue");
        let mut expiring = vec![1];
        expiring.extend_from_slice(&[70; 16]);
        expiring.extend_from_slice(b"expired fixture");
        assert_eq!(
            self.mailbox_exchange(&client, &SECOND, &expiring).await,
            [0]
        );
        assert!(on_disk(&queue, b"expired fixture"));
        tokio::time::timeout(Duration::from_secs(5), async {
            while on_disk(&queue, b"expired fixture") {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        })
        .await
        .expect("expired ciphertext is pruned without a later mailbox request");
    }

    async fn mailbox_exchange(
        &self,
        client: &Endpoint<Client>,
        capability: &[u8; 32],
        body: &[u8],
    ) -> Vec<u8> {
        let mut socket = self.native_socket(client).await;
        socket.send(capability).await;
        assert_eq!(socket.receive().await, [0]);
        socket.send(body).await;
        socket.receive().await
    }

    async fn native_socket(&self, client: &Endpoint<Client>) -> Duplex {
        let connection = client
            .connect(format!("{}{PATH}", self.origin))
            .await
            .unwrap();
        let (upload, download) = connection.open_bi().await.unwrap().await.unwrap();
        Duplex {
            _connection: connection,
            upload,
            download,
        }
    }
}

fn on_disk(queue: &Path, marker: &[u8]) -> bool {
    std::fs::read_dir(queue)
        .unwrap()
        .map(|file| file.unwrap().path())
        .filter(|file| file.extension().is_some_and(|suffix| suffix == "mailbox"))
        .any(|file| {
            std::fs::read(file)
                .unwrap()
                .windows(marker.len())
                .any(|bytes| bytes == marker)
        })
}
