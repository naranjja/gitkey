use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshHostEntry {
    pub alias: String,
    pub hostname: Option<String>,
    pub user: Option<String>,
    pub identity_file: Option<String>,
    pub identities_only: Option<bool>,
    pub port: Option<u16>,
    pub add_keys_to_agent: Option<bool>,
    pub use_keychain: Option<bool>,
    pub extra_options: BTreeMap<String, String>,
    pub is_managed: bool,
    pub profile_id: Option<String>,
    pub raw_block: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshConfigBackup {
    pub filename: String,
    pub path: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertHostRequest {
    pub alias: String,
    pub hostname: String,
    pub user: Option<String>,
    pub identity_file: String,
    pub identities_only: Option<bool>,
    pub port: Option<u16>,
    pub add_keys_to_agent: Option<bool>,
    pub use_keychain: Option<bool>,
    pub profile_id: Option<String>,
    pub confirm_unmanaged_overwrite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostTemplate {
    GithubPersonal,
    GithubWork,
    GitlabPersonal,
    GitlabWork,
    Bitbucket,
    CustomServer,
}
