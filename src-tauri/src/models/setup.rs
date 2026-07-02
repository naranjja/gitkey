use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupStatus {
    pub agent_running: bool,
    pub has_ssh_key: bool,
    pub github_key_added: bool,
    pub has_profile: bool,
    pub profile_key_loaded: bool,
    pub profile_test_passed: bool,
    pub git_ssh_configured: bool,
    pub recommended_ssh_command: Option<String>,
    pub current_ssh_command: Option<String>,
    pub primary_profile_id: Option<String>,
    pub primary_profile_alias: Option<String>,
    pub primary_key_filename: Option<String>,
    pub primary_key_label: Option<String>,
    pub steps_complete: u8,
    pub steps_total: u8,
    pub ready_for_git_push: bool,
}
