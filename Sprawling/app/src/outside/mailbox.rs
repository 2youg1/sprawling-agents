// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Deserialize;
use tokio::sync::Notify;
use zeroize::Zeroizing;

use super::keeper::Clock;
use super::relay::HANDSHAKE_PATIENCE;
use super::stream::Device;

mod store;

pub(super) const PATH: &str = "/kasanagi/mailbox/v1";
const CAPABILITY_BYTES: usize = 32;
const CONFIG_LIMIT: u64 = 65_536;
const MAX_MAILBOXES: usize = 64;
const MAX_TTL_SECONDS: u64 = 604_800;
pub(super) const MAX_CIPHERTEXT: usize = 256 * 1024;
const MAX_MAILBOX_BYTES: usize = 16 * 1024 * 1024;
const NO_EXPIRATION: u64 = u64::MAX;
const RETRY_SECONDS: u64 = 60;

#[derive(Clone)]
pub(super) struct Mailboxes(Arc<Directory>);

struct Directory {
    _exclusive: File,
    writer: Mutex<()>,
    mailboxes: Vec<Mailbox>,
    next_expiration: AtomicU64,
    changed: Notify,
    clock: Clock,
}

struct Mailbox {
    capability: blake3::Hash,
    path: PathBuf,
    max_bytes: usize,
    ttl_seconds: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    storage: PathBuf,
    mailboxes: BTreeMap<String, MailboxConfig>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MailboxConfig {
    capability: String,
    max_bytes: usize,
    ttl_seconds: u64,
}

impl Mailboxes {
    pub(super) fn configured(clock: Clock) -> Option<Self> {
        let path = std::env::var_os("KASANAGI_RELAY_CONFIG")?;
        match Self::open(Path::new(&path), clock) {
            Ok(mailboxes) => Some(mailboxes),
            Err(_configuration) => {
                eprintln!(
                    "  Kasanagi mailbox disabled: check KASANAGI_RELAY_CONFIG and its exclusive storage."
                );
                None
            }
        }
    }

    fn open(path: &Path, clock: Clock) -> io::Result<Self> {
        let file = File::open(path)?;
        private_config(&file)?;
        let mut text = Zeroizing::new(String::new());
        file.take(CONFIG_LIMIT.saturating_add(1))
            .read_to_string(&mut text)?;
        if u64::try_from(text.len()).map_err(|_| invalid())? > CONFIG_LIMIT {
            return Err(invalid());
        }
        let config: Config = toml::from_str(&text).map_err(|_| invalid())?;
        if config.mailboxes.is_empty()
            || config.mailboxes.len() > MAX_MAILBOXES
            || !config.storage.is_absolute()
        {
            return Err(invalid());
        }
        let directory = config.storage.canonicalize()?;
        if !directory.is_dir() {
            return Err(invalid());
        }
        let mut mailboxes: Vec<Mailbox> = Vec::with_capacity(config.mailboxes.len());
        for (name, item) in config.mailboxes {
            let source = Zeroizing::new(item.capability);
            let capability = Zeroizing::new(
                *blake3::Hash::from_hex(source.as_bytes())
                    .map_err(|_| invalid())?
                    .as_bytes(),
            );
            let digest = credential(capability.as_slice());
            if name.is_empty()
                || name.len() > 128
                || capability.iter().all(|byte| *byte == 0)
                || !(1..=MAX_MAILBOX_BYTES).contains(&item.max_bytes)
                || !(1..=MAX_TTL_SECONDS).contains(&item.ttl_seconds)
                || mailboxes.iter().any(|item| item.capability == digest)
            {
                return Err(invalid());
            }
            let file = blake3::derive_key("kasanagi relay mailbox local name v1", name.as_bytes());
            let path = directory.join(format!("{}.mailbox", blake3::Hash::from_bytes(file)));
            mailboxes.push(Mailbox {
                capability: digest,
                path,
                max_bytes: item.max_bytes,
                ttl_seconds: item.ttl_seconds,
            });
        }
        let lock = directory.join("kasanagi-mailboxes.lock");
        let target =
            storage::WriteTarget::within("lock Kasanagi mailbox storage", &directory, &lock)
                .map_err(|_| invalid())?;
        let exclusive = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(target.as_path())?;
        exclusive.try_lock().map_err(|_| invalid())?;
        Ok(Self(Arc::new(Directory {
            _exclusive: exclusive,
            writer: Mutex::new(()),
            mailboxes,
            next_expiration: AtomicU64::new(0),
            changed: Notify::new(),
            clock,
        })))
    }

    fn authenticate(&self, value: &[u8]) -> Option<usize> {
        if value.len() != CAPABILITY_BYTES {
            return None;
        }
        let digest = credential(value);
        let mut result = None;
        for (index, mailbox) in self.0.mailboxes.iter().enumerate() {
            if mailbox.capability == digest {
                result = Some(index);
            }
        }
        result
    }

    fn command(&self, mailbox: usize, request: Request<'_>, now: u64) -> io::Result<Vec<u8>> {
        let mailbox = self.0.mailboxes.get(mailbox).ok_or_else(invalid)?;
        let _writer = self.0.writer.lock().map_err(|_| invalid())?;
        let uploading = matches!(request, Request::Put { .. });
        let response = store::respond(mailbox, request, now)?;
        if uploading && response == [0] {
            let expiration = now.saturating_add(mailbox.ttl_seconds);
            if expiration
                < self
                    .0
                    .next_expiration
                    .fetch_min(expiration, Ordering::AcqRel)
            {
                self.0.changed.notify_one();
            }
        }
        Ok(response)
    }

    pub(super) async fn maintain(self) {
        loop {
            let Ok(now) = self.now() else {
                tokio::time::sleep(Duration::from_secs(RETRY_SECONDS)).await;
                continue;
            };
            let expiration = self.0.next_expiration.load(Ordering::Acquire);
            if expiration == NO_EXPIRATION {
                self.0.changed.notified().await;
            } else if now >= expiration {
                let sweep = self.clone();
                if tokio::task::spawn_blocking(move || sweep.expire(now))
                    .await
                    .is_err()
                {
                    tokio::time::sleep(Duration::from_secs(RETRY_SECONDS)).await;
                }
            } else {
                tokio::select! {
                    () = self.0.changed.notified() => {}
                    () = tokio::time::sleep(Duration::from_secs(expiration.saturating_sub(now))) => {}
                }
            }
        }
    }

    fn expire(&self, now: u64) {
        let Ok(_writer) = self.0.writer.lock() else {
            self.0
                .next_expiration
                .store(NO_EXPIRATION, Ordering::Release);
            return;
        };
        let earliest = self
            .0
            .mailboxes
            .iter()
            .fold(NO_EXPIRATION, |earliest, mailbox| {
                match store::expire(mailbox, now) {
                    Ok(Some(next)) => earliest.min(next),
                    Ok(None) => earliest,
                    Err(_storage) => earliest.min(now.saturating_add(RETRY_SECONDS)),
                }
            });
        self.0.next_expiration.store(earliest, Ordering::Release);
    }

    fn now(&self) -> io::Result<u64> {
        let now = (self.0.clock)().map_err(|_| invalid())?;
        now.value().checked_div(1_000).ok_or_else(invalid)
    }
}

fn credential(bytes: &[u8]) -> blake3::Hash {
    blake3::Hash::from_bytes(blake3::derive_key(
        "kasanagi relay mailbox capability v1",
        bytes,
    ))
}

#[cfg(unix)]
fn private_config(file: &File) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let metadata = file.metadata()?;
    if metadata.is_file() && metadata.permissions().mode() & 0o077 == 0 {
        Ok(())
    } else {
        Err(invalid())
    }
}

#[cfg(not(unix))]
fn private_config(file: &File) -> io::Result<()> {
    if file.metadata()?.is_file() {
        Ok(())
    } else {
        Err(invalid())
    }
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid Kasanagi mailbox configuration or storage",
    )
}

enum Request<'a> {
    Put { key: [u8; 16], ciphertext: &'a [u8] },
    Get { cursor: u64 },
}

fn request(bytes: &[u8]) -> Option<Request<'_>> {
    match bytes {
        [1, rest @ ..] => {
            let (key, ciphertext) = rest.split_at_checked(16)?;
            if !(1..=MAX_CIPHERTEXT).contains(&ciphertext.len()) {
                return None;
            }
            let Ok(key) = key.try_into() else {
                return None;
            };
            Some(Request::Put { key, ciphertext })
        }
        [2, cursor @ ..] => {
            let Ok(cursor) = cursor.try_into() else {
                return None;
            };
            Some(Request::Get {
                cursor: u64::from_be_bytes(cursor),
            })
        }
        _ => None,
    }
}

pub(super) async fn serve(mut device: Device, mailboxes: &Mailboxes) {
    device.limit(CAPABILITY_BYTES);
    let authorized = match tokio::time::timeout(HANDSHAKE_PATIENCE, device.recv()).await {
        Ok(Ok(Some(capability))) => mailboxes.authenticate(&capability),
        Ok(Ok(None) | Err(_)) | Err(_) => None,
    };
    if let Some(mailbox) = authorized {
        if let Err(_disconnected) = device.send(&[0]).await {
            return;
        }
        device.limit(MAX_CIPHERTEXT.saturating_add(17));
        let next = tokio::time::timeout(HANDSHAKE_PATIENCE, device.recv()).await;
        let response = match next {
            Ok(Ok(Some(frame))) => {
                let mailboxes = mailboxes.clone();
                tokio::task::spawn_blocking(move || {
                    let request = request(&frame).ok_or_else(invalid)?;
                    let now = mailboxes.now()?;
                    mailboxes.command(mailbox, request, now)
                })
                .await
            }
            Ok(Ok(None) | Err(_)) | Err(_) => {
                finish(device, &[2]).await;
                return;
            }
        };
        match response {
            Ok(Ok(bytes)) => finish(device, &bytes).await,
            Ok(Err(_)) | Err(_) => finish(device, &[2]).await,
        }
    } else {
        finish(device, &[2]).await;
    }
}

async fn finish(mut device: Device, bytes: &[u8]) {
    if let Ok(()) = device.send(bytes).await
        && let Err(_disconnected) = device.finish().await
    {}
}
