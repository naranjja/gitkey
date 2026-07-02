use crate::error::{AppError, AppResult};
use crate::models::ssh_key::{SshFileType, SshFolderSummary, SshKey};
use crate::services::agent::list_loaded_fingerprints;
use crate::services::key_store::apply_label;
use crate::services::paths::{format_permissions, permissions_warning, ssh_dir};
use crate::services::process::{combined_output, run_tool};
use chrono::{DateTime, Local};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub fn scan_ssh_folder() -> AppResult<SshFolderSummary> {
    let dir = ssh_dir()?;
    fs::create_dir_all(&dir)?;

    let loaded_fps = list_loaded_fingerprints().unwrap_or_default();
    let mut keys = Vec::new();
    let mut warnings = Vec::new();
    let mut private_count = 0usize;
    let mut public_count = 0usize;

    let entries = fs::read_dir(&dir)?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .collect();
    files.sort();

    let pub_paths: HashSet<String> = files
        .iter()
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("pub"))
        .map(|p| p.to_string_lossy().to_string())
        .collect();

    for path in files {
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        let file_type = classify_file(&path, &filename);
        if file_type == SshFileType::Other
            || file_type == SshFileType::Config
            || file_type == SshFileType::KnownHosts
            || file_type == SshFileType::AuthorizedKeys
        {
            continue;
        }

        let is_private = file_type == SshFileType::PrivateKey;
        let is_public = file_type == SshFileType::PublicKey;

        if is_private {
            private_count += 1;
        }
        if is_public {
            public_count += 1;
        }

        let meta = fs::metadata(&path).ok();
        let modified_at = meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .map(format_datetime);
        let created_at = meta
            .as_ref()
            .and_then(|m| m.created().ok())
            .map(format_datetime);

        let (private_path, public_path, has_matching_pub) = if is_private {
            let pub_candidate = path.with_extension("pub");
            let pub_str = pub_candidate.to_string_lossy().to_string();
            let has_pub = pub_paths.contains(&pub_str);
            (
                Some(path.to_string_lossy().to_string()),
                has_pub.then(|| pub_str),
                has_pub,
            )
        } else if is_public {
            let private_candidate = path.with_extension("");
            (
                private_candidate.exists().then(|| {
                    private_candidate.to_string_lossy().to_string()
                }),
                Some(path.to_string_lossy().to_string()),
                true,
            )
        } else {
            (None, None, false)
        };

        let pub_for_fp = public_path
            .as_ref()
            .map(PathBuf::from)
            .or_else(|| private_path.as_ref().map(|p| PathBuf::from(format!("{p}.pub"))));

        let (key_type, fingerprint, comment) = pub_for_fp
            .as_ref()
            .filter(|p| p.exists())
            .map(|p| fingerprint_from_pub(p))
            .transpose()?
            .unwrap_or((None, None, None));

        let has_passphrase = if is_private {
            Some(detect_passphrase(&path))
        } else {
            None
        };

        let fp_norm = fingerprint
            .as_ref()
            .map(|f| normalize_fingerprint(f))
            .unwrap_or_default();
        let is_loaded = loaded_fps.iter().any(|lf| fingerprints_match(lf, &fp_norm));

        if let Some(w) = permissions_warning(&path, is_private) {
            warnings.push(format!("{filename}: {w}"));
        }

        let fallback_label = filename.trim_end_matches(".pub").to_string();
        let label = if is_private {
            apply_label(&filename, &fallback_label)
        } else {
            fallback_label
        };
        keys.push(SshKey {
            id: filename.clone(),
            label,
            filename,
            file_type,
            private_key_path: private_path,
            public_key_path: public_path,
            key_type,
            fingerprint_sha256: fingerprint,
            comment,
            has_passphrase,
            has_matching_pub,
            is_loaded_in_agent: is_loaded,
            permissions: format_permissions(&path),
            permissions_warning: permissions_warning(&path, is_private),
            created_at,
            modified_at,
        });
    }

    keys.sort_by(|a, b| a.filename.cmp(&b.filename));

    Ok(SshFolderSummary {
        ssh_dir: dir.to_string_lossy().to_string(),
        private_key_count: private_count,
        public_key_count: public_count,
        keys,
        warnings,
    })
}

pub fn read_public_key(path: &str) -> AppResult<(String, String)> {
    let p = PathBuf::from(path);
    if !p.exists() {
        return Err(AppError::msg("Public key file not found"));
    }
    if !path.ends_with(".pub") {
        return Err(AppError::msg("Only public key files can be read by default"));
    }
    let content = fs::read_to_string(&p)?;
    let (_, fingerprint, _) = fingerprint_from_pub(&p)?;
    Ok((content.trim().to_string(), fingerprint.unwrap_or_default()))
}

pub fn read_private_key(path: &str, confirmed: bool) -> AppResult<String> {
    if !confirmed {
        return Err(AppError::msg(
            "Confirmation required before revealing private key",
        ));
    }
    let p = PathBuf::from(path);
    if p.extension().and_then(|e| e.to_str()) == Some("pub") {
        return Err(AppError::msg("Cannot reveal public key as private key"));
    }
    let content = fs::read_to_string(&p)?;
    if !content.contains("PRIVATE KEY") {
        return Err(AppError::msg("File does not appear to be a private key"));
    }
    Ok(content)
}

fn classify_file(path: &Path, filename: &str) -> SshFileType {
    if filename == "config" {
        return SshFileType::Config;
    }
    if filename == "known_hosts" {
        return SshFileType::KnownHosts;
    }
    if filename == "authorized_keys" {
        return SshFileType::AuthorizedKeys;
    }
    if filename.ends_with(".pub") {
        return SshFileType::PublicKey;
    }
    if let Ok(content) = fs::read_to_string(path) {
        if content.contains("PRIVATE KEY") {
            return SshFileType::PrivateKey;
        }
        if content.starts_with("ssh-") || content.starts_with("ecdsa-") {
            return SshFileType::PublicKey;
        }
    }
    SshFileType::Other
}

fn detect_passphrase(path: &Path) -> bool {
    if let Ok(content) = fs::read_to_string(path) {
        return content.contains("ENCRYPTED")
            || content.contains("Proc-Type: 4,ENCRYPTED")
            || content.contains("aes256-ctr")
                && content.contains("bcrypt")
                && content.contains("OPENSSH PRIVATE KEY");
    }
    false
}

fn fingerprint_from_pub(path: &Path) -> AppResult<(Option<String>, Option<String>, Option<String>)> {
    let content = fs::read_to_string(path)?;
    let parts: Vec<&str> = content.split_whitespace().collect();
    let key_type = parts.first().map(|s| s.to_string());
    let comment = parts.get(2).map(|s| s.to_string());

    let output = run_tool("ssh-keygen", &["-lf", &path.to_string_lossy()])?;
    let text = combined_output(&output);
    let fingerprint = text
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .map(|s| s.to_string());

    Ok((key_type, fingerprint, comment))
}

fn format_datetime(dt: std::time::SystemTime) -> String {
    let datetime: DateTime<Local> = dt.into();
    datetime.format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn normalize_fingerprint(fp: &str) -> String {
    fp.replace("SHA256:", "")
        .trim()
        .to_lowercase()
}

pub fn fingerprints_match(a: &str, b: &str) -> bool {
    let na = normalize_fingerprint(a);
    let nb = normalize_fingerprint(b);
    !na.is_empty() && (na == nb || na.ends_with(&nb) || nb.ends_with(&na))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprints_match_normalized() {
        assert!(fingerprints_match(
            "SHA256:abc123",
            "abc123"
        ));
    }
}
