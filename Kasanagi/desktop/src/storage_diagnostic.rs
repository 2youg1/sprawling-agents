// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::path::{Path, PathBuf};

use kasanagi::project_store::StoreError;

#[derive(Debug)]
pub(crate) enum StorageAction {
    Open,
    OpenCached,
    Create,
    Export,
    Restore { backup: PathBuf },
    Erase,
}

#[derive(Debug)]
pub(crate) struct StorageDiagnostic {
    action: StorageAction,
    path: PathBuf,
    cause: StoreError,
}

impl StorageAction {
    fn label(&self) -> &'static str {
        match self {
            Self::Open => "Open Project",
            Self::OpenCached => "Open cached copy",
            Self::Create => "Create Project",
            Self::Export => "Export backup",
            Self::Restore { .. } => "Restore cached Project",
            Self::Erase => "Erase local Project",
        }
    }

    fn subject(&self) -> &'static str {
        match self {
            Self::Export => "Encrypted backup destination",
            Self::Restore { .. } => "New Project file for the encrypted backup",
            _ => "Encrypted Project file",
        }
    }

    fn missing_path_fix(&self) -> &'static str {
        match self {
            Self::Create | Self::Export => {
                "Choose a new file in an existing writable folder, then retry."
            }
            Self::Restore { .. } => {
                "Select an existing Encrypted backup file and a New Project file inside an existing writable folder, then select Restore cached Project."
            }
            _ => {
                "Locate the existing Project file in the file manager, update Project file path, then retry."
            }
        }
    }

    fn path_access_fix(&self) -> &'static str {
        match self {
            Self::Create | Self::Export | Self::Restore { .. } => {
                "Select a new destination in a folder writable by this account, then retry."
            }
            _ => {
                "In your file manager, grant this account read and write access to the selected Project and its folder, then retry."
            }
        }
    }
}

impl StorageDiagnostic {
    pub(crate) fn new(action: StorageAction, path: &Path, cause: StoreError) -> Self {
        Self {
            action,
            path: path.to_path_buf(),
            cause,
        }
    }

    pub(crate) fn is_passphrase_error(&self) -> bool {
        matches!(
            self.cause,
            StoreError::BadPassphraseOrFormat | StoreError::InvalidPassphrase
        )
    }

    fn details(&self) -> (&'static str, &'static str, &'static str, String) {
        let action = self.action.label();
        let (code, value, rule, resolution) = match self.cause {
            StoreError::Busy => (
                "E_PROJECT_BUSY", "locked",
                "One process at a time can hold this Project and its independent checkpoint.",
                format!("Close the Project in the other Kasanagi window or quit the process holding it, then select {action} again."),
            ),
            StoreError::AccessDenied => (
                "E_PROJECT_ACCESS_DENIED", "access denied",
                "The filesystem must allow the Project operation and any required SQLite journal writes.",
                self.action.path_access_fix().into(),
            ),
            StoreError::PathMissing => (
                "E_PROJECT_PATH_MISSING", "missing file or folder",
                "The selected input file and the destination folder must exist.",
                self.action.missing_path_fix().into(),
            ),
            StoreError::NotFound => (
                "E_PROJECT_RECORD_MISSING", "required Project record missing",
                "The selected encrypted store must contain its required Project records.",
                "Select a complete Project file or restore a previously verified encrypted backup.".into(),
            ),
            StoreError::Exists => (
                "E_PROJECT_PATH_EXISTS", "existing destination",
                "A new Project or backup requires an unused destination.",
                format!("Enter a new filename in an existing writable folder, then select {action} again."),
            ),
            StoreError::InvalidPassphrase => (
                "E_PROJECT_INVALID_PASSPHRASE", "passphrase withheld",
                "A Project passphrase must contain 1 to 1024 UTF-8 bytes and no NUL characters.",
                format!("Enter a valid passphrase in the passphrase field, then select {action} again."),
            ),
            StoreError::BadPassphraseOrFormat => (
                "E_PROJECT_UNLOCK_FAILED", "passphrase withheld",
                "The selected encrypted file must have a supported format and match its passphrase.",
                match self.action {
                    StorageAction::Restore { .. } => "Select the original encrypted backup and enter its matching Backup passphrase, then select Restore cached Project.".into(),
                    _ => format!("Select the original encrypted Project file and enter its matching Project passphrase, then select {action} again."),
                },
            ),
            StoreError::TrustMismatch => (
                "E_PROJECT_TRUST_MISMATCH", "checkpoint does not match",
                "Protected Project actions require the file to match this device's independent current checkpoint.",
                "Select the current local Project file and choose Open Project. For a preserved older copy, choose Open cached copy to read and draft.".into(),
            ),
            StoreError::TrustUnavailable | StoreError::AuthorityRequired => (
                "E_PROJECT_TRUST_UNAVAILABLE", "current checkpoint unavailable",
                "Protected Project actions require this device's readable and writable independent checkpoint.",
                "Use the operating-system account that last held this Project, verify write access to its application state directory, then reopen the current Project file.".into(),
            ),
            StoreError::TrustErased => (
                "E_PROJECT_TRUST_ERASED", "local identity revoked",
                "A permanently revoked local Project identity cannot be unlocked again on this device.",
                "Choose a different Project file, or select Create Project with a new filename to start a separate Project.".into(),
            ),
            StoreError::EraseUnverified => (
                "E_PROJECT_ERASE_UNVERIFIED", "local identity revoked",
                "The selected local file and its SQLite journal must all be verified erased.",
                erase_recovery().into(),
            ),
            StoreError::DuressTargetChanged => (
                "E_PROJECT_ERASE_TARGET_CHANGED", "selected file differs",
                "The local cutoff request is bound to the originally enrolled encrypted Project file.",
                "Select the original enrolled file at its saved path before retrying the local cutoff.".into(),
            ),
            StoreError::UnsupportedCipherBackend => (
                "E_PROJECT_CIPHER_BACKEND", "unsupported encrypted storage backend",
                "The installed SQLCipher and SQLite versions must match the desktop build.",
                "Install the current signed desktop package for this platform, then retry with the same encrypted file.".into(),
            ),
            StoreError::ReopenRequired => (
                "E_PROJECT_REOPEN_REQUIRED", "uncertain transaction result",
                "The last write must be verified before another Project operation.",
                "Close the Project and reopen the selected file to check its current state before retrying.".into(),
            ),
            _ => (
                "E_PROJECT_STORAGE", "storage operation failed",
                "The encrypted store must complete the operation before the desktop can report success.",
                format!("Verify that the selected file and its folder are available to this account, then retry {action}."),
            ),
        };
        if matches!(self.action, StorageAction::Erase) && !matches!(self.cause, StoreError::Busy) {
            return (code, value, rule, erase_recovery().into());
        }
        (code, value, rule, resolution)
    }
}

fn erase_recovery() -> &'static str {
    "Close Kasanagi. To finish the requested erasure, use your file manager to remove the selected Project file and any matching -wal, -shm and -journal files. Verify that none remain."
}

impl Display for StorageDiagnostic {
    fn fmt(&self, out: &mut Formatter<'_>) -> fmt::Result {
        let (code, value, rule, resolution) = self.details();
        writeln!(out, "```toml")?;
        toml_field(out, "code", code)?;
        toml_field(out, "action", self.action.label())?;
        toml_field(out, "subject", self.action.subject())?;
        toml_field(out, "path", &self.path.to_string_lossy())?;
        if let StorageAction::Restore { backup } = &self.action {
            toml_field(out, "backup_path", &backup.to_string_lossy())?;
        }
        toml_field(out, "value", value)?;
        toml_field(out, "rule", rule)?;
        toml_field(out, "resolution", &resolution)?;
        out.write_str("```")
    }
}

impl Error for StorageDiagnostic {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}

pub(crate) fn toml_field(out: &mut Formatter<'_>, name: &str, value: &str) -> fmt::Result {
    write!(out, "{name} = \"")?;
    for character in value.chars() {
        match character {
            '"' => out.write_str("\\\"")?,
            '\\' => out.write_str("\\\\")?,
            '\n' => out.write_str("\\n")?,
            '\r' => out.write_str("\\r")?,
            '\t' => out.write_str("\\t")?,
            c if c.is_control()
                || matches!(c, '`' | '\u{061c}' | '\u{200e}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}') =>
            {
                write!(out, "\\u{:04X}", u32::from(c))?;
            }
            c => write!(out, "{c}")?,
        }
    }
    writeln!(out, "\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busy_diagnostic_preserves_ui_action_selected_path_and_source() {
        let path = Path::new("/fixtures/locked project.db");
        for (action, label) in [
            (StorageAction::Open, "Open Project"),
            (StorageAction::OpenCached, "Open cached copy"),
            (StorageAction::Create, "Create Project"),
            (
                StorageAction::Restore {
                    backup: PathBuf::from("/fixtures/archive.db"),
                },
                "Restore cached Project",
            ),
            (StorageAction::Erase, "Erase local Project"),
        ] {
            let diagnostic = StorageDiagnostic::new(action, path, StoreError::Busy);
            let rendered = diagnostic.to_string();
            assert!(rendered.starts_with("```toml\ncode = \"E_PROJECT_BUSY\"\n"));
            assert!(rendered.contains(&format!("action = \"{label}\"")));
            assert!(rendered.contains("path = \"/fixtures/locked project.db\""));
            assert!(rendered.contains("Close the Project in the other Kasanagi window"));
            assert!(rendered.ends_with("\n```"));
            assert!(matches!(
                diagnostic.source().and_then(|error| error.downcast_ref()),
                Some(StoreError::Busy)
            ));
        }
    }

    #[test]
    fn path_fields_round_trip_quotes_windows_separators_and_controls() {
        let selected = "C:\\Project files\\\"report\"\n```toml\t\u{7f}\u{202e}.db";
        let backup = "\\\\server\\backups\\original.db";
        let diagnostic = StorageDiagnostic::new(
            StorageAction::Restore {
                backup: PathBuf::from(backup),
            },
            Path::new(selected),
            StoreError::BadPassphraseOrFormat,
        );
        let rendered = diagnostic.to_string();
        for (key, expected) in [("path = ", selected), ("backup_path = ", backup)] {
            let quoted = rendered
                .lines()
                .find_map(|line| line.strip_prefix(key))
                .expect("path field");
            assert_eq!(
                serde_json::from_str::<String>(quoted).expect("quoted path"),
                expected
            );
        }
        assert_eq!(
            rendered
                .lines()
                .filter(|line| line.starts_with("```"))
                .count(),
            2
        );
        assert!(!rendered.contains('\u{202e}') && !rendered.contains('\u{7f}'));
        assert!(rendered.contains("value = \"passphrase withheld\""));
    }

    #[test]
    fn common_storage_failures_have_distinct_codes() {
        for (error, code) in [
            (StoreError::BadPassphraseOrFormat, "E_PROJECT_UNLOCK_FAILED"),
            (StoreError::TrustMismatch, "E_PROJECT_TRUST_MISMATCH"),
            (StoreError::PathMissing, "E_PROJECT_PATH_MISSING"),
            (StoreError::Exists, "E_PROJECT_PATH_EXISTS"),
            (StoreError::AccessDenied, "E_PROJECT_ACCESS_DENIED"),
        ] {
            let rendered = StorageDiagnostic::new(
                StorageAction::Open,
                Path::new("/fixtures/project.db"),
                error,
            )
            .to_string();
            assert!(rendered.contains(&format!("code = \"{code}\"")));
            assert!(rendered.contains("\nresolution = \""));
        }
    }
}
