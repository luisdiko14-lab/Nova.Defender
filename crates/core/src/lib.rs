//! Shared, platform-neutral security primitives for NOVA SHIELD.
//! Detection is deliberately conservative: heuristic hits are reported as
//! suspicious, never represented as proof that a file is malicious.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, io, path::{Path, PathBuf}};
use thiserror::Error;
use walkdir::WalkDir;

const MAX_INSPECT_BYTES: u64 = 128 * 1024 * 1024;
const EICAR_MARKER: &[u8] = b"EICAR-STANDARD-ANTIVIRUS-TEST-FILE";

#[derive(Debug, Error)]
pub enum ShieldError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("file exceeds the current inspection limit ({MAX_INSPECT_BYTES} bytes)")]
    TooLarge,
    #[error("quarantine requires explicit confirmation")]
    ConfirmationRequired,
    #[error("invalid path: {0}")]
    InvalidPath(String),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Severity { Informational, Suspicious, High }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanFinding {
    pub path: PathBuf,
    pub sha256: String,
    pub size_bytes: u64,
    pub severity: Severity,
    pub indicators: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarantineRecord {
    pub original_path: PathBuf,
    pub stored_path: PathBuf,
    pub sha256: String,
    pub quarantined_unix_seconds: u64,
}

pub fn scan_file(path: impl AsRef<Path>) -> Result<ScanFinding, ShieldError> {
    let path = path.as_ref();
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(ShieldError::InvalidPath(path.display().to_string()));
    }
    if metadata.len() > MAX_INSPECT_BYTES {
        return Err(ShieldError::TooLarge);
    }
    let bytes = fs::read(path)?;
    let digest = Sha256::digest(&bytes);
    let sha256 = digest.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let mut indicators = Vec::new();
    if bytes.windows(EICAR_MARKER.len()).any(|w| w == EICAR_MARKER) {
        indicators.push("eicar_test_signature".to_string());
    }
    let severity = if indicators.iter().any(|i| i == "eicar_test_signature") {
        Severity::High
    } else {
        Severity::Informational
    };
    Ok(ScanFinding {
        path: path.to_path_buf(), sha256, size_bytes: metadata.len(), severity, indicators,
    })
}

pub fn scan_path(path: impl AsRef<Path>) -> Vec<Result<ScanFinding, ShieldError>> {
    let path = path.as_ref();
    if path.is_file() { return vec![scan_file(path)]; }
    WalkDir::new(path).follow_links(false).into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| scan_file(entry.path()))
        .collect()
}

/// Move a file into a private quarantine directory. The caller must obtain
/// explicit user confirmation before invoking this operation. Original data
/// is retained; this API intentionally has no permanent-delete operation.
pub fn quarantine_file(
    path: impl AsRef<Path>,
    quarantine_dir: impl AsRef<Path>,
    confirmed: bool,
) -> Result<QuarantineRecord, ShieldError> {
    if !confirmed { return Err(ShieldError::ConfirmationRequired); }
    let source = path.as_ref();
    let finding = scan_file(source)?;
    fs::create_dir_all(quarantine_dir.as_ref())?;
    let destination = quarantine_dir.as_ref().join(format!("{}.quarantined", finding.sha256));
    if destination.exists() {
        return Err(ShieldError::InvalidPath("quarantine destination already exists".into()));
    }
    fs::rename(source, &destination)?;
    let record = QuarantineRecord {
        original_path: source.to_path_buf(),
        stored_path: destination.clone(),
        sha256: finding.sha256,
        quarantined_unix_seconds: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(),
    };
    let manifest = quarantine_dir.as_ref().join("quarantine.jsonl");
    use std::io::Write;
    let mut log = fs::OpenOptions::new().create(true).append(true).open(manifest)?;
    writeln!(log, "{}", serde_json::to_string(&record)?)?;
    Ok(record)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn detects_eicar_test_marker() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("sample.txt");
        let mut f = fs::File::create(&file).unwrap();
        f.write_all(b"prefix EICAR-STANDARD-ANTIVIRUS-TEST-FILE suffix").unwrap();
        let finding = scan_file(file).unwrap();
        assert_eq!(finding.severity, Severity::High);
        assert!(finding.indicators.contains(&"eicar_test_signature".to_string()));
    }

    #[test]
    fn benign_file_is_not_flagged_as_malware() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("hello.txt");
        fs::write(&file, b"hello world").unwrap();
        let finding = scan_file(file).unwrap();
        assert_eq!(finding.severity, Severity::Informational);
        assert!(finding.indicators.is_empty());
    }

    #[test]
    fn quarantine_requires_confirmation_and_preserves_content() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("sample.txt");
        fs::write(&source, b"safe test data").unwrap();
        let qdir = dir.path().join("quarantine");
        assert!(matches!(quarantine_file(&source, &qdir, false), Err(ShieldError::ConfirmationRequired)));
        let record = quarantine_file(&source, &qdir, true).unwrap();
        assert!(!source.exists());
        assert_eq!(fs::read(record.stored_path).unwrap(), b"safe test data");
        assert!(qdir.join("quarantine.jsonl").exists());
    }
}
