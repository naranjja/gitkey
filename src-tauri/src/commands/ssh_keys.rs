use crate::error::AppResult;
use crate::models::ssh_key::{
    CreateKeyRequest, CreateKeyResult, DeleteKeyRequest, PublicKeyView, SshFolderSummary,
    UpdateKeyLabelRequest,
};
use crate::services::key_detect::{read_private_key, read_public_key, scan_ssh_folder};
use crate::services::key_manage::{delete_ssh_key, update_key_label};
use crate::services::key_store::suggest_filename_from_label;
use crate::services::keygen::create_key;

#[tauri::command]
pub fn list_ssh_keys() -> AppResult<SshFolderSummary> {
    scan_ssh_folder()
}

#[tauri::command]
pub fn create_ssh_key(request: CreateKeyRequest) -> AppResult<CreateKeyResult> {
    create_key(request)
}

#[tauri::command]
pub fn update_ssh_key_label(request: UpdateKeyLabelRequest) -> AppResult<SshFolderSummary> {
    update_key_label(request)
}

#[tauri::command]
pub fn delete_ssh_key_files(request: DeleteKeyRequest) -> AppResult<SshFolderSummary> {
    delete_ssh_key(request)
}

#[tauri::command]
pub fn suggest_ssh_key_filename(label: String) -> AppResult<String> {
    Ok(suggest_filename_from_label(&label))
}

#[tauri::command]
pub fn get_public_key(path: String) -> AppResult<PublicKeyView> {
    let (content, fingerprint_sha256) = read_public_key(&path)?;
    Ok(PublicKeyView {
        path,
        content,
        fingerprint_sha256,
    })
}

#[tauri::command]
pub fn reveal_private_key(path: String, confirmed: bool) -> AppResult<String> {
    read_private_key(&path, confirmed)
}
