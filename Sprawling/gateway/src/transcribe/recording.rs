// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::io::Read as _;

use kernel::{AxCode, AxError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioType {
    Webm,
    Ogg,
    Mpeg,
    Mp4,
    Wav,
}

impl AudioType {
    pub const ALL: [AudioType; 5] = [
        AudioType::Webm,
        AudioType::Ogg,
        AudioType::Mpeg,
        AudioType::Mp4,
        AudioType::Wav,
    ];

    #[must_use]
    pub fn media_type(self) -> &'static str {
        match self {
            AudioType::Webm => "audio/webm",
            AudioType::Ogg => "audio/ogg",
            AudioType::Mpeg => "audio/mpeg",
            AudioType::Mp4 => "audio/mp4",
            AudioType::Wav => "audio/wav",
        }
    }

    pub fn of_media_type(media: &str) -> Result<AudioType, AxError> {
        match media.trim().to_ascii_lowercase().as_str() {
            "audio/webm" | "video/webm" => Ok(AudioType::Webm),
            "audio/ogg" => Ok(AudioType::Ogg),
            "audio/mpeg" | "audio/mp3" => Ok(AudioType::Mpeg),
            "audio/mp4" => Ok(AudioType::Mp4),
            "audio/wav" | "audio/x-wav" | "audio/wave" => Ok(AudioType::Wav),
            other => Err(AxError::failure(
                AxCode::InvalidArgs,
                "read a recording's container",
                other.to_owned(),
            )
            .with_recovery(format!(
                "record into one of {}",
                listed(|kind| kind.media_type().to_owned())
            ))),
        }
    }

    pub fn of_file_name(name: &str) -> Result<AudioType, AxError> {
        let declared = std::path::Path::new(name)
            .extension()
            .and_then(std::ffi::OsStr::to_str);
        AudioType::ALL
            .into_iter()
            .find(|kind| declared.is_some_and(|asked| kind.extension().eq_ignore_ascii_case(asked)))
            .ok_or_else(|| {
                AxError::failure(
                    AxCode::InvalidArgs,
                    "read a recording's container",
                    name.to_owned(),
                )
                .with_recovery(format!(
                    "name a recording whose file ends in one of {}",
                    listed(|kind| format!(".{}", kind.extension()))
                ))
            })
    }

    pub fn of_signature(head: &[u8]) -> Result<AudioType, AxError> {
        AudioType::ALL
            .into_iter()
            .find(|kind| kind.leads(head))
            .ok_or_else(|| {
                AxError::failure(
                    AxCode::InvalidArgs,
                    "read a recording's container",
                    "its leading bytes name none of the containers this city can send".to_owned(),
                )
                .with_recovery(format!(
                    "pass a recording in one of {}",
                    listed(|kind| kind.media_type().to_owned())
                ))
            })
    }

    fn leads(self, head: &[u8]) -> bool {
        match self {
            AudioType::Wav => {
                head.starts_with(b"RIFF") && head.get(8..12) == Some(b"WAVE".as_slice())
            }
            AudioType::Ogg => head.starts_with(b"OggS"),

            AudioType::Webm => head.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]),
            AudioType::Mp4 => head.get(4..8) == Some(b"ftyp".as_slice()),

            AudioType::Mpeg => {
                head.starts_with(b"ID3")
                    || matches!(head, [0xFF, second, ..] if second & 0xE0 == 0xE0)
            }
        }
    }

    fn extension(self) -> &'static str {
        self.file_name()
            .rsplit_once('.')
            .map_or("", |(_, extension)| extension)
    }

    #[must_use]
    pub fn file_name(self) -> &'static str {
        match self {
            AudioType::Webm => "recording.webm",
            AudioType::Ogg => "recording.ogg",
            AudioType::Mpeg => "recording.mp3",
            AudioType::Mp4 => "recording.mp4",
            AudioType::Wav => "recording.wav",
        }
    }
}

fn listed(spell: impl Fn(AudioType) -> String) -> String {
    AudioType::ALL
        .into_iter()
        .map(spell)
        .collect::<Vec<String>>()
        .join(", ")
}

pub(crate) const RECORDING_MAX_BYTES: usize = 25 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct Recording {
    bytes: Vec<u8>,
    kind: AudioType,
}

impl Recording {
    pub fn new(bytes: Vec<u8>, kind: AudioType) -> Result<Recording, AxError> {
        if bytes.is_empty() {
            return Err(AxError::failure(
                AxCode::InvalidArgs,
                "take a recording",
                "the recording carries no bytes",
            )
            .with_recovery("record something audible and send it again"));
        }
        if bytes.len() > RECORDING_MAX_BYTES {
            return Err(AxError::failure(
                AxCode::InvalidArgs,
                "take a recording",
                format!("the recording is {} bytes", bytes.len()),
            )
            .with_recovery(format!(
                "one recording is at most {RECORDING_MAX_BYTES} bytes; \
                 record a shorter one"
            )));
        }
        Ok(Recording { bytes, kind })
    }

    pub fn read_from(reader: impl std::io::Read, kind: AudioType) -> Result<Recording, AxError> {
        Recording::new(read_to_the_ceiling(reader)?, kind)
    }

    pub fn read_unlabelled(reader: impl std::io::Read) -> Result<Recording, AxError> {
        let bytes = read_to_the_ceiling(reader)?;
        let kind = AudioType::of_signature(&bytes)?;
        Recording::new(bytes, kind)
    }

    #[must_use]
    pub fn kind(&self) -> AudioType {
        self.kind
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

fn read_to_the_ceiling(reader: impl std::io::Read) -> Result<Vec<u8>, AxError> {
    let unreadable = |why: String| {
        AxError::failure(AxCode::StorageFatal, "take a recording", why)
            .with_recovery("name a recording this machine can read, or record it again")
    };
    let past_the_ceiling = u64::try_from(RECORDING_MAX_BYTES)
        .map_err(|err| unreadable(err.to_string()))?
        .saturating_add(1);
    let mut bytes = Vec::new();
    reader
        .take(past_the_ceiling)
        .read_to_end(&mut bytes)
        .map_err(|err| unreadable(err.to_string()))?;
    Ok(bytes)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]
mod tests {
    use super::*;

    #[test]
    fn a_container_this_city_cannot_send_is_refused_with_the_ones_it_can() {
        for kind in [
            AudioType::Webm,
            AudioType::Ogg,
            AudioType::Mpeg,
            AudioType::Mp4,
            AudioType::Wav,
        ] {
            assert_eq!(
                AudioType::of_media_type(kind.media_type()).unwrap(),
                kind,
                "{kind:?} is read back from the type it declares"
            );
        }

        assert_eq!(
            AudioType::of_media_type("AUDIO/WEBM").unwrap(),
            AudioType::Webm,
            "a media type is not case-sensitive"
        );
        let refused = AudioType::of_media_type("audio/flac").unwrap_err();
        assert_eq!(*refused.code(), AxCode::InvalidArgs);
        assert!(
            refused.recovery().contains("audio/webm"),
            "the refusal names what to record into instead: {}",
            refused.recovery()
        );
    }
}
