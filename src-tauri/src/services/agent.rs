use crate::error::{AppError, AppResult};
use crate::models::ssh_key::SshKey;
use crate::services::key_detect::{fingerprints_match, scan_ssh_folder};
use crate::services::process::{combined_output, run_tool};
use serde::Serialize;
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize)]
pub struct AgentStatus {
    pub running: bool,
    pub message: String,
    pub loaded_keys: Vec<LoadedKey>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LoadedKey {
    pub fingerprint: String,
    pub key_type: String,
    pub comment: String,
}

pub fn get_agent_status() -> AppResult<AgentStatus> {
    let running = is_agent_running();
    let loaded_keys = if running {
        list_loaded_keys().unwrap_or_default()
    } else {
        Vec::new()
    };

    let message = if running {
        format!("SSH agent is running with {} key(s) loaded", loaded_keys.len())
    } else {
        agent_not_running_message()
    };

    Ok(AgentStatus {
        running,
        message,
        loaded_keys,
    })
}

pub fn is_agent_running() -> bool {
    #[cfg(windows)]
    {
        if let Ok(output) = std::process::Command::new("sc")
            .args(["query", "ssh-agent"])
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout).to_lowercase();
            return text.contains("running");
        }
        false
    }
    #[cfg(not(windows))]
    {
        std::env::var("SSH_AUTH_SOCK").is_ok()
            || run_tool("ssh-add", &["-l"]).is_ok()
    }
}

fn agent_not_running_message() -> String {
    #[cfg(windows)]
    {
        "OpenSSH Authentication Agent service is not running. Enable it in Services or run as Administrator.".into()
    }
    #[cfg(target_os = "macos")]
    {
        "ssh-agent does not appear to be running. macOS usually starts it automatically; try running ssh-add in Terminal.".into()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        "ssh-agent does not appear to be running. You may need to run: eval $(ssh-agent -s)".into()
    }
}

pub fn list_loaded_keys() -> AppResult<Vec<LoadedKey>> {
    let output = run_tool("ssh-add", &["-l"])?;
    let text = combined_output(&output);
    if text.contains("The agent has no identities")
        || text.contains("could not open a connection")
        || text.contains("Error connecting to agent")
    {
        return Ok(Vec::new());
    }
    if !output.status.success() && !text.contains("The agent has no identities") {
        return Err(AppError::CommandFailed(text));
    }

    let mut keys = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            keys.push(LoadedKey {
                key_type: parts[0].to_string(),
                fingerprint: parts[1].to_string(),
                comment: parts[2..].join(" "),
            });
        }
    }
    Ok(keys)
}

pub fn list_loaded_fingerprints() -> AppResult<HashSet<String>> {
    Ok(list_loaded_keys()?
        .into_iter()
        .map(|k| k.fingerprint)
        .collect())
}

pub fn add_key_to_agent(private_key_path: &str) -> AppResult<String> {
    let output = run_tool("ssh-add", &[private_key_path])?;
    let text = combined_output(&output);
    if !output.status.success() {
        if text.to_lowercase().contains("passphrase") {
            return Err(AppError::msg(
                "This key requires a passphrase. Run ssh-add in your terminal, or unlock it once with UseKeychain on macOS.",
            ));
        }
        return Err(AppError::CommandFailed(text));
    }
    Ok("Key loaded into agent".into())
}

pub fn remove_key_from_agent(private_key_path: &str) -> AppResult<String> {
    let output = run_tool("ssh-add", &["-d", private_key_path])?;
    let text = combined_output(&output);
    if !output.status.success() {
        return Err(AppError::CommandFailed(text));
    }
    Ok("Key removed from agent".into())
}

pub fn remove_all_keys_from_agent(confirm: bool) -> AppResult<String> {
    if !confirm {
        return Err(AppError::msg("Confirmation required to remove all keys"));
    }
    let output = run_tool("ssh-add", &["-D"])?;
    let text = combined_output(&output);
    if !output.status.success() {
        return Err(AppError::CommandFailed(text));
    }
    Ok("All keys removed from agent".into())
}

pub fn start_windows_agent() -> AppResult<String> {
    #[cfg(windows)]
    {
        if is_agent_running() {
            return Ok("OpenSSH Authentication Agent is already running".into());
        }

        let mut actions: Vec<String> = Vec::new();

        if ssh_agent_is_disabled()? {
            let config = run_sc(&["config", "ssh-agent", "start=", "auto"])?;
            if !config.status.success() {
                return Err(service_admin_error(
                    &combined_output(&config),
                    "enable the OpenSSH Authentication Agent service",
                ));
            }
            actions.push("Enabled ssh-agent (startup type: Automatic)".into());
        }

        let start = run_sc(&["start", "ssh-agent"])?;
        if !start.status.success() {
            let text = combined_output(&start);
            let lower = text.to_lowercase();
            if lower.contains("already been started") || lower.contains("1056") {
                return Ok("OpenSSH Authentication Agent is already running".into());
            }
            return Err(service_admin_error(&text, "start the OpenSSH Authentication Agent service"));
        }

        actions.push("Started OpenSSH Authentication Agent".into());
        Ok(actions.join(". "))
    }
    #[cfg(not(windows))]
    {
        Err(AppError::msg(
            "Starting ssh-agent is only supported via OS tools on this platform",
        ))
    }
}

#[cfg(windows)]
fn run_sc(args: &[&str]) -> AppResult<std::process::Output> {
    std::process::Command::new("sc")
        .args(args)
        .output()
        .map_err(|e| AppError::msg(format!("Failed to run sc: {e}")))
}

#[cfg(windows)]
fn ssh_agent_is_disabled() -> AppResult<bool> {
    let output = run_sc(&["qc", "ssh-agent"])?;
    if !output.status.success() {
        return Err(AppError::CommandFailed(combined_output(&output)));
    }
    Ok(parse_ssh_agent_disabled(&String::from_utf8_lossy(&output.stdout)))
}

fn parse_ssh_agent_disabled(config_output: &str) -> bool {
    for line in config_output.lines() {
        let upper = line.to_uppercase();
        if upper.contains("START_TYPE") {
            return upper.contains("DISABLED") || upper.contains(": 4");
        }
    }
    false
}

#[cfg(windows)]
fn service_admin_error(output: &str, action: &str) -> AppError {
    AppError::CommandFailed(format!(
        "{output}\n\nGitkey could not {action}. Try running Gitkey as Administrator, or run these commands in an elevated PowerShell:\n  Set-Service ssh-agent -StartupType Automatic\n  Start-Service ssh-agent"
    ))
}

#[cfg(test)]
mod windows_agent_tests {
    use super::parse_ssh_agent_disabled;

    #[test]
    fn detects_disabled_start_type() {
        let sample = "SERVICE_NAME: ssh-agent\n        START_TYPE         : 4   DISABLED\n";
        assert!(parse_ssh_agent_disabled(sample));
    }

    #[test]
    fn detects_enabled_start_type() {
        let sample = "SERVICE_NAME: ssh-agent\n        START_TYPE         : 2   AUTO_START\n";
        assert!(!parse_ssh_agent_disabled(sample));
    }
}

pub fn enrich_keys_with_agent_status(keys: &mut [SshKey]) -> AppResult<()> {
    let loaded = list_loaded_fingerprints().unwrap_or_default();
    for key in keys.iter_mut() {
        if let Some(fp) = &key.fingerprint_sha256 {
            key.is_loaded_in_agent = loaded.iter().any(|l| fingerprints_match(l, fp));
        }
    }
    Ok(())
}

pub fn refresh_key_agent_flags() -> AppResult<Vec<SshKey>> {
    let mut summary = scan_ssh_folder()?;
    enrich_keys_with_agent_status(&mut summary.keys)?;
    Ok(summary.keys)
}
