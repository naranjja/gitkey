use crate::error::AppResult;
use crate::models::profile::{
    CreateProfileRequest, DeleteProfileRequest, IdentityProfile, UpdateProfileRequest,
};
use crate::services::profile_store::{
    create_profile, delete_profile, enrich_profiles, get_profile, link_repository,
    load_profile_key, unload_profile_key, update_profile,
};

#[tauri::command]
pub fn list_identity_profiles() -> AppResult<Vec<IdentityProfile>> {
    enrich_profiles()
}

#[tauri::command]
pub fn get_identity_profile(id: String) -> AppResult<IdentityProfile> {
    get_profile(&id)
}

#[tauri::command]
pub fn create_identity_profile(request: CreateProfileRequest) -> AppResult<IdentityProfile> {
    create_profile(request)
}

#[tauri::command]
pub fn update_identity_profile(request: UpdateProfileRequest) -> AppResult<IdentityProfile> {
    update_profile(request)
}

#[tauri::command]
pub fn delete_identity_profile(request: DeleteProfileRequest) -> AppResult<()> {
    delete_profile(request)
}

#[tauri::command]
pub fn load_profile_agent_key(profile_id: String) -> AppResult<String> {
    load_profile_key(&profile_id)
}

#[tauri::command]
pub fn unload_profile_agent_key(profile_id: String) -> AppResult<String> {
    unload_profile_key(&profile_id)
}

#[tauri::command]
pub fn link_repo_to_profile(profile_id: String, repo_path: String) -> AppResult<IdentityProfile> {
    link_repository(&profile_id, &repo_path)
}

#[tauri::command]
pub fn suggest_profile_alias(
    provider: crate::models::profile::ProfileProvider,
    identity_type: crate::models::profile::IdentityType,
    display_name: String,
) -> AppResult<String> {
    Ok(crate::services::profile_store::suggest_alias(
        &provider,
        &identity_type,
        &display_name,
    ))
}
