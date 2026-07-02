use crate::error::{AppError, AppResult};
use crate::services::process::{combined_output, run_tool};

#[cfg(windows)]
const WINDOWS_OPENSSH: &str = "C:/Windows/System32/OpenSSH/ssh.exe";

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
        if std::path::Path::new(WINDOWS_OPENSSH).exists() {
            return Some(WINDOWS_OPENSSH.to_string());
        }
    }
    None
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
