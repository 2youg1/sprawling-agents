// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::io;
use std::path::PathBuf;

use kasanagi::group::GroupError;
use kasanagi::project_store::StoreError;
use kasanagi::relay_client::RelayError;

use crate::relay_session::{RelayOperation, TransferKind};
use crate::storage_diagnostic::toml_field;

#[derive(Debug)]
pub(crate) struct TransferContext {
    action: TransferKind,
    endpoint: Option<String>,
    destination: Option<PathBuf>,
}

#[derive(Debug)]
pub(crate) struct RelayDiagnostic {
    context: TransferContext,
    cause: Box<dyn Error + Send + Sync>,
}

#[derive(Debug)]
pub(crate) enum LocalTransferError {
    Workspace,
    MissingAttachment,
}

impl Display for LocalTransferError {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Workspace => "the local Project store is unavailable",
            Self::MissingAttachment => "the verified note has no available attachment",
        })
    }
}

impl Error for LocalTransferError {}

impl TransferContext {
    pub(crate) fn for_operation(operation: &RelayOperation) -> Self {
        let (action, endpoint, destination) = match operation {
            RelayOperation::OpenGroup => (TransferKind::OpenGroup, None, None),
            RelayOperation::Send(client, _) => {
                (TransferKind::Send, Some(client.diagnostic_origin()), None)
            }
            RelayOperation::Fetch(client, _) => {
                (TransferKind::Fetch, Some(client.diagnostic_origin()), None)
            }
            RelayOperation::SaveAttachment(_, _, target) => {
                (TransferKind::SaveAttachment, None, Some(target.clone()))
            }
        };
        Self {
            action,
            endpoint,
            destination,
        }
    }

    pub(crate) fn fail(self, cause: Box<dyn Error + Send + Sync>) -> RelayDiagnostic {
        RelayDiagnostic {
            context: self,
            cause,
        }
    }
}

impl TransferKind {
    fn label(self) -> &'static str {
        match self {
            Self::OpenGroup => "Resume group ownership",
            Self::Send => "Deliver published note",
            Self::Fetch => "Retrieve next note",
            Self::SaveAttachment => "Save verified attachment",
        }
    }

    fn preparation(self) -> &'static str {
        match self {
            Self::OpenGroup => "Resume group ownership",
            Self::Send => "Prepare note delivery",
            Self::Fetch => "Prepare to fetch next note",
            Self::SaveAttachment => "Prepare to save attachment",
        }
    }

    fn subject(self) -> &'static str {
        match self {
            Self::OpenGroup => "Reader-group ownership",
            Self::Send | Self::Fetch => "Encrypted reader-group mailbox",
            Self::SaveAttachment => "Verified attachment destination",
        }
    }
}

type Details = (&'static str, &'static str, &'static str, &'static str);

impl RelayDiagnostic {
    fn details(&self) -> Details {
        if let Some(error) = self.cause.downcast_ref::<RelayError>() {
            return match error {
                RelayError::Unavailable => UNAVAILABLE,
                RelayError::Denied => (
                    "E_RELAY_MAILBOX_DENIED",
                    "mailbox access refused",
                    "The relay must recognize the capability for this reader-group mailbox.",
                    "Obtain the mailbox capability for this reader group from the relay operator and update Mailbox capability.",
                ),
                RelayError::MailboxFull => (
                    "E_RELAY_MAILBOX_FULL",
                    "mailbox quota reached",
                    "The configured mailbox needs space for the encrypted note.",
                    "Ask the relay operator to check the mailbox quota, or wait for older entries to expire.",
                ),
                RelayError::Conflict => CONFLICT,
                RelayError::BadFrame => (
                    "E_RELAY_FRAME_INVALID",
                    "invalid mailbox response",
                    "A mailbox message must match the supported framing and ciphertext size limits.",
                    "Confirm the correct HTTPS relay origin and mailbox protocol version with the relay operator.",
                ),
                RelayError::Origin | RelayError::Capability | RelayError::Certificate => (
                    "E_RELAY_CONFIGURATION",
                    "relay setup invalid",
                    "Delivery needs an HTTPS origin, a valid mailbox capability and usable TLS trust.",
                    "Re-enter the origin, mailbox capability and any independently verified TLS certificate fingerprint from the relay operator.",
                ),
            };
        }
        if let Some(error) = self.cause.downcast_ref::<GroupError>() {
            return group_details(error);
        }
        if let Some(error) = self.cause.downcast_ref::<io::Error>() {
            return file_details(error.kind());
        }
        match self.cause.downcast_ref::<LocalTransferError>() {
            Some(LocalTransferError::MissingAttachment) => (
                "E_RELAY_ATTACHMENT_MISSING",
                "verified attachment unavailable",
                "The selected received note must contain an available verified attachment.",
                "Open a verified group message containing the attachment and select Save attachment again.",
            ),
            Some(LocalTransferError::Workspace) => REOPEN,
            None => (
                "E_RELAY_TRANSFER_FAILED",
                "operation did not complete",
                "The operation needs an open trusted Project and a fresh verified checkpoint.",
                "Reopen the current Project and select the same page.",
            ),
        }
    }
}

impl Display for RelayDiagnostic {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        let (code, value, rule, repair) = self.details();
        let action = self.context.action;
        let resolution = format!(
            "{repair} Select {}. Copy checkpoint request, have the verified peer select Answer checkpoint request, paste the new reply, then select Verify and continue.",
            action.preparation(),
        );
        writeln!(out, "```toml")?;
        toml_field(out, "code", code)?;
        toml_field(out, "action", action.label())?;
        toml_field(out, "subject", action.subject())?;
        if let Some(endpoint) = &self.context.endpoint {
            toml_field(out, "endpoint", endpoint)?;
        }
        if let Some(path) = &self.context.destination {
            toml_field(out, "destination_path", &path.to_string_lossy())?;
        }
        toml_field(out, "value", value)?;
        toml_field(out, "rule", rule)?;
        toml_field(out, "checkpoint", "consumed")?;
        toml_field(out, "resolution", &resolution)?;
        out.write_str("```")
    }
}

impl Error for RelayDiagnostic {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.cause.as_ref())
    }
}

const UNAVAILABLE: Details = (
    "E_RELAY_UNAVAILABLE",
    "relay or TLS identity unavailable",
    "The HTTPS relay must be reachable and present a trusted TLS certificate.",
    "Confirm the relay is online and verify its HTTPS origin and TLS certificate fingerprint with its operator.",
);

const CONFLICT: Details = (
    "E_RELAY_REQUEST_CONFLICT",
    "request already holds different ciphertext",
    "Each request in this mailbox is bound to one ciphertext.",
    "Confirm this reader group uses its own mailbox and have the relay operator check the conflict before retrying this note.",
);

const REOPEN: Details = (
    "E_RELAY_PROJECT_REOPEN",
    "current trusted Project unavailable",
    "Only a trusted current Project can use a reader-group checkpoint.",
    "Close other local Project windows and select Open Project for the current file, then return to this page.",
);

fn group_details(error: &GroupError) -> Details {
    match error {
        GroupError::StaleCheckpoint => (
            "E_RELAY_CHECKPOINT_STALE",
            "expired or unmatched checkpoint",
            "A response must match this group and its current epoch and arrive within the checkpoint window.",
            "Check the verified peer fingerprint and ask that device to answer a new request from its current Project.",
        ),
        GroupError::FutureEpoch => (
            "E_RELAY_MEMBERSHIP_UPDATE_REQUIRED",
            "note belongs to a later membership epoch",
            "A verified note requires the membership update for its epoch.",
            "Ask the verified group owner for missing membership updates. Paste them in order in Group card or checkpoint request and select Apply group card for each.",
        ),
        GroupError::WrongOwner | GroupError::NotReader | GroupError::UnverifiedMember => (
            "E_RELAY_READER_UNVERIFIED",
            "required group authority missing",
            "The device must hold its verified reader or owner authority for the current group.",
            "Ask the verified group owner to confirm your device and current group membership. Apply any required membership update first.",
        ),
        GroupError::Held => (
            "E_RELAY_SCOPE_HELD",
            "saved scope does not authorize the operation",
            "The page, attached group, reader policy and selected note or attachment must agree.",
            "Reopen the page, check Page readers and the attached reader group, then select the authorized note or attachment again.",
        ),
        GroupError::MissingGroup | GroupError::WrongProject => (
            "E_RELAY_GROUP_UNAVAILABLE",
            "reader group unavailable on this page",
            "The selected reader group must exist on this device in the same Project.",
            "Open the correct Project and page. Ask the verified group owner for the Welcome card if this device still needs to join.",
        ),
        GroupError::InvalidWire => (
            "E_RELAY_WIRE_INVALID",
            "encrypted record or checkpoint card invalid",
            "The wire record must have the expected format, issuer and reader-group scope.",
            "Confirm the reader group or mailbox with the verified contact and ask for a current checkpoint response.",
        ),
        GroupError::InvalidAttachment => (
            "E_RELAY_ATTACHMENT_INVALID",
            "attachment did not verify",
            "Only an authenticated attachment can be saved.",
            "Ask the verified sender to confirm the attachment and select a verified group message containing the expected file.",
        ),
        GroupError::RequestConflict => CONFLICT,
        GroupError::RelayUnavailable => UNAVAILABLE,
        GroupError::Store(
            StoreError::Busy
            | StoreError::AuthorityRequired
            | StoreError::TrustMismatch
            | StoreError::TrustUnavailable
            | StoreError::ReopenRequired,
        ) => REOPEN,
        GroupError::Store(StoreError::TrustErased) => (
            "E_RELAY_PROJECT_REVOKED",
            "local Project authority revoked",
            "This device can no longer authenticate this Project’s protected operations.",
            "Use a verified device with trusted access to the current Project.",
        ),
        _ => (
            "E_RELAY_GROUP_OPERATION",
            "local reader-group operation failed",
            "The stored reader-group state must authenticate the operation.",
            "Reopen the current Project and confirm the page and membership with the verified group owner.",
        ),
    }
}

fn file_details(kind: io::ErrorKind) -> Details {
    match kind {
        io::ErrorKind::AlreadyExists => (
            "E_RELAY_ATTACHMENT_EXISTS",
            "destination already exists",
            "Saving a verified attachment requires an unused file path.",
            "Choose a new filename in Save attachment path.",
        ),
        io::ErrorKind::PermissionDenied
        | io::ErrorKind::ReadOnlyFilesystem
        | io::ErrorKind::NotFound => (
            "E_RELAY_ATTACHMENT_DESTINATION",
            "attachment destination unavailable",
            "The destination folder must exist and allow this account to write files.",
            "Choose a new filename in an existing writable folder in Save attachment path.",
        ),
        _ => (
            "E_RELAY_ATTACHMENT_WRITE",
            "attachment could not be saved",
            "The verified attachment must be fully written before the destination can be installed.",
            "Check available space and choose a new filename in an existing writable folder.",
        ),
    }
}

#[cfg(test)]
mod tests {
    use kasanagi::relay_client::MailboxClient;
    use secrecy::SecretString;

    use super::*;

    #[test]
    fn failed_fetch_reports_only_origin_and_requires_a_new_exchange() -> Result<(), RelayError> {
        let cap = "ab".repeat(32);
        let pin = "cd".repeat(32);
        let relay = MailboxClient::new(
            "https://[::1]:4433/",
            &SecretString::from(cap.clone()),
            Some(&pin),
        )?;
        let context = TransferContext::for_operation(&RelayOperation::Fetch(relay, None));
        let error = context.fail(RelayError::Unavailable.into());
        let text = error.to_string();
        assert!(matches!(
            error.source().and_then(|source| source.downcast_ref()),
            Some(RelayError::Unavailable)
        ));
        assert!(text.starts_with("```toml\ncode = \"E_RELAY_UNAVAILABLE\"\n"));
        assert!(text.ends_with("\n```"));
        assert!(text.contains("endpoint = \"https://[::1]:4433\""));
        assert!(text.contains("action = \"Retrieve next note\""));
        assert!(text.contains("checkpoint = \"consumed\""));
        for step in [
            "Prepare to fetch next note",
            "Copy checkpoint request",
            "Answer checkpoint request",
            "Verify and continue",
        ] {
            assert!(text.contains(step));
        }
        for private in [&cap[..], &pin[..], "/kasanagi/mailbox/v1"] {
            assert!(!text.contains(private));
        }
        Ok(())
    }

    #[test]
    fn scope_and_epoch_failures_name_a_matching_recovery_action() {
        let cases = [
            (
                TransferKind::Send,
                GroupError::StaleCheckpoint,
                "E_RELAY_CHECKPOINT_STALE",
                "Prepare note delivery",
            ),
            (
                TransferKind::Fetch,
                GroupError::FutureEpoch,
                "E_RELAY_MEMBERSHIP_UPDATE_REQUIRED",
                "Apply group card",
            ),
            (
                TransferKind::OpenGroup,
                GroupError::NotReader,
                "E_RELAY_READER_UNVERIFIED",
                "Resume group ownership",
            ),
        ];
        for (action, cause, code, remedy) in cases {
            let failure = TransferContext {
                action,
                endpoint: None,
                destination: None,
            }
            .fail(cause.into());
            let text = failure.to_string();
            assert!(text.contains(code) && text.contains(remedy));
        }
    }

    #[test]
    fn attachment_error_reports_escaped_destination_without_raw_engine_message() {
        let target = PathBuf::from("/fixture/report\n\"readers\".txt");
        let failure = TransferContext {
            action: TransferKind::SaveAttachment,
            endpoint: None,
            destination: Some(target),
        }
        .fail(io::Error::new(io::ErrorKind::AlreadyExists, "private backend message").into());
        let text = failure.to_string();
        assert!(text.contains("E_RELAY_ATTACHMENT_EXISTS"));
        assert!(text.contains("destination_path = \"/fixture/report\\n\\\"readers\\\".txt\""));
        assert!(text.contains("Choose a new filename in Save attachment path"));
        assert!(!text.contains("private backend message") && !text.contains("endpoint"));
    }
}
