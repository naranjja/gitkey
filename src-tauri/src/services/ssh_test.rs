use crate::error::{AppError, AppResult};
use crate::models::diagnostic::{DiagnosticResult, DiagnosticStatus};
use crate::services::agent::is_agent_running;
use crate::services::process::{combined_output, run_tool};

pub fn test_connection(target: &str, verbose: bool) -> AppResult<DiagnosticResult> {
    if target.trim().is_empty() {
        return Err(AppError::InvalidInput("Target cannot be empty".into()));
    }
    if target.contains([';', '&', '|', '$', '`']) {
        return Err(AppError::InvalidInput("Invalid characters in target".into()));
    }

    let ssh_target = if target.contains('@') {
        target.to_string()
    } else {
        format!("git@{target}")
    };

    let mut args = vec!["-T", "-o", "BatchMode=yes", "-o", "ConnectTimeout=10"];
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

    let output = run_tool("ssh", &args)?;
    let raw = combined_output(&output);
    let status = classify_ssh_output(&raw, output.status.success());

    Ok(DiagnosticResult {
        summary: summary_for_status(&status),
        recommended_fix: fix_for_status(&status),
        status,
        raw_output: raw,
    })
}

fn classify_ssh_output(output: &str, success: bool) -> DiagnosticStatus {
    let lower = output.to_lowercase();
    if success
        || lower.contains("successfully authenticated")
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

fn fix_for_status(status: &DiagnosticStatus) -> Option<String> {
    match status {
        DiagnosticStatus::PermissionDenied => {
            Some("Add the public key to your Git provider or server.".into())
        }
        DiagnosticStatus::KeyNotLoaded => Some("Load the profile key into the SSH agent.".into()),
        DiagnosticStatus::AgentNotRunning => Some("Start the SSH agent from the Agent page.".into()),
        DiagnosticStatus::ConfigError => Some("Review the SSH config Host entry for this alias.".into()),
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
    fn classifies_permission_denied() {
        assert_eq!(
            classify_ssh_output("git@github.com: Permission denied (publickey).", false),
            DiagnosticStatus::PermissionDenied
        );
    }
}
