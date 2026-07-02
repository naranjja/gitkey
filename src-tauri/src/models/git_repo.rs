use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GitProvider {
    Github,
    Gitlab,
    Bitbucket,
    Custom,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitRemote {
    pub name: String,
    pub url: String,
    pub fetch_url: Option<String>,
    pub push_url: Option<String>,
    pub protocol: String,
    pub detected_provider: GitProvider,
    pub detected_host_alias: Option<String>,
    pub detected_hostname: Option<String>,
    pub repo_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitRepository {
    pub path: String,
    pub remotes: Vec<GitRemote>,
    pub local_user_name: Option<String>,
    pub local_user_email: Option<String>,
    pub detected_profile_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteChangePreview {
    pub commands: Vec<String>,
    pub new_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyRemoteRequest {
    pub repo_path: String,
    pub remote_name: String,
    pub host_alias: String,
    pub confirm: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyProfileToRepoRequest {
    pub repo_path: String,
    pub profile_id: String,
    pub remote_name: Option<String>,
    pub set_global_git_config: bool,
    pub confirm: bool,
}
