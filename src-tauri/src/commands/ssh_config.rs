use crate::error::AppResult;
use crate::models::ssh_host::{SshConfigBackup, SshHostEntry, UpsertHostRequest};
use crate::services::config_io::{
    delete_managed_host, list_backups, list_hosts, restore_backup, upsert_managed_host,
};

#[tauri::command]
pub fn list_ssh_hosts() -> AppResult<Vec<SshHostEntry>> {
    list_hosts()
}

#[tauri::command]
pub fn upsert_ssh_host(request: UpsertHostRequest) -> AppResult<Vec<SshHostEntry>> {
    upsert_managed_host(request)
}

#[tauri::command]
pub fn delete_ssh_host(alias: String, profile_id: Option<String>) -> AppResult<Vec<SshHostEntry>> {
    delete_managed_host(&alias, profile_id.as_deref())
}

#[tauri::command]
pub fn list_ssh_config_backups() -> AppResult<Vec<SshConfigBackup>> {
    list_backups()
}

#[tauri::command]
pub fn restore_ssh_config_backup(filename: String) -> AppResult<Vec<SshHostEntry>> {
    restore_backup(&filename)
}
