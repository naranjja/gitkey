use crate::error::{AppError, AppResult};
use crate::models::ssh_key::{DeleteKeyRequest, SshFolderSummary, UpdateKeyLabelRequest};
use crate::services::agent::remove_key_from_agent;
use crate::services::key_detect::scan_ssh_folder;
use crate::services::key_store::{remove_label, set_label};
use crate::services::paths::safe_key_path;
use crate::services::profile_store::list_profiles;
use std::fs;
use std::path::PathBuf;

pub fn update_key_label(request: UpdateKeyLabelRequest) -> AppResult<SshFolderSummary> {
    crate::services::paths::validate_filename(&request.filename)?;
    set_label(&request.filename, &request.label)?;
    scan_ssh_folder()
}

pub fn delete_ssh_key(request: DeleteKeyRequest) -> AppResult<SshFolderSummary> {
    if !request.confirm {
        return Err(AppError::msg("Confirmation required to delete SSH key files"));
    }

    let private_path = safe_key_path(&request.filename)?;
    if !private_path.exists() {
        return Err(AppError::msg("SSH key file not found"));
    }

    let profiles = list_profiles()?;
    let linked: Vec<_> = profiles
        .iter()
        .filter(|p| p.ssh_key_id.as_deref() == Some(request.filename.as_str()))
        .map(|p| p.display_name.as_str())
        .collect();
    if !linked.is_empty() {
        return Err(AppError::msg(format!(
            "This key is linked to profile(s): {}. Unlink or delete those profiles first.",
            linked.join(", ")
        )));
    }

    if request.unload_from_agent {
        let path_str = private_path.to_string_lossy().to_string();
        let _ = remove_key_from_agent(&path_str);
    }

    let public_path = PathBuf::from(format!("{}.pub", private_path.to_string_lossy()));
    fs::remove_file(&private_path)?;
    if public_path.exists() {
        fs::remove_file(&public_path)?;
    }
    let _ = remove_label(&request.filename);

    scan_ssh_folder()
}
