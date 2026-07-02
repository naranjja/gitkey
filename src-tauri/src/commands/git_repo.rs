use crate::error::AppResult;
use crate::models::git_repo::{
    ApplyProfileToRepoRequest, ApplyRemoteRequest, GitRepository, RemoteChangePreview,
};
use crate::services::git::{
    apply_profile_to_repo, apply_remote_change, inspect_repository, preview_remote_change,
};
use crate::services::profile_store::{detect_profile_for_repo, get_profile, link_repository};

#[tauri::command]
pub fn inspect_git_repository(repo_path: String) -> AppResult<GitRepository> {
    let mut repo = inspect_repository(&repo_path)?;
    repo.detected_profile_id = detect_profile_for_repo(&repo_path)?;
    Ok(repo)
}

#[tauri::command]
pub fn preview_git_remote_change(
    repo_path: String,
    remote_name: String,
    host_alias: String,
) -> AppResult<RemoteChangePreview> {
    preview_remote_change(&repo_path, &remote_name, &host_alias)
}

#[tauri::command]
pub fn apply_git_remote_change(request: ApplyRemoteRequest) -> AppResult<GitRepository> {
    apply_remote_change(request)
}

#[tauri::command]
pub fn preview_profile_apply_to_repo(
    profile_id: String,
    repo_path: String,
    remote_name: Option<String>,
    set_global_git_config: bool,
) -> AppResult<Vec<String>> {
    let profile = get_profile(&profile_id)?;
    crate::services::git::preview_apply_profile(
        &profile,
        &repo_path,
        remote_name.as_deref(),
        set_global_git_config,
    )
}

#[tauri::command]
pub fn apply_profile_to_git_repo(request: ApplyProfileToRepoRequest) -> AppResult<GitRepository> {
    let profile = get_profile(&request.profile_id)?;
    let repo = apply_profile_to_repo(request, &profile)?;
    let _ = link_repository(&profile.id, &repo.path);
    let mut updated = inspect_repository(&repo.path)?;
    updated.detected_profile_id = Some(profile.id);
    Ok(updated)
}
