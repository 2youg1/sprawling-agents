// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::io::{self, Read};
use std::sync::OnceLock;

use serde_json::Value;

const MIN_BYTES: usize = 4096;
const FRAME_BYTES: usize = 32 * 1024;
const REFINE_REUSES: u8 = 8;
const REFINE_BYTES: std::ops::RangeInclusive<usize> = 1024 * 1024..=4 * 1024 * 1024;

pub(super) enum Compression {
    Disabled,
    Automatic,
    Explicit,
}

impl Compression {
    pub(super) fn from_env(addresses: &[std::net::SocketAddr]) -> crate::Result<Self> {
        let setting = std::env::var_os("MEI_GATEWAY_COMPRESSION");
        let mode = setting.as_deref().unwrap_or(std::ffi::OsStr::new("auto"));
        match mode.to_str() {
            Some("auto") => Ok(
                if addresses
                    .iter()
                    .any(|addr| !addr.ip().to_canonical().is_loopback())
                {
                    Self::Automatic
                } else {
                    Self::Disabled
                },
            ),
            Some("1") => Ok(Self::Explicit),
            Some("0") => Ok(Self::Disabled),
            _ => {
                let repair = if cfg!(windows) {
                    "run `$env:MEI_GATEWAY_COMPRESSION = 'auto'` in PowerShell, then start Mei again"
                } else {
                    "run `export MEI_GATEWAY_COMPRESSION=auto` in the shell, then start Mei again"
                };
                Err(crate::error::Diagnostic::new(
                    crate::error::Code::Config,
                    "read MEI_GATEWAY_COMPRESSION",
                    "the setting must be auto, 1, or 0",
                    repair,
                )
                .with_path("MEI_GATEWAY_COMPRESSION")
                .with_value(format!("{mode:?}"))
                .into())
            }
        }
    }

    pub(super) fn probe(self, catalog: &Value) -> Option<Probe> {
        let keyed = match self {
            Self::Explicit => true,
            Self::Automatic
                if catalog["data"]
                    .as_array()
                    .is_some_and(|models| models.iter().any(|m| m["magpie_label"].is_string())) =>
            {
                false
            }
            Self::Disabled | Self::Automatic => return None,
        };
        Some(Probe {
            keyed,
            supported: OnceLock::new(),
        })
    }
}

pub(super) struct Probe {
    keyed: bool,
    supported: OnceLock<bool>,
}

impl Probe {
    fn supports_zstd(&self, client: &super::Client) -> bool {
        *self.supported.get_or_init(|| {
            client
                .get(
                    "/api/hello",
                    &client.probe,
                    self.keyed.then_some(client.key.as_str()),
                )
                .is_ok_and(|hello| supports_zstd(&hello))
        })
    }
}

fn supports_zstd(hello: &Value) -> bool {
    let Some(version) = hello.get("version").and_then(Value::as_str) else {
        return false;
    };
    if hello["name"] != "magpie" || !version.bytes().all(|b| b == b'.' || b.is_ascii_digit()) {
        return false;
    }
    let mut parts = version.split('.').map(str::parse::<u32>);
    matches!((parts.next(), parts.next(), parts.next(), parts.next()),
        (Some(Ok(major)), Some(Ok(minor)), Some(Ok(patch)), None) if (major, minor, patch) >= (0, 1, 1108))
}

pub(super) struct Body<'a> {
    pub(super) parts: [&'a [u8]; 2],
    pub(super) encoding: &'static str,
}

#[derive(Debug, Default)]
pub(crate) struct Upload {
    consumed: usize,
    large_reuses: u8,
    frames: Vec<u8>,
    tail: Vec<u8>,
}

impl Upload {
    pub(super) fn body<'a>(
        &'a mut self,
        parts: [&'a [u8]; 2],
        client: &super::Client,
    ) -> crate::Result<Body<'a>> {
        let [history, settings] = parts;
        let length = history.len().saturating_add(settings.len());
        if length >= MIN_BYTES
            && client
                .compression_probe
                .as_ref()
                .is_some_and(|probe| probe.supports_zstd(client))
        {
            let [frames, tail] = self.encode(parts).map_err(|err| {
                crate::error::protocol(
                    "encode a Zstandard Messages request",
                    err.to_string(),
                    "keep the append-only history intact",
                )
            })?;
            if frames.len().saturating_add(tail.len()) < length {
                return Ok(Body {
                    parts: [frames, tail],
                    encoding: "Content-Encoding: zstd\r\n",
                });
            }
        }
        Ok(Body {
            parts,
            encoding: "",
        })
    }

    fn encode(&mut self, [history, settings]: [&[u8]; 2]) -> io::Result<[&[u8]; 2]> {
        let (sealed, tail) = history
            .split_at_checked(self.consumed)
            .ok_or_else(|| io::Error::other("encoded history shrank"))?;
        if self.large_reuses < REFINE_REUSES && REFINE_BYTES.contains(&sealed.len()) {
            self.large_reuses = self.large_reuses.saturating_add(1);
            if self.large_reuses == REFINE_REUSES
                && let Ok(refined) = zstd::bulk::compress(sealed, 19)
                && refined.len() < self.frames.len()
            {
                self.frames.clear();
                self.frames.extend_from_slice(&refined);
            }
        }
        let tail = if tail.len() >= FRAME_BYTES {
            encode_frame(&mut self.frames, [tail, &[]], 9)?;
            self.consumed = history.len();
            &[]
        } else {
            tail
        };
        self.tail.clear();
        encode_frame(&mut self.tail, [tail, settings], 1)?;
        Ok([&self.frames, &self.tail])
    }
}

fn encode_frame(out: &mut Vec<u8>, [left, right]: [&[u8]; 2], level: i32) -> io::Result<()> {
    let start = out.len();
    let result = zstd::stream::copy_encode(left.chain(right), &mut *out, level);
    if result.is_err() {
        out.truncate(start);
    }
    result
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test code")]
mod tests {
    use std::io::{Read, Write};

    use super::*;
    use serde_json::json;

    #[test]
    fn only_supported_magpie_releases_enable_zstd() {
        for (name, version, allowed) in [
            ("magpie", "0.1.1107", false),
            ("magpie", "0.1.1108", true),
            ("magpie", "0.1.4591", true),
            ("magpie", "1.0.0", true),
            ("other", "1.0.0", false),
            ("magpie", "dev", false),
            ("magpie", "0.1.1108-rc1", false),
            ("magpie", "0.1.+1108", false),
            ("magpie", "0.1.1108.0", false),
        ] {
            assert_eq!(
                supports_zstd(&json!({"name":name,"version":version})),
                allowed
            );
        }
    }

    #[test]
    fn the_public_probe_is_anonymous_and_only_confirmed_peers_receive_zstd() {
        use std::io::{BufRead, BufReader};
        use std::net::TcpListener;
        use std::thread;

        for (hello, compressed) in [
            (r#"{"name":"magpie","version":"0.1.4591"}"#, true),
            (r#"{"name":"magpie","version":"0.1.1107"}"#, false),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let base = format!("http://{}", listener.local_addr().unwrap());
            let value = json!({"messages": ["hello".repeat(2000)]});
            let expected = serde_json::to_vec(&value).unwrap();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                drop(listener);
                let mut peer = BufReader::new(stream);
                for step in 0..3 {
                    let mut head = String::new();
                    while !head.ends_with("\r\n\r\n") {
                        assert_ne!(peer.read_line(&mut head).unwrap(), 0);
                    }
                    let reply = if step == 0 {
                        assert!(head.starts_with("GET /api/hello "));
                        assert!(!head.contains("fixture-key"));
                        hello
                    } else {
                        assert!(head.starts_with("POST /v1/messages "));
                        assert!(head.contains("x-api-key: fixture-key\r\n"));
                        assert_eq!(head.contains("Content-Encoding: zstd\r\n"), compressed);
                        let length = head
                            .lines()
                            .find_map(|l| l.strip_prefix("Content-Length: "))
                            .unwrap()
                            .parse()
                            .unwrap();
                        let mut body = vec![0; length];
                        peer.read_exact(&mut body).unwrap();
                        if compressed {
                            let decoded = zstd::stream::decode_all(body.as_slice()).unwrap();
                            assert_eq!(decoded, expected);
                        } else {
                            assert_eq!(body, expected);
                        }
                        if step == 1 { "42" } else { "refused" }
                    };
                    let status = if step == 2 {
                        "415 Unsupported Media Type"
                    } else {
                        "200 OK"
                    };
                    write!(
                        peer.get_mut(),
                        "HTTP/1.1 {status}\r\nContent-Length: {}\r\n\r\n{reply}",
                        reply.len()
                    )
                    .unwrap();
                }
            });
            let mut client = super::super::Client::new(&base, "fixture-key".into()).unwrap();
            client.compression_probe =
                Compression::Automatic.probe(&json!({"data": [{"magpie_label": "Magpie"}]}));
            assert_eq!(client.post(&value, &mut io::sink()).unwrap(), 42);
            assert!(
                matches!(client.post(&value, &mut io::sink()), Err(crate::Error::Body(body)) if body == "refused")
            );
            server.join().unwrap();
        }
    }

    #[test]
    fn sealed_frames_survive_new_messages_and_decode_with_the_current_tail() {
        let mut upload = Upload::default();
        let mut history = Vec::new();
        let settings = br#"],"model":"route"}"#;
        for (extra, sealed) in [
            (13, 0),
            (FRAME_BYTES, FRAME_BYTES + 13),
            (17, FRAME_BYTES + 13),
            (FRAME_BYTES, 2 * FRAME_BYTES + 30),
        ] {
            let old = upload.frames.clone();
            history.extend(std::iter::repeat_n(b'x', extra));
            let [prefix, tail] = upload.encode([&history, settings]).unwrap();
            assert!(prefix.starts_with(&old));
            let decoded = zstd::stream::decode_all(prefix.chain(tail)).unwrap();
            assert_eq!(decoded, [history.as_slice(), settings].concat());
            assert_eq!(upload.consumed, sealed);
            assert_eq!(upload.large_reuses, 0);
        }
    }

    #[test]
    fn repeatedly_sent_history_is_refined_once_and_still_accepts_new_frames() {
        let mut history = Vec::new();
        for i in 0.. {
            writeln!(history, "package-{}/feature-{}/file-{i}", i % 311, i % 478).unwrap();
            if history.len() >= *REFINE_BYTES.start() {
                break;
            }
        }
        let mut upload = Upload::default();
        let settings = br#"],"model":"route"}"#;
        upload.encode([&history, settings]).unwrap();
        let initial = upload.frames.clone();
        for reuse in 1..=REFINE_REUSES {
            history.push(b' ');
            let [prefix, tail] = upload.encode([&history, settings]).unwrap();
            if reuse < REFINE_REUSES {
                assert_eq!(prefix, initial);
            } else {
                assert!(prefix.len() < initial.len());
            }
            let decoded = zstd::stream::decode_all(prefix.chain(tail)).unwrap();
            assert_eq!(decoded, [history.as_slice(), settings].concat());
        }
        let refined = upload.frames.clone();
        history.extend(std::iter::repeat_n(b'y', FRAME_BYTES));
        let [prefix, tail] = upload.encode([&history, settings]).unwrap();
        assert!(prefix.starts_with(&refined));
        assert_eq!(
            zstd::stream::decode_all(prefix.chain(tail)).unwrap(),
            [history.as_slice(), settings].concat()
        );
        assert_eq!(upload.large_reuses, REFINE_REUSES);
    }
}
