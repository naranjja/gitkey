use crate::error::AppResult;
use crate::models::setup::SetupStatus;
use crate::services::git_ssh::fix_git_ssh_command;
use crate::services::setup::get_setup_status;
use crate::services::setup_store::mark_github_key_added;

#[tauri::command]
pub fn get_gitkey_setup_status() -> AppResult<SetupStatus> {
    Ok(get_setup_status())
}

#[tauri::command]
pub fn mark_github_key_added_step(added: bool) -> AppResult<SetupStatus> {
    mark_github_key_added(added)?;
    Ok(get_setup_status())
}

#[tauri::command]
pub fn fix_git_ssh_setup() -> AppResult<SetupStatus> {
    let _ = fix_git_ssh_command()?;
    Ok(get_setup_status())
}
