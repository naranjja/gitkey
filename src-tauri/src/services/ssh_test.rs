use crate::error::{AppError, AppResult};
use crate::models::diagnostic::{DiagnosticResult, DiagnosticStatus};
use crate::services::agent::is_agent_running;
use crate::services::config_io::list_hosts;
use crate::services::git_ssh::{ensure_host_key_known, run_ssh};
use crate::services::process::combined_output;

pub fn test_connection(target: &str, verbose: bool) -> AppResult<DiagnosticResult> {
    test_connection_with_hostname(target, None, verbose)
}

pub fn test_connection_with_hostname(
    target: &str,
    hostname: Option<&str>,
    verbose: bool,
) -> AppResult<DiagnosticResult> {
    if target.trim().is_empty() {
        return Err(AppError::InvalidInput("Target cannot be empty".into()));
    }
    if target.contains([';', '&', '|', '$', '`']) {
        return Err(AppError::InvalidInput("Invalid characters in target".into()));
    }

    let alias = target.trim();
    let ssh_target = if alias.contains('@') {
        alias.to_string()
    } else {
        format!("git@{alias}")
    };

    let resolved_hostname = hostname
        .map(str::to_string)
        .or_else(|| resolve_hostname_for_alias(alias));

    if let Some(host) = &resolved_hostname {
        let _ = ensure_host_key_known(host);
    }

    let mut args = vec![
        "-T",
        "-o",
        "BatchMode=yes",
        "-o",
        "ConnectTimeout=15",
        "-o",
        "StrictHostKeyChecking=accept-new",
    ];
    if verbose {
        args.push("-v");
    }
    args.push(&ssh_target);

    if !is_agent_running() {
        return Ok(DiagnosticResult {
            status: DiagnosticStatus::AgentNotRunning,
            summary: "SSH agent does not appear to be running".into(),
            raw_output: String::new(),
            recommended_fix: Some(
                "Start your SSH agent and load the correct key.".into(),
            ),
        });
    }

    let output = run_ssh(&args)?;
    let raw = combined_output(&output);
    let status = classify_ssh_output(&raw, output.status.success());

    Ok(DiagnosticResult {
        summary: summary_for_status(&status),
        recommended_fix: fix_for_status(&status, resolved_hostname.as_deref()),
        status,
        raw_output: raw,
    })
}

fn resolve_hostname_for_alias(target: &str) -> Option<String> {
    let alias = target.split('@').next_back()?.trim();
    if alias.is_empty() {
        return None;
    }
    list_hosts()
        .ok()?
        .into_iter()
        .find(|h| h.alias == alias)
        .and_then(|h| h.hostname)
}

fn classify_ssh_output(output: &str, success: bool) -> DiagnosticStatus {
    let lower = output.to_lowercase();
    if success
        || lower.contains("successfully authenticated")
        || lower.contains("welcome to gitlab")
        || lower.contains("welcome")
        || lower.contains("you've successfully authenticated")
        || lower.contains("logged in as")
    {
        return DiagnosticStatus::Success;
    }
    if lower.contains("permission denied") {
        return DiagnosticStatus::PermissionDenied;
    }
    if lower.contains("no matching host key")
        || lower.contains("host key verification failed")
        || lower.contains("could not resolve hostname")
        || lower.contains("name or service not known")
    {
        return DiagnosticStatus::HostUnknown;
    }
    if lower.contains("identity file") || lower.contains("offering public key") {
        return DiagnosticStatus::WrongKey;
    }
    if lower.contains("could not open a connection to your authentication agent")
        || lower.contains("agent refused operation")
    {
        return DiagnosticStatus::AgentNotRunning;
    }
    if lower.contains("no such identity") || lower.contains("no identities") {
        return DiagnosticStatus::KeyNotLoaded;
    }
    if lower.contains("bad configuration") || lower.contains("invalid") {
        return DiagnosticStatus::ConfigError;
    }
    DiagnosticStatus::Error
}

fn summary_for_status(status: &DiagnosticStatus) -> String {
    match status {
        DiagnosticStatus::Success => "Connection successful".into(),
        DiagnosticStatus::PermissionDenied => "Permission denied — key may not be authorized".into(),
        DiagnosticStatus::WrongKey => "Wrong key offered or rejected".into(),
        DiagnosticStatus::HostUnknown => "Host unknown or key verification failed".into(),
        DiagnosticStatus::AgentNotRunning => "SSH agent is not running".into(),
        DiagnosticStatus::KeyNotLoaded => "Required key is not loaded in the agent".into(),
        DiagnosticStatus::ConfigError => "SSH config error detected".into(),
        DiagnosticStatus::ToolMissing => "Required SSH tool is missing".into(),
        DiagnosticStatus::Error => "Connection test failed".into(),
    }
}

fn fix_for_status(status: &DiagnosticStatus, hostname: Option<&str>) -> Option<String> {
    match status {
        DiagnosticStatus::PermissionDenied => Some(
            "Add the public key to your Git host (GitHub, GitLab, Bitbucket, etc.).".into(),
        ),
        DiagnosticStatus::KeyNotLoaded => Some("Load the profile key into the SSH agent.".into()),
        DiagnosticStatus::AgentNotRunning => Some("Start the SSH agent from the Agent page.".into()),
        DiagnosticStatus::ConfigError => {
            Some("Review the SSH config Host entry for this alias.".into())
        }
        DiagnosticStatus::HostUnknown => {
            let host_hint = hostname
                .map(|h| format!(" ({h})"))
                .unwrap_or_default();
            Some(format!(
                "Check that your profile has an SSH config alias pointing at the right hostname{host_hint}. \
                 If this is your first connection to that host, run the test again — Gitkey now adds host keys automatically. \
                 On Windows, also run “Fix Git SSH” on the Get started page so tests use the same SSH as Git."
            ))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_success_message() {
        assert_eq!(
            classify_ssh_output("Hi username! You've successfully authenticated", true),
            DiagnosticStatus::Success
        );
    }

    #[test]
    fn classifies_gitlab_welcome() {
        assert_eq!(
            classify_ssh_output("Welcome to GitLab, @username!", false),
            DiagnosticStatus::Success
        );
    }

    #[test]
    fn classifies_permission_denied() {
        assert_eq!(
            classify_ssh_output("git@github.com: Permission denied (publickey).", false),
            DiagnosticStatus::PermissionDenied
        );
    }

    #[test]
    fn classifies_host_key_verification_failed() {
        assert_eq!(
            classify_ssh_output("Host key verification failed.", false),
            DiagnosticStatus::HostUnknown
        );
    }
}
