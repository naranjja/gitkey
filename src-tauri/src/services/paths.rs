use crate::error::{AppError, AppResult};
use std::path::{Path, PathBuf};
use std::process::Output;

const ALLOWED_TOOLS: &[&str] = &["ssh", "ssh-add", "ssh-keygen", "ssh-keyscan", "git"];

pub fn ssh_dir() -> AppResult<PathBuf> {
    let home = dirs::home_dir().ok_or_else(|| AppError::msg("Could not resolve home directory"))?;
    Ok(home.join(".ssh"))
}

pub fn app_data_dir() -> AppResult<PathBuf> {
    let dir = dirs::config_dir()
        .ok_or_else(|| AppError::msg("Could not resolve config directory"))?
        .join("gitkey");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn profiles_file() -> AppResult<PathBuf> {
    Ok(app_data_dir()?.join("profiles.json"))
}

pub fn config_backups_dir() -> AppResult<PathBuf> {
    let dir = ssh_dir()?.join("config.backups");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn resolve_tool(name: &str) -> AppResult<PathBuf> {
    if !ALLOWED_TOOLS.contains(&name) {
        return Err(AppError::msg(format!("Tool not allowlisted: {name}")));
    }

    if let Ok(path) = std::env::var(format!("GITKEY_{}", name.to_uppercase().replace('-', "_"))) {
        let p = PathBuf::from(&path);
        if p.exists() {
            return Ok(p);
        }
    }

    #[cfg(windows)]
    {
        let output = std::process::Command::new("where")
            .arg(name)
            .output()
            .map_err(|e| AppError::msg(format!("Failed to locate {name}: {e}")))?;
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout);
            if let Some(line) = text.lines().next() {
                return Ok(PathBuf::from(line.trim()));
            }
        }
    }

    #[cfg(not(windows))]
    {
        for dir in std::env::var_os("PATH")
            .map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
            .unwrap_or_default()
        {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }

    Err(AppError::ToolNotFound(name.to_string()))
}

pub fn validate_filename(filename: &str) -> AppResult<String> {
    let trimmed = filename.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput("Filename cannot be empty".into()));
    }
    if trimmed.contains(['/', '\\']) || trimmed.contains("..") || trimmed.contains(':') {
        return Err(AppError::InvalidInput(
            "Filename must not contain path separators or traversal".into(),
        ));
    }
    Ok(trimmed.to_string())
}

pub fn safe_key_path(filename: &str) -> AppResult<PathBuf> {
    let name = validate_filename(filename)?;
    let path = ssh_dir()?.join(name);
    if path.parent() != Some(&ssh_dir()?) {
        return Err(AppError::InvalidInput("Invalid key path".into()));
    }
    Ok(path)
}

pub fn format_permissions(path: &Path) -> Option<String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(path) {
            return Some(format!("{:o}", meta.permissions().mode() & 0o777));
        }
    }
    #[cfg(windows)]
    {
        let _ = path;
        return Some("windows-acl".to_string());
    }
    #[allow(unreachable_code)]
    None
}

pub fn permissions_warning(path: &Path, is_private_key: bool) -> Option<String> {
    if !is_private_key {
        return None;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(path) {
            let mode = meta.permissions().mode() & 0o777;
            if mode & 0o077 != 0 {
                return Some(format!(
                    "Private key permissions are too open ({:o}). Recommended: 600",
                    mode
                ));
            }
        }
    }
    #[cfg(windows)]
    {
        if windows_private_key_acl_insecure(path) {
            return Some(
                "Private key ACLs may be too open. Only your user account should have access."
                    .into(),
            );
        }
    }
    None
}

pub fn set_secure_permissions(path: &Path, is_private: bool, is_public: bool) -> AppResult<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Some(parent) = path.parent() {
            let mut dir_perm = std::fs::metadata(parent)?.permissions();
            dir_perm.set_mode(0o700);
            std::fs::set_permissions(parent, dir_perm)?;
        }
        let mut perm = std::fs::metadata(path)?.permissions();
        if is_private {
            perm.set_mode(0o600);
        } else if is_public {
            perm.set_mode(0o644);
        }
        std::fs::set_permissions(path, perm)?;
    }
    #[cfg(windows)]
    {
        if is_private || is_public {
            windows_restrict_file_to_current_user(path)?;
        }
        if let Some(parent) = path.parent() {
            let _ = windows_restrict_dir_to_current_user(parent);
        }
    }
    Ok(())
}

#[cfg(windows)]
fn windows_current_user_principal() -> AppResult<String> {
    if let (Ok(domain), Ok(user)) = (std::env::var("USERDOMAIN"), std::env::var("USERNAME")) {
        if !domain.is_empty() && !user.is_empty() {
            return Ok(format!("{domain}\\{user}"));
        }
    }
    std::env::var("USERNAME").map_err(|_| AppError::msg("Could not determine Windows username"))
}

#[cfg(windows)]
fn windows_restrict_file_to_current_user(path: &Path) -> AppResult<()> {
    let path_str = path.to_string_lossy().to_string();
    let grant = format!("{}:(F)", windows_current_user_principal()?);
    let output = std::process::Command::new("icacls")
        .args([&path_str, "/inheritance:r", "/grant:r", &grant])
        .output()
        .map_err(|e| AppError::msg(format!("Failed to run icacls: {e}")))?;
    if !output.status.success() {
        return Err(AppError::CommandFailed(icacls_output(&output)));
    }
    Ok(())
}

#[cfg(windows)]
fn windows_restrict_dir_to_current_user(path: &Path) -> AppResult<()> {
    let path_str = path.to_string_lossy().to_string();
    let grant = format!("{}:(OI)(CI)(F)", windows_current_user_principal()?);
    let output = std::process::Command::new("icacls")
        .args([&path_str, "/inheritance:r", "/grant:r", &grant])
        .output()
        .map_err(|e| AppError::msg(format!("Failed to run icacls: {e}")))?;
    if !output.status.success() {
        return Err(AppError::CommandFailed(icacls_output(&output)));
    }
    Ok(())
}

#[cfg(windows)]
fn icacls_output(output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if stdout.is_empty() {
        stderr.to_string()
    } else if stderr.is_empty() {
        stdout.to_string()
    } else {
        format!("{stdout}\n{stderr}")
    }
}

#[cfg(windows)]
fn windows_private_key_acl_insecure(path: &Path) -> bool {
    let Ok(output) = std::process::Command::new("icacls").arg(path).output() else {
        return false;
    };
    if !output.status.success() {
        return false;
    }
    parse_windows_acl_insecure(&String::from_utf8_lossy(&output.stdout))
}

fn parse_windows_acl_insecure(icacls_output: &str) -> bool {
    for line in icacls_output.lines().skip(1) {
        let upper = line.to_uppercase();
        if upper.contains("EVERYONE") || upper.contains("BUILTIN\\USERS") {
            return true;
        }
        if upper.contains("AUTHENTICATED USERS") {
            return true;
        }
    }
    false
}

pub fn fix_ssh_permissions() -> AppResult<Vec<String>> {
    let mut actions = Vec::new();
    let dir = ssh_dir()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut dir_perm = std::fs::metadata(&dir)?.permissions();
        dir_perm.set_mode(0o700);
        std::fs::set_permissions(&dir, dir_perm)?;
        actions.push(format!("chmod 700 {}", dir.display()));

        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let mut perm = std::fs::metadata(&path)?.permissions();
            if name.ends_with(".pub") || name == "config" || name == "known_hosts" {
                perm.set_mode(0o644);
                actions.push(format!("chmod 644 {}", path.display()));
            } else if is_likely_private_key_file(name, &path) {
                perm.set_mode(0o600);
                actions.push(format!("chmod 600 {}", path.display()));
            }
            std::fs::set_permissions(&path, perm)?;
        }
    }
    #[cfg(windows)]
    {
        windows_restrict_dir_to_current_user(&dir)?;
        actions.push(format!("Restricted ACLs on {}", dir.display()));

        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.ends_with(".pub") || name == "config" || name == "known_hosts" {
                windows_restrict_file_to_current_user(&path)?;
                actions.push(format!("Restricted ACLs on {}", path.display()));
            } else if is_likely_private_key_file(name, &path) {
                windows_restrict_file_to_current_user(&path)?;
                actions.push(format!("Restricted ACLs on {}", path.display()));
            }
        }
    }
    Ok(actions)
}

fn is_likely_private_key_file(name: &str, path: &Path) -> bool {
    if name.ends_with(".pub") {
        return false;
    }
    if let Ok(content) = std::fs::read_to_string(path) {
        return content.contains("PRIVATE KEY");
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_filename_rejects_traversal() {
        assert!(validate_filename("../evil").is_err());
        assert!(validate_filename("id_ed25519").is_ok());
    }

    #[test]
    fn detects_insecure_windows_acl_output() {
        let sample = "C:\\Users\\you\\.ssh\\id_ed25519\n                                 BUILTIN\\Users:(R)\n";
        assert!(parse_windows_acl_insecure(sample));
    }

    #[test]
    fn accepts_restricted_windows_acl_output() {
        let sample = "C:\\Users\\you\\.ssh\\id_ed25519\n                                 JOSE\\you:(F)\n";
        assert!(!parse_windows_acl_insecure(sample));
    }
}
