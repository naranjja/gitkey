use crate::error::{AppError, AppResult};
use crate::models::profile::{
    CreateProfileRequest, DeleteProfileRequest, IdentityProfile, IdentityType, ProfileProvider,
    TestStatus, UpdateProfileRequest,
};
use crate::models::ssh_host::UpsertHostRequest;
use crate::services::agent::{add_key_to_agent, remove_key_from_agent};
use crate::services::config_io::{delete_managed_host, upsert_managed_host};
use crate::services::key_detect::scan_ssh_folder;
use crate::services::paths::profiles_file;
use chrono::Local;
use std::fs;
use uuid::Uuid;

pub fn list_profiles() -> AppResult<Vec<IdentityProfile>> {
    let path = profiles_file()?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(&path)?;
    let profiles: Vec<IdentityProfile> = serde_json::from_str(&content)?;
    Ok(profiles)
}

pub fn save_profiles(profiles: &[IdentityProfile]) -> AppResult<()> {
    let path = profiles_file()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    let content = serde_json::to_string_pretty(profiles)?;
    fs::write(&tmp, content)?;
    fs::rename(tmp, path)?;
    Ok(())
}

pub fn create_profile(request: CreateProfileRequest) -> AppResult<IdentityProfile> {
    let mut profiles = list_profiles()?;
    let alias = request
        .ssh_host_alias
        .clone()
        .unwrap_or_else(|| suggest_alias(&request.provider, &request.identity_type, &request.display_name));

    if profiles.iter().any(|p| p.ssh_host_alias == alias) && !request.confirm_duplicate_alias {
        return Err(AppError::msg(
            "A profile with this host alias already exists. Confirm to continue.",
        ));
    }

    let hostname = request
        .hostname
        .clone()
        .unwrap_or_else(|| default_hostname(&request.provider));

    let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let profile = IdentityProfile {
        id: Uuid::new_v4().to_string(),
        display_name: request.display_name,
        description: request.description,
        provider: request.provider.clone(),
        identity_type: request.identity_type,
        ssh_key_id: request.ssh_key_id,
        ssh_host_alias: alias.clone(),
        hostname: hostname.clone(),
        git_user_name: request.git_user_name,
        git_user_email: request.git_user_email,
        default_namespace: request.default_namespace,
        linked_repository_paths: Vec::new(),
        color: request.color,
        icon: None,
        is_default: profiles.is_empty(),
        last_test_status: TestStatus::Unknown,
        last_test_at: None,
        created_at: now.clone(),
        updated_at: now,
    };

    if let Some(key_id) = &profile.ssh_key_id {
        let identity_file = resolve_identity_file(key_id)?;
        upsert_managed_host(UpsertHostRequest {
            alias,
            hostname,
            user: Some("git".into()),
            identity_file,
            identities_only: Some(true),
            port: None,
            add_keys_to_agent: Some(true),
            use_keychain: Some(true),
            profile_id: Some(profile.id.clone()),
            confirm_unmanaged_overwrite: request.confirm_duplicate_alias,
        })?;
    }

    profiles.push(profile.clone());
    save_profiles(&profiles)?;
    Ok(profile)
}

pub fn update_profile(request: UpdateProfileRequest) -> AppResult<IdentityProfile> {
    let mut profiles = list_profiles()?;
    let idx = profiles
        .iter()
        .position(|p| p.id == request.id)
        .ok_or_else(|| AppError::msg("Profile not found"))?;

    let alias = request
        .ssh_host_alias
        .clone()
        .unwrap_or_else(|| profiles[idx].ssh_host_alias.clone());

    if profiles
        .iter()
        .any(|p| p.ssh_host_alias == alias && p.id != request.id)
        && !request.confirm_duplicate_alias
    {
        return Err(AppError::msg("Duplicate host alias"));
    }

    if let Some(is_default) = request.is_default {
        let profile_id = request.id.clone();
        if is_default {
            for p in profiles.iter_mut() {
                p.is_default = p.id == profile_id;
            }
        } else {
            profiles[idx].is_default = false;
        }
    }

    let profile = &mut profiles[idx];
    if let Some(v) = request.display_name {
        profile.display_name = v;
    }
    if request.description.is_some() {
        profile.description = request.description;
    }
    if request.ssh_key_id.is_some() {
        profile.ssh_key_id = request.ssh_key_id;
    }
    if request.ssh_host_alias.is_some() {
        profile.ssh_host_alias = alias.clone();
    }
    if let Some(v) = request.hostname {
        profile.hostname = v;
    }
    if request.git_user_name.is_some() {
        profile.git_user_name = request.git_user_name;
    }
    if request.git_user_email.is_some() {
        profile.git_user_email = request.git_user_email;
    }
    if request.default_namespace.is_some() {
        profile.default_namespace = request.default_namespace;
    }
    if request.color.is_some() {
        profile.color = request.color;
    }
    profile.updated_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    if let Some(key_id) = &profile.ssh_key_id.clone() {
        let identity_file = resolve_identity_file(key_id)?;
        upsert_managed_host(UpsertHostRequest {
            alias: profile.ssh_host_alias.clone(),
            hostname: profile.hostname.clone(),
            user: Some("git".into()),
            identity_file,
            identities_only: Some(true),
            port: None,
            add_keys_to_agent: Some(true),
            use_keychain: Some(true),
            profile_id: Some(profile.id.clone()),
            confirm_unmanaged_overwrite: true,
        })?;
    }

    let updated = profile.clone();
    save_profiles(&profiles)?;
    Ok(updated)
}

pub fn delete_profile(request: DeleteProfileRequest) -> AppResult<()> {
    let mut profiles = list_profiles()?;
    let profile = profiles
        .iter()
        .find(|p| p.id == request.id)
        .ok_or_else(|| AppError::msg("Profile not found"))?
        .clone();

    if request.delete_ssh_key_files && !request.confirm_delete_key_files {
        return Err(AppError::msg(
            "Strong confirmation required to delete SSH key files",
        ));
    }

    if request.remove_ssh_config_alias {
        delete_managed_host(&profile.ssh_host_alias, Some(&profile.id))?;
    }

    if request.unload_key_from_agent {
        if let Some(key_id) = &profile.ssh_key_id {
            if let Ok(path) = resolve_private_key_path(key_id) {
                let _ = remove_key_from_agent(&path);
            }
        }
    }

    if request.delete_ssh_key_files {
        if let Some(key_id) = &profile.ssh_key_id {
            let private = resolve_private_key_path(key_id)?;
            let public = format!("{private}.pub");
            let _ = fs::remove_file(&private);
            let _ = fs::remove_file(&public);
        }
    }

    profiles.retain(|p| p.id != request.id);
    save_profiles(&profiles)?;
    Ok(())
}

pub fn load_profile_key(profile_id: &str) -> AppResult<String> {
    let profile = get_profile(profile_id)?;
    let key_id = profile
        .ssh_key_id
        .ok_or_else(|| AppError::msg("Profile has no linked SSH key"))?;
    let path = resolve_private_key_path(&key_id)?;
    add_key_to_agent(&path)
}

pub fn unload_profile_key(profile_id: &str) -> AppResult<String> {
    let profile = get_profile(profile_id)?;
    let key_id = profile
        .ssh_key_id
        .ok_or_else(|| AppError::msg("Profile has no linked SSH key"))?;
    let path = resolve_private_key_path(&key_id)?;
    remove_key_from_agent(&path)
}

pub fn link_repository(profile_id: &str, repo_path: &str) -> AppResult<IdentityProfile> {
    let mut profiles = list_profiles()?;
    let idx = profiles
        .iter()
        .position(|p| p.id == profile_id)
        .ok_or_else(|| AppError::msg("Profile not found"))?;
    if !profiles[idx].linked_repository_paths.contains(&repo_path.to_string()) {
        profiles[idx].linked_repository_paths.push(repo_path.to_string());
        profiles[idx].updated_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    }
    let updated = profiles[idx].clone();
    save_profiles(&profiles)?;
    Ok(updated)
}

pub fn detect_profile_for_repo(repo_path: &str) -> AppResult<Option<String>> {
    let profiles = list_profiles()?;
    let repo = crate::services::git::inspect_repository(repo_path)?;
    for profile in &profiles {
        if profile.linked_repository_paths.contains(&repo_path.to_string()) {
            return Ok(Some(profile.id.clone()));
        }
        for remote in &repo.remotes {
            if remote.detected_host_alias.as_deref() == Some(&profile.ssh_host_alias) {
                return Ok(Some(profile.id.clone()));
            }
            if remote.detected_hostname.as_deref() == Some(&profile.hostname) {
                return Ok(Some(profile.id.clone()));
            }
        }
        if let (Some(email), Some(profile_email)) = (&repo.local_user_email, &profile.git_user_email)
        {
            if email == profile_email {
                return Ok(Some(profile.id.clone()));
            }
        }
    }
    Ok(None)
}

pub fn get_profile(id: &str) -> AppResult<IdentityProfile> {
    list_profiles()?
        .into_iter()
        .find(|p| p.id == id)
        .ok_or_else(|| AppError::msg("Profile not found"))
}

pub fn update_test_result(profile_id: &str, status: TestStatus) -> AppResult<IdentityProfile> {
    let mut profiles = list_profiles()?;
    let idx = profiles
        .iter()
        .position(|p| p.id == profile_id)
        .ok_or_else(|| AppError::msg("Profile not found"))?;
    profiles[idx].last_test_status = status;
    profiles[idx].last_test_at = Some(Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
    let updated = profiles[idx].clone();
    save_profiles(&profiles)?;
    Ok(updated)
}

pub fn enrich_profiles() -> AppResult<Vec<IdentityProfile>> {
    let profiles = list_profiles()?;
    Ok(profiles)
}

fn resolve_identity_file(key_id: &str) -> AppResult<String> {
    let summary = scan_ssh_folder()?;
    let key = summary
        .keys
        .iter()
        .find(|k| k.id == key_id)
        .ok_or_else(|| AppError::msg("SSH key not found"))?;
    let path = key
        .private_key_path
        .clone()
        .or_else(|| key.public_key_path.clone())
        .ok_or_else(|| AppError::msg("Key path not found"))?;
    Ok(path)
}

fn resolve_private_key_path(key_id: &str) -> AppResult<String> {
    let summary = scan_ssh_folder()?;
    let key = summary
        .keys
        .iter()
        .find(|k| k.id == key_id)
        .ok_or_else(|| AppError::msg("SSH key not found"))?;
    key.private_key_path
        .clone()
        .ok_or_else(|| AppError::msg("Private key path not found"))
}

pub fn suggest_alias(
    provider: &ProfileProvider,
    identity_type: &IdentityType,
    display_name: &str,
) -> String {
    let provider_part = match provider {
        ProfileProvider::Github => "github",
        ProfileProvider::Gitlab => "gitlab",
        ProfileProvider::Bitbucket => "bitbucket",
        ProfileProvider::Custom => "custom",
    };
    let type_part = match identity_type {
        IdentityType::Personal => "personal",
        IdentityType::Work => "work",
        IdentityType::Client => {
            let slug = display_name
                .to_lowercase()
                .replace(' ', "-")
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '-')
                .collect::<String>();
            return format!("{provider_part}-{slug}");
        }
        IdentityType::Other => "other",
    };
    format!("{provider_part}-{type_part}")
}

fn default_hostname(provider: &ProfileProvider) -> String {
    match provider {
        ProfileProvider::Github => "github.com".into(),
        ProfileProvider::Gitlab => "gitlab.com".into(),
        ProfileProvider::Bitbucket => "bitbucket.org".into(),
        ProfileProvider::Custom => "example.com".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggest_alias_github_personal() {
        assert_eq!(
            suggest_alias(&ProfileProvider::Github, &IdentityType::Personal, "Personal"),
            "github-personal"
        );
    }
}
