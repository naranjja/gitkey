use crate::error::AppResult;
use crate::models::diagnostic::{DashboardSummary, DiagnosticResult, SshTestRequest, SystemDiagnostics};
use crate::models::profile::TestStatus;
use crate::services::agent::{get_agent_status, is_agent_running};
use crate::services::config_io::list_hosts;
use crate::services::key_detect::scan_ssh_folder;
use crate::services::paths::{app_data_dir, fix_ssh_permissions, resolve_tool, ssh_dir};
use crate::services::process::tool_version;
use crate::services::profile_store::{list_profiles, update_test_result};
use crate::services::ssh_test::{test_connection, test_connection_with_hostname};

#[tauri::command]
pub fn run_ssh_test(request: SshTestRequest) -> AppResult<DiagnosticResult> {
    test_connection(&request.target, request.verbose)
}

#[tauri::command]
pub fn run_profile_ssh_test(profile_id: String, verbose: bool) -> AppResult<DiagnosticResult> {
    let profile = crate::services::profile_store::get_profile(&profile_id)?;
    let result = test_connection_with_hostname(
        &profile.ssh_host_alias,
        Some(&profile.hostname),
        verbose,
    )?;
    let status = if result.status == crate::models::diagnostic::DiagnosticStatus::Success {
        TestStatus::Success
    } else {
        TestStatus::Failed
    };
    let _ = update_test_result(&profile_id, status);
    Ok(result)
}

#[tauri::command]
pub fn get_system_diagnostics() -> AppResult<SystemDiagnostics> {
    let ssh_dir_path = ssh_dir()?.to_string_lossy().to_string();
    let app_data = app_data_dir()?.to_string_lossy().to_string();
    let ssh_auth_sock = std::env::var("SSH_AUTH_SOCK").ok();

    let tool_names = ["ssh", "ssh-add", "ssh-keygen", "git"];
    let mut tools = Vec::new();
    let mut warnings = Vec::new();

    for name in tool_names {
        let path = resolve_tool(name).ok().map(|p| p.to_string_lossy().to_string());
        let version = match name {
            "ssh" => tool_version(name, &["-V"]),
            "git" => tool_version(name, &["--version"]),
            _ => None,
        };
        let available = path.is_some();
        if !available {
            warnings.push(format!("{name} not found on PATH"));
        }
        tools.push(crate::models::diagnostic::ToolInfo {
            name: name.to_string(),
            path,
            version,
            available,
        });
    }

    let folder = scan_ssh_folder().unwrap_or_else(|_| crate::models::ssh_key::SshFolderSummary {
        ssh_dir: ssh_dir_path.clone(),
        private_key_count: 0,
        public_key_count: 0,
        keys: vec![],
        warnings: vec![],
    });

    warnings.extend(folder.warnings);

    Ok(SystemDiagnostics {
        ssh_dir: ssh_dir_path,
        app_data_dir: app_data,
        ssh_auth_sock,
        tools,
        agent_running: is_agent_running(),
        warnings,
    })
}

#[tauri::command]
pub fn get_dashboard_summary() -> AppResult<DashboardSummary> {
    let folder = scan_ssh_folder()?;
    let agent = get_agent_status().unwrap_or_else(|_| crate::services::agent::AgentStatus {
        running: false,
        message: "Unknown".into(),
        loaded_keys: vec![],
    });
    let hosts = list_hosts().unwrap_or_default();
    let profiles = list_profiles().unwrap_or_default();

    Ok(DashboardSummary {
        ssh_dir: folder.ssh_dir,
        private_key_count: folder.private_key_count,
        public_key_count: folder.public_key_count,
        agent_running: agent.running,
        loaded_key_count: agent.loaded_keys.len(),
        host_entry_count: hosts.len(),
        profile_count: profiles.len(),
        warnings: folder.warnings,
    })
}

#[tauri::command]
pub fn fix_ssh_folder_permissions() -> AppResult<Vec<String>> {
    fix_ssh_permissions()
}
