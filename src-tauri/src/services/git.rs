use crate::error::{AppError, AppResult};
use crate::models::git_repo::{
    ApplyProfileToRepoRequest, ApplyRemoteRequest, GitProvider, GitRemote, GitRepository,
    RemoteChangePreview,
};
use crate::models::profile::IdentityProfile;
use crate::services::process::{combined_output, run_tool_in_dir};
use regex::Regex;
use std::path::Path;

pub fn inspect_repository(repo_path: &str) -> AppResult<GitRepository> {
    let path = Path::new(repo_path);
    if !path.join(".git").exists() {
        return Err(AppError::msg("Selected folder is not a Git repository"));
    }

    let remotes = list_remotes(repo_path)?;
    let local_user_name = git_config_get(repo_path, "user.name")?;
    let local_user_email = git_config_get(repo_path, "user.email")?;

    Ok(GitRepository {
        path: repo_path.to_string(),
        remotes,
        local_user_name,
        local_user_email,
        detected_profile_id: None,
    })
}

pub fn preview_remote_change(
    repo_path: &str,
    remote_name: &str,
    host_alias: &str,
) -> AppResult<RemoteChangePreview> {
    let repo = inspect_repository(repo_path)?;
    let remote = repo
        .remotes
        .iter()
        .find(|r| r.name == remote_name)
        .ok_or_else(|| AppError::msg("Remote not found"))?;

    let new_url = convert_remote_to_alias(&remote.url, host_alias)?;
    Ok(RemoteChangePreview {
        commands: vec![format!("git remote set-url {remote_name} {new_url}")],
        new_url,
    })
}

pub fn apply_remote_change(request: ApplyRemoteRequest) -> AppResult<GitRepository> {
    if !request.confirm {
        return Err(AppError::msg("Confirmation required"));
    }
    let preview = preview_remote_change(
        &request.repo_path,
        &request.remote_name,
        &request.host_alias,
    )?;
    let output = run_tool_in_dir(
        "git",
        &["remote", "set-url", &request.remote_name, &preview.new_url],
        Path::new(&request.repo_path),
    )?;
    if !output.status.success() {
        return Err(AppError::CommandFailed(combined_output(&output)));
    }
    inspect_repository(&request.repo_path)
}

pub fn preview_apply_profile(
    profile: &IdentityProfile,
    repo_path: &str,
    remote_name: Option<&str>,
    set_global: bool,
) -> AppResult<Vec<String>> {
    let repo = inspect_repository(repo_path)?;
    let remote_name = remote_name
        .map(|s| s.to_string())
        .or_else(|| repo.remotes.first().map(|r| r.name.clone()))
        .ok_or_else(|| AppError::msg("No remote found in repository"))?;

    let remote = repo
        .remotes
        .iter()
        .find(|r| r.name == remote_name)
        .ok_or_else(|| AppError::msg("Remote not found"))?;

    let new_url = convert_remote_to_alias(&remote.url, &profile.ssh_host_alias)?;
    let mut commands = vec![format!("git remote set-url {remote_name} {new_url}")];

    if let Some(name) = &profile.git_user_name {
        let scope = if set_global { "--global" } else { "--local" };
        commands.push(format!("git config {scope} user.name \"{name}\""));
    }
    if let Some(email) = &profile.git_user_email {
        let scope = if set_global { "--global" } else { "--local" };
        commands.push(format!("git config {scope} user.email \"{email}\""));
    }
    Ok(commands)
}

pub fn apply_profile_to_repo(request: ApplyProfileToRepoRequest, profile: &IdentityProfile) -> AppResult<GitRepository> {
    if !request.confirm {
        return Err(AppError::msg("Confirmation required"));
    }
    let commands = preview_apply_profile(
        profile,
        &request.repo_path,
        request.remote_name.as_deref(),
        request.set_global_git_config,
    )?;

    for cmd in &commands {
        execute_git_command(&request.repo_path, cmd, request.set_global_git_config)?;
    }
    inspect_repository(&request.repo_path)
}

fn execute_git_command(repo_path: &str, command: &str, allow_global: bool) -> AppResult<()> {
    if command.contains("--global") && !allow_global {
        return Err(AppError::msg("Global git config changes not allowed"));
    }
    let parts: Vec<&str> = command.split_whitespace().collect();
    if parts.first() != Some(&"git") {
        return Err(AppError::InvalidInput("Only git commands supported".into()));
    }
    let args: Vec<&str> = parts[1..].to_vec();
    let cwd = if args.contains(&"--global") {
        Path::new(repo_path).parent().unwrap_or(Path::new("."))
    } else {
        Path::new(repo_path)
    };
    let output = run_tool_in_dir("git", &args, cwd)?;
    if !output.status.success() {
        return Err(AppError::CommandFailed(combined_output(&output)));
    }
    Ok(())
}

fn list_remotes(repo_path: &str) -> AppResult<Vec<GitRemote>> {
    let output = run_tool_in_dir("git", &["remote", "-v"], Path::new(repo_path))?;
    if !output.status.success() {
        return Err(AppError::CommandFailed(combined_output(&output)));
    }
    let text = combined_output(&output);
    let mut map: std::collections::BTreeMap<String, GitRemote> = std::collections::BTreeMap::new();

    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 3 {
            continue;
        }
        let name = parts[0].to_string();
        let url = parts[1].to_string();
        let kind = parts[2];
        let entry = map.entry(name.clone()).or_insert_with(|| {
            let parsed = parse_remote_url(&url);
            GitRemote {
                name: name.clone(),
                url: url.clone(),
                fetch_url: None,
                push_url: None,
                protocol: parsed.0,
                detected_provider: parsed.1,
                detected_host_alias: parsed.2,
                detected_hostname: parsed.3,
                repo_path: parsed.4,
            }
        });
        if kind == "(fetch)" {
            entry.fetch_url = Some(url);
        } else if kind == "(push)" {
            entry.push_url = Some(url);
        }
    }
    Ok(map.into_values().collect())
}

fn git_config_get(repo_path: &str, key: &str) -> AppResult<Option<String>> {
    let output = run_tool_in_dir(
        "git",
        &["config", "--local", "--get", key],
        Path::new(repo_path),
    )?;
    if output.status.success() {
        Ok(Some(combined_output(&output).trim().to_string()))
    } else {
        Ok(None)
    }
}

pub fn parse_remote_url(url: &str) -> (String, GitProvider, Option<String>, Option<String>, Option<String>) {
    if url.starts_with("https://") || url.starts_with("http://") {
        let provider = detect_provider_from_host(url);
        return ("https".into(), provider, None, extract_https_host(url), None);
    }

    if url.starts_with("ssh://") {
        if let Some(caps) = ssh_url_regex().captures(url) {
            let host = caps.get(1).map(|m| m.as_str().to_string());
            let path = caps.get(2).map(|m| m.as_str().trim_start_matches('/').to_string());
            let provider = host.as_deref().map(detect_provider_from_host_str).unwrap_or(GitProvider::Custom);
            let alias = host.as_ref().and_then(|h| infer_alias(h));
            return ("ssh".into(), provider, alias, host, path);
        }
    }

    if let Some((user_host, path)) = url.split_once(':') {
        if let Some((user, host)) = user_host.rsplit_once('@') {
            let _ = user;
            let provider = detect_provider_from_host_str(host);
            let alias = infer_alias(host);
            return (
                "ssh".into(),
                provider,
                alias,
                Some(host.to_string()),
                Some(path.to_string()),
            );
        }
    }

    ("unknown".into(), GitProvider::Unknown, None, None, None)
}

pub fn convert_remote_to_alias(url: &str, host_alias: &str) -> AppResult<String> {
    if url.starts_with("https://") || url.starts_with("http://") {
        return Err(AppError::msg(
            "Cannot convert HTTPS remote to SSH alias automatically. Set an SSH remote first.",
        ));
    }

    if url.starts_with("ssh://") {
        if let Some(caps) = ssh_url_regex().captures(url) {
            let path = caps.get(2).map(|m| m.as_str().trim_start_matches('/')).unwrap_or("");
            return Ok(format!("git@{host_alias}:{path}"));
        }
    }

    if let Some((_user_host, path)) = url.split_once(':') {
        return Ok(format!("git@{host_alias}:{path}"));
    }

    Err(AppError::msg("Unsupported remote URL format"))
}

fn infer_alias(host: &str) -> Option<String> {
    if host.contains('.') {
        None
    } else {
        Some(host.to_string())
    }
}

fn detect_provider_from_host(url: &str) -> GitProvider {
    let host = extract_https_host(url).unwrap_or_default();
    detect_provider_from_host_str(&host)
}

fn detect_provider_from_host_str(host: &str) -> GitProvider {
    let lower = host.to_lowercase();
    if lower.contains("github.com") {
        GitProvider::Github
    } else if lower.contains("gitlab.com") || lower.contains("gitlab") {
        GitProvider::Gitlab
    } else if lower.contains("bitbucket.org") || lower.contains("bitbucket") {
        GitProvider::Bitbucket
    } else if host.contains('.') {
        GitProvider::Custom
    } else {
        GitProvider::Custom
    }
}

fn extract_https_host(url: &str) -> Option<String> {
    url.trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .map(|s| s.split('@').last().unwrap_or(s).to_string())
}

fn ssh_url_regex() -> Regex {
    Regex::new(r"^ssh://(?:git@)?([^/]+)(/.*)?$").unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_scp_style_github() {
        let (proto, provider, alias, host, path) =
            parse_remote_url("git@github.com:user/repo.git");
        assert_eq!(proto, "ssh");
        assert_eq!(provider, GitProvider::Github);
        assert_eq!(host.as_deref(), Some("github.com"));
        assert_eq!(path.as_deref(), Some("user/repo.git"));
        assert!(alias.is_none());
    }

    #[test]
    fn parse_alias_remote() {
        let (_, _, alias, host, _) = parse_remote_url("git@github-personal:user/repo.git");
        assert_eq!(alias.as_deref(), Some("github-personal"));
        assert_eq!(host.as_deref(), Some("github-personal"));
    }

    #[test]
    fn convert_to_alias() {
        let new = convert_remote_to_alias("git@github.com:user/repo.git", "github-personal").unwrap();
        assert_eq!(new, "git@github-personal:user/repo.git");
    }
}
