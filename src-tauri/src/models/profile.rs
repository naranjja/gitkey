use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProfileProvider {
    Github,
    Gitlab,
    Bitbucket,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IdentityType {
    Personal,
    Work,
    Client,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TestStatus {
    Success,
    Failed,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityProfile {
    pub id: String,
    pub display_name: String,
    pub description: Option<String>,
    pub provider: ProfileProvider,
    pub identity_type: IdentityType,
    pub ssh_key_id: Option<String>,
    pub ssh_host_alias: String,
    pub hostname: String,
    pub git_user_name: Option<String>,
    pub git_user_email: Option<String>,
    pub default_namespace: Option<String>,
    pub linked_repository_paths: Vec<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub is_default: bool,
    pub last_test_status: TestStatus,
    pub last_test_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProfileRequest {
    pub display_name: String,
    pub description: Option<String>,
    pub provider: ProfileProvider,
    pub identity_type: IdentityType,
    pub ssh_key_id: Option<String>,
    pub ssh_host_alias: Option<String>,
    pub hostname: Option<String>,
    pub git_user_name: Option<String>,
    pub git_user_email: Option<String>,
    pub default_namespace: Option<String>,
    pub color: Option<String>,
    pub confirm_duplicate_alias: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProfileRequest {
    pub id: String,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub ssh_key_id: Option<String>,
    pub ssh_host_alias: Option<String>,
    pub hostname: Option<String>,
    pub git_user_name: Option<String>,
    pub git_user_email: Option<String>,
    pub default_namespace: Option<String>,
    pub color: Option<String>,
    pub is_default: Option<bool>,
    pub confirm_duplicate_alias: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteProfileRequest {
    pub id: String,
    pub remove_ssh_config_alias: bool,
    pub unload_key_from_agent: bool,
    pub delete_ssh_key_files: bool,
    pub confirm_delete_key_files: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileApplyPreview {
    pub commands: Vec<String>,
}
