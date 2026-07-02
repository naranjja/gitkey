use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SshFileType {
    PrivateKey,
    PublicKey,
    Config,
    KnownHosts,
    AuthorizedKeys,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshKey {
    pub id: String,
    pub label: String,
    pub filename: String,
    pub file_type: SshFileType,
    pub private_key_path: Option<String>,
    pub public_key_path: Option<String>,
    pub key_type: Option<String>,
    pub fingerprint_sha256: Option<String>,
    pub comment: Option<String>,
    pub has_passphrase: Option<bool>,
    pub has_matching_pub: bool,
    pub is_loaded_in_agent: bool,
    pub permissions: Option<String>,
    pub permissions_warning: Option<String>,
    pub created_at: Option<String>,
    pub modified_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshFolderSummary {
    pub ssh_dir: String,
    pub private_key_count: usize,
    pub public_key_count: usize,
    pub keys: Vec<SshKey>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyAlgorithm {
    Ed25519,
    Rsa4096,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateKeyRequest {
    pub label: String,
    pub filename: String,
    pub comment: String,
    pub passphrase: Option<String>,
    pub algorithm: KeyAlgorithm,
    pub confirm_overwrite: bool,
    pub target_service: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateKeyResult {
    pub key: SshKey,
    pub public_key_content: String,
    pub instructions: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicKeyView {
    pub path: String,
    pub content: String,
    pub fingerprint_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateKeyLabelRequest {
    pub filename: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteKeyRequest {
    pub filename: String,
    pub confirm: bool,
    pub unload_from_agent: bool,
}
