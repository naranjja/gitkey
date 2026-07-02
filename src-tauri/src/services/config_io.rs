use crate::error::{AppError, AppResult};
use crate::models::ssh_host::{SshConfigBackup, SshHostEntry, UpsertHostRequest};
use crate::services::paths::{config_backups_dir, ssh_dir};
use chrono::Local;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

const START_MARKER_PREFIX: &str = "# gitkey:start profile_id=";
const END_MARKER_PREFIX: &str = "# gitkey:end profile_id=";

pub fn list_hosts() -> AppResult<Vec<SshHostEntry>> {
    let path = config_path();
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(&path)?;
    Ok(parse_config(&content))
}

pub fn upsert_managed_host(request: UpsertHostRequest) -> AppResult<Vec<SshHostEntry>> {
    validate_alias(&request.alias)?;

    let path = config_path();
    let mut content = if path.exists() {
        fs::read_to_string(&path)?
    } else {
        String::new()
    };

    let existing = parse_config(&content);
    if let Some(host) = existing.iter().find(|h| h.alias == request.alias) {
        if !host.is_managed && !request.confirm_unmanaged_overwrite {
            return Err(AppError::msg(
                "Host alias exists and is not managed by Gitkey. Confirm to overwrite.",
            ));
        }
    }

    backup_config(&path)?;
    let block = render_managed_block(&request);
    content = merge_managed_block(&content, &request.profile_id, &request.alias, &block);
    atomic_write(&path, &content)?;
    list_hosts()
}

pub fn delete_managed_host(alias: &str, profile_id: Option<&str>) -> AppResult<Vec<SshHostEntry>> {
    let path = config_path();
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(&path)?;
    backup_config(&path)?;
    let new_content = remove_managed_block(&content, alias, profile_id);
    atomic_write(&path, &new_content)?;
    list_hosts()
}

pub fn list_backups() -> AppResult<Vec<SshConfigBackup>> {
    let dir = config_backups_dir()?;
    let mut backups = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            let filename = path.file_name().unwrap().to_string_lossy().to_string();
            if filename.starts_with("gitkey-") {
                let created_at = entry
                    .metadata()?
                    .modified()
                    .ok()
                    .map(|t| {
                        chrono::DateTime::<Local>::from(t)
                            .format("%Y-%m-%d %H:%M:%S")
                            .to_string()
                    })
                    .unwrap_or_default();
                backups.push(SshConfigBackup {
                    filename: filename.clone(),
                    path: path.to_string_lossy().to_string(),
                    created_at,
                });
            }
        }
    }
    backups.sort_by(|a, b| b.filename.cmp(&a.filename));
    Ok(backups)
}

pub fn restore_backup(filename: &str) -> AppResult<Vec<SshHostEntry>> {
    if filename.contains(['/', '\\']) || filename.contains("..") {
        return Err(AppError::InvalidInput("Invalid backup filename".into()));
    }
    let backup_path = config_backups_dir()?.join(filename);
    if !backup_path.exists() {
        return Err(AppError::msg("Backup not found"));
    }
    let path = config_path();
    backup_config(&path)?;
    fs::copy(&backup_path, &path)?;
    list_hosts()
}

pub fn render_managed_block(request: &UpsertHostRequest) -> String {
    let profile_id = request.profile_id.clone().unwrap_or_else(|| "manual".into());
    let user = request.user.clone().unwrap_or_else(|| "git".into());
    let identities_only = request.identities_only.unwrap_or(true);
    let add_keys = request.add_keys_to_agent.unwrap_or(true);

    let mut lines = vec![
        format!("{START_MARKER_PREFIX}{profile_id}"),
        format!("Host {}", request.alias),
        format!("HostName {}", request.hostname),
        format!("User {}", user),
        format!("IdentityFile {}", request.identity_file),
        format!(
            "IdentitiesOnly {}",
            if identities_only { "yes" } else { "no" }
        ),
    ];

    if let Some(port) = request.port {
        lines.push(format!("Port {port}"));
    }
    lines.push(format!(
        "AddKeysToAgent {}",
        if add_keys { "yes" } else { "no" }
    ));

    #[cfg(target_os = "macos")]
    if request.use_keychain.unwrap_or(true) {
        lines.push("UseKeychain yes".into());
    }

    lines.push(format!("{END_MARKER_PREFIX}{profile_id}"));
    lines.join("\n")
}

pub fn parse_config(content: &str) -> Vec<SshHostEntry> {
    let lines: Vec<&str> = content.lines().collect();
    let mut hosts = Vec::new();
    let mut i = 0usize;

    while i < lines.len() {
        let line = lines[i].trim();
        if let Some(profile_id) = line.strip_prefix(START_MARKER_PREFIX) {
            let (entry, next) = parse_managed_block(&lines, i, profile_id.trim());
            hosts.push(entry);
            i = next;
            continue;
        }
        if line.to_lowercase().starts_with("host ") {
            let (entry, next) = parse_host_block(&lines, i, false, None);
            hosts.push(entry);
            i = next;
            continue;
        }
        i += 1;
    }
    hosts
}

fn parse_managed_block(lines: &[&str], start: usize, profile_id: &str) -> (SshHostEntry, usize) {
    let mut i = start + 1;
    while i < lines.len() && !lines[i].trim().starts_with(END_MARKER_PREFIX) {
        if lines[i].trim().to_lowercase().starts_with("host ") {
            return parse_host_block(lines, i, true, Some(profile_id.to_string()));
        }
        i += 1;
    }
    let end = (i < lines.len()).then(|| i + 1).unwrap_or(i);
    let raw = lines[start..end].join("\n");
    (
        SshHostEntry {
            alias: "unknown".into(),
            hostname: None,
            user: None,
            identity_file: None,
            identities_only: None,
            port: None,
            add_keys_to_agent: None,
            use_keychain: None,
            extra_options: BTreeMap::new(),
            is_managed: true,
            profile_id: Some(profile_id.to_string()),
            raw_block: raw,
        },
        end,
    )
}

fn parse_host_block(
    lines: &[&str],
    start: usize,
    is_managed: bool,
    profile_id: Option<String>,
) -> (SshHostEntry, usize) {
    let host_line = lines[start].trim();
    let alias = host_line
        .split_whitespace()
        .nth(1)
        .unwrap_or("unknown")
        .to_string();

    let mut hostname = None;
    let mut user = None;
    let mut identity_file = None;
    let mut identities_only = None;
    let mut port = None;
    let mut add_keys_to_agent = None;
    let mut use_keychain = None;
    let mut extra_options = BTreeMap::new();

    let mut i = start + 1;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            i += 1;
            continue;
        }
        if trimmed.to_lowercase().starts_with("host ") || trimmed.starts_with(END_MARKER_PREFIX) {
            break;
        }
        let lower = trimmed.to_lowercase();
        if let Some((key, value)) = lower.split_once(' ') {
            match key {
                "hostname" => hostname = Some(value.trim().to_string()),
                "user" => user = Some(value.trim().to_string()),
                "identityfile" => identity_file = Some(value.trim().to_string()),
                "identitiesonly" => {
                    identities_only = Some(value.trim() == "yes");
                }
                "port" => port = value.trim().parse().ok(),
                "addkeystoagent" => {
                    add_keys_to_agent = Some(value.trim() == "yes");
                }
                "usekeychain" => use_keychain = Some(value.trim() == "yes"),
                _ => {
                    extra_options.insert(key.to_string(), value.trim().to_string());
                }
            }
        }
        i += 1;
    }

    let raw_block = lines[start..i].join("\n");
    (
        SshHostEntry {
            alias,
            hostname,
            user,
            identity_file,
            identities_only,
            port,
            add_keys_to_agent,
            use_keychain,
            extra_options,
            is_managed,
            profile_id,
            raw_block,
        },
        i,
    )
}

fn merge_managed_block(
    content: &str,
    profile_id: &Option<String>,
    alias: &str,
    block: &str,
) -> String {
    let pid = profile_id.clone().unwrap_or_else(|| "manual".into());
    let without = remove_managed_block(content, alias, Some(&pid));
    let trimmed = without.trim_end();
    if trimmed.is_empty() {
        format!("{block}\n")
    } else {
        format!("{trimmed}\n\n{block}\n")
    }
}

fn remove_managed_block(content: &str, alias: &str, profile_id: Option<&str>) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim();
        if line.starts_with(START_MARKER_PREFIX) {
            let pid = line.strip_prefix(START_MARKER_PREFIX).unwrap_or("").trim();
            if profile_id.is_some_and(|p| p == pid) {
                i += 1;
                while i < lines.len() && !lines[i].trim().starts_with(END_MARKER_PREFIX) {
                    i += 1;
                }
                if i < lines.len() {
                    i += 1;
                }
                continue;
            }
        }
        if line.to_lowercase().starts_with("host ") {
            let host_alias = line.split_whitespace().nth(1).unwrap_or("");
            if host_alias == alias && profile_id.is_none() {
                i += 1;
                while i < lines.len() {
                    let t = lines[i].trim();
                    if t.is_empty() {
                        break;
                    }
                    if t.to_lowercase().starts_with("host ") || t.starts_with(START_MARKER_PREFIX) {
                        break;
                    }
                    i += 1;
                }
                continue;
            }
        }
        out.push(lines[i]);
        i += 1;
    }
    out.join("\n")
}

fn config_path() -> PathBuf {
    ssh_dir().unwrap_or_else(|_| PathBuf::from(".ssh")).join("config")
}

fn backup_config(path: &PathBuf) -> AppResult<()> {
    if !path.exists() {
        return Ok(());
    }
    let ts = Local::now().format("%Y%m%d-%H%M%S");
    let backup = config_backups_dir()?.join(format!("gitkey-{ts}"));
    fs::copy(path, backup)?;
    Ok(())
}

fn atomic_write(path: &PathBuf, content: &str) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, content)?;
    fs::rename(tmp, path)?;
    Ok(())
}

fn validate_alias(alias: &str) -> AppResult<()> {
    if alias.trim().is_empty() {
        return Err(AppError::InvalidInput("Host alias cannot be empty".into()));
    }
    if alias.contains([' ', '/', '\\', '*', '?']) {
        return Err(AppError::InvalidInput("Invalid host alias characters".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_simple_host() {
        let content = "Host github-personal\n  HostName github.com\n  User git\n";
        let hosts = parse_config(content);
        assert_eq!(hosts.len(), 1);
        assert_eq!(hosts[0].alias, "github-personal");
        assert_eq!(hosts[0].hostname.as_deref(), Some("github.com"));
    }

    #[test]
    fn managed_block_roundtrip() {
        let req = UpsertHostRequest {
            alias: "github-personal".into(),
            hostname: "github.com".into(),
            user: Some("git".into()),
            identity_file: "~/.ssh/id_ed25519".into(),
            identities_only: Some(true),
            port: None,
            add_keys_to_agent: Some(true),
            use_keychain: None,
            profile_id: Some("abc".into()),
            confirm_unmanaged_overwrite: false,
        };
        let block = render_managed_block(&req);
        let hosts = parse_config(&block);
        assert!(hosts.iter().any(|h| h.alias == "github-personal"));
    }
}
