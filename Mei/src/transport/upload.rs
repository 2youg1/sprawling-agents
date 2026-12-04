// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::io::{self, Write};
use std::sync::OnceLock;

use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::Value;

const MIN_BYTES: usize = 4096;
const MEMBER_BYTES: usize = 32 * 1024;

pub(super) fn gzip_enabled(addresses: &[std::net::SocketAddr]) -> crate::Result<bool> {
    let setting = std::env::var_os("MEI_GATEWAY_GZIP");
    let mode = setting.as_deref().unwrap_or(std::ffi::OsStr::new("auto"));
    match mode.to_str() {
        Some("auto") => Ok(addresses
            .iter()
            .any(|addr| !addr.ip().to_canonical().is_loopback())),
        Some("1") => Ok(true),
        Some("0") => Ok(false),
        _ => {
            let repair = if cfg!(windows) {
                "run `$env:MEI_GATEWAY_GZIP = 'auto'` in PowerShell, then start Mei again"
            } else {
                "run `export MEI_GATEWAY_GZIP=auto` in the shell, then start Mei again"
            };
            Err(crate::error::Diagnostic::new(
                crate::error::Code::Config,
                "read MEI_GATEWAY_GZIP",
                "the setting must be auto, 1, or 0",
                repair,
            )
            .with_path("MEI_GATEWAY_GZIP")
            .with_value(format!("{mode:?}"))
            .into())
        }
    }
}

pub(super) fn catalog_probe(catalog: &Value, enabled: bool) -> Option<OnceLock<bool>> {
    (enabled
        && catalog["data"]
            .as_array()
            .is_some_and(|models| models.iter().any(|m| m["magpie_label"].is_string())))
    .then(OnceLock::new)
}

fn supports_gzip(hello: &Value) -> bool {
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
    members: Vec<u8>,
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
            && client.magpie_gzip.as_ref().is_some_and(|known| {
                *known.get_or_init(|| {
                    client
                        .get("/api/hello", &client.probe, None)
                        .is_ok_and(|hello| supports_gzip(&hello))
                })
            })
        {
            let [members, tail] = self.encode(parts).map_err(|err| {
                crate::error::protocol(
                    "encode a gzip Messages request",
                    err.to_string(),
                    "keep the append-only history intact",
                )
            })?;
            if members.len().saturating_add(tail.len()) < length {
                return Ok(Body {
                    parts: [members, tail],
                    encoding: "Content-Encoding: gzip\r\n",
                });
            }
        }
        Ok(Body {
            parts,
            encoding: "",
        })
    }

    fn encode(&mut self, [history, settings]: [&[u8]; 2]) -> io::Result<[&[u8]; 2]> {
        let tail = history
            .get(self.consumed..)
            .ok_or_else(|| io::Error::other("encoded history shrank"))?;
        let tail = if tail.len() >= MEMBER_BYTES {
            member(&mut self.members, [tail, &[]], Compression::default())?;
            self.consumed = history.len();
            &[]
        } else {
            tail
        };
        self.tail.clear();
        member(&mut self.tail, [tail, settings], Compression::fast())?;
        Ok([&self.members, &self.tail])
    }
}

fn member(out: &mut Vec<u8>, parts: [&[u8]; 2], level: Compression) -> io::Result<()> {
    let start = out.len();
    let mut encoder = GzEncoder::new(&mut *out, level);
    let result = parts
        .into_iter()
        .try_for_each(|part| encoder.write_all(part))
        .and_then(|()| encoder.finish().map(|_| ()));
    if result.is_err() {
        out.truncate(start);
    }
    result
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test code")]
mod tests {
    use std::io::Read;

    use super::*;
    use flate2::read::MultiGzDecoder;
    use serde_json::json;

    #[test]
    fn only_supported_magpie_releases_enable_gzip() {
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
                supports_gzip(&json!({"name":name,"version":version})),
                allowed
            );
        }
    }

    #[test]
    fn the_public_probe_is_anonymous_and_only_confirmed_peers_receive_gzip() {
        use std::io::{BufRead, BufReader};
        use std::net::TcpListener;
        use std::thread;

        for (hello, gzip) in [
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
                        assert_eq!(head.contains("Content-Encoding: gzip\r\n"), gzip);
                        let length = head
                            .lines()
                            .find_map(|l| l.strip_prefix("Content-Length: "))
                            .unwrap()
                            .parse()
                            .unwrap();
                        let mut body = vec![0; length];
                        peer.read_exact(&mut body).unwrap();
                        if gzip {
                            let mut decoded = Vec::new();
                            MultiGzDecoder::new(body.as_slice())
                                .read_to_end(&mut decoded)
                                .unwrap();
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
            client.magpie_gzip = Some(OnceLock::new());
            assert_eq!(client.post(&value, &mut io::sink()).unwrap(), 42);
            assert!(
                matches!(client.post(&value, &mut io::sink()), Err(crate::Error::Body(body)) if body == "refused")
            );
            server.join().unwrap();
        }
    }

    #[test]
    fn sealed_members_survive_new_messages_and_decode_with_the_current_tail() {
        let mut upload = Upload::default();
        let mut history = Vec::new();
        let settings = br#"],"model":"route"}"#;
        for (extra, sealed) in [
            (13, 0),
            (MEMBER_BYTES, MEMBER_BYTES + 13),
            (17, MEMBER_BYTES + 13),
            (MEMBER_BYTES, 2 * MEMBER_BYTES + 30),
        ] {
            let old = upload.members.clone();
            history.extend(std::iter::repeat_n(b'x', extra));
            let [prefix, tail] = upload.encode([&history, settings]).unwrap();
            assert!(prefix.starts_with(&old));
            let mut decoded = Vec::new();
            MultiGzDecoder::new(prefix.chain(tail))
                .read_to_end(&mut decoded)
                .unwrap();
            assert_eq!(decoded, [history.as_slice(), settings].concat());
            assert_eq!(upload.consumed, sealed);
        }
    }
}
