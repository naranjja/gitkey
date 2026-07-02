use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticStatus {
    Success,
    PermissionDenied,
    WrongKey,
    HostUnknown,
    AgentNotRunning,
    KeyNotLoaded,
    ConfigError,
    ToolMissing,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticResult {
    pub status: DiagnosticStatus,
    pub summary: String,
    pub raw_output: String,
    pub recommended_fix: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInfo {
    pub name: String,
    pub path: Option<String>,
    pub version: Option<String>,
    pub available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemDiagnostics {
    pub ssh_dir: String,
    pub app_data_dir: String,
    pub ssh_auth_sock: Option<String>,
    pub tools: Vec<ToolInfo>,
    pub agent_running: bool,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSummary {
    pub ssh_dir: String,
    pub private_key_count: usize,
    pub public_key_count: usize,
    pub agent_running: bool,
    pub loaded_key_count: usize,
    pub host_entry_count: usize,
    pub profile_count: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshTestRequest {
    pub target: String,
    pub verbose: bool,
}
