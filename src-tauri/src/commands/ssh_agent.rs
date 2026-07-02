use crate::error::AppResult;
use crate::services::agent::{
    add_key_to_agent, get_agent_status, remove_all_keys_from_agent, remove_key_from_agent,
    start_windows_agent, AgentStatus,
};

#[tauri::command]
pub fn get_ssh_agent_status() -> AppResult<AgentStatus> {
    get_agent_status()
}

#[tauri::command]
pub fn ssh_agent_add_key(private_key_path: String) -> AppResult<String> {
    add_key_to_agent(&private_key_path)
}

#[tauri::command]
pub fn ssh_agent_remove_key(private_key_path: String) -> AppResult<String> {
    remove_key_from_agent(&private_key_path)
}

#[tauri::command]
pub fn ssh_agent_remove_all_keys(confirm: bool) -> AppResult<String> {
    remove_all_keys_from_agent(confirm)
}

#[tauri::command]
pub fn ssh_agent_start_windows() -> AppResult<String> {
    start_windows_agent()
}
