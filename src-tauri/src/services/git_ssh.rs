use crate::error::{AppError, AppResult};
use crate::services::paths::{resolve_tool, ssh_dir};
use crate::services::process::{combined_output, run_tool};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[cfg(windows)]
const WINDOWS_OPENSSH: &str = r"C:\Windows\System32\OpenSSH\ssh.exe";

#[cfg(windows)]
const WINDOWS_SSH_KEYSCAN: &str = r"C:\Windows\System32\OpenSSH\ssh-keyscan.exe";

pub fn current_git_ssh_command() -> Option<String> {
    let output = run_tool("git", &["config", "--global", "--get", "core.sshCommand"]).ok()?;
    if output.status.success() {
        let value = combined_output(&output).trim().to_string();
        if value.is_empty() {
            None
        } else {
            Some(value)
        }
    } else {
        None
    }
}

pub fn recommended_git_ssh_command() -> Option<String> {
    #[cfg(windows)]
    {
        if Path::new(WINDOWS_OPENSSH).exists() {
            return Some(WINDOWS_OPENSSH.to_string());
        }
    }
    None
}

pub fn preferred_ssh_path() -> AppResult<PathBuf> {
    if let Some(cmd) = current_git_ssh_command() {
        let exe = cmd
            .split_whitespace()
            .next()
            .unwrap_or(&cmd)
            .trim_matches('"');
        let path = PathBuf::from(exe);
        if path.exists() {
            return Ok(path);
        }
    }

    #[cfg(windows)]
    if Path::new(WINDOWS_OPENSSH).exists() {
        return Ok(PathBuf::from(WINDOWS_OPENSSH));
    }

    resolve_tool("ssh")
}

pub fn preferred_ssh_keyscan_path() -> AppResult<PathBuf> {
    #[cfg(windows)]
    if Path::new(WINDOWS_SSH_KEYSCAN).exists() {
        return Ok(PathBuf::from(WINDOWS_SSH_KEYSCAN));
    }

    resolve_tool("ssh-keyscan")
}

pub fn is_git_ssh_configured() -> bool {
    let Some(recommended) = recommended_git_ssh_command() else {
        return true;
    };
    let Some(current) = current_git_ssh_command() else {
        return false;
    };
    normalize_path(&current) == normalize_path(&recommended)
}

pub fn fix_git_ssh_command() -> AppResult<String> {
    let recommended = recommended_git_ssh_command()
        .ok_or_else(|| AppError::msg("No Git SSH fix is needed on this platform"))?;
    let output = run_tool(
        "git",
        &["config", "--global", "core.sshCommand", &recommended],
    )?;
    if !output.status.success() {
        return Err(AppError::CommandFailed(combined_output(&output)));
    }
    Ok(format!(
        "Git will now use Windows OpenSSH at {recommended} so pushes use your loaded SSH keys."
    ))
}

fn normalize_path(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}

pub fn ensure_host_key_known(hostname: &str) -> AppResult<()> {
    let hostname = hostname.trim();
    if hostname.is_empty()
        || hostname.contains(['/', '\\', ';', '&', '|', ' ', '\t', '\n'])
    {
        return Ok(());
    }

    let keyscan = preferred_ssh_keyscan_path()?;
    let output = Command::new(&keyscan)
        .args(["-H", hostname])
        .output()
        .map_err(|e| AppError::msg(format!("Failed to run ssh-keyscan: {e}")))?;

    let scanned = String::from_utf8_lossy(&output.stdout);
    if scanned.trim().is_empty() {
        return Ok(());
    }

    let known_hosts_path = ssh_dir()?.join("known_hosts");
    let existing = std::fs::read_to_string(&known_hosts_path).unwrap_or_default();
    let mut to_append = Vec::new();

    for line in scanned.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if existing.lines().any(|existing_line| existing_line.trim() == line) {
            continue;
        }
        to_append.push(line);
    }

    if to_append.is_empty() {
        return Ok(());
    }

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&known_hosts_path)?;
    for line in to_append {
        writeln!(file, "{line}")?;
    }

    Ok(())
}

pub fn run_ssh(args: &[&str]) -> AppResult<Output> {
    let ssh = preferred_ssh_path()?;
    let output = Command::new(&ssh)
        .args(args)
        .output()
        .map_err(|e| AppError::msg(format!("Failed to run ssh: {e}")))?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_paths_case_insensitive() {
        assert_eq!(
            normalize_path(r"C:\Windows\System32\OpenSSH\ssh.exe"),
            "c:/windows/system32/openssh/ssh.exe"
        );
    }
}
