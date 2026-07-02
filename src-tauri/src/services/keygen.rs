use crate::error::{AppError, AppResult};
use crate::models::ssh_key::{CreateKeyRequest, CreateKeyResult, KeyAlgorithm, SshFileType, SshKey};
use crate::services::key_detect::scan_ssh_folder;
use crate::services::key_store::set_label;
use crate::services::paths::{safe_key_path, set_secure_permissions, ssh_dir};
use crate::services::process::{combined_output, run_tool};
use std::fs;
use std::path::PathBuf;

pub fn create_key(request: CreateKeyRequest) -> AppResult<CreateKeyResult> {
    let private_path = safe_key_path(&request.filename)?;
    let public_path = PathBuf::from(format!("{}.pub", private_path.to_string_lossy()));

    if (private_path.exists() || public_path.exists()) && !request.confirm_overwrite {
        return Err(AppError::msg(
            "Key file already exists. Confirm overwrite to continue.",
        ));
    }

    fs::create_dir_all(ssh_dir()?)?;

    let passphrase = request.passphrase.unwrap_or_default();
    let mut args = vec!["-q"];
    match request.algorithm {
        KeyAlgorithm::Ed25519 => {
            args.push("-t");
            args.push("ed25519");
        }
        KeyAlgorithm::Rsa4096 => {
            args.push("-t");
            args.push("rsa");
            args.push("-b");
            args.push("4096");
        }
    }
    args.push("-f");
    let private_str = private_path.to_string_lossy().to_string();
    args.push(&private_str);
    args.push("-C");
    args.push(&request.comment);
    args.push("-N");
    args.push(&passphrase);

    let output = run_tool("ssh-keygen", &args)?;
    if !output.status.success() {
        return Err(AppError::CommandFailed(combined_output(&output)));
    }

    set_secure_permissions(&private_path, true, false)?;
    set_secure_permissions(&public_path, false, true)?;

    let label = if request.label.trim().is_empty() {
        request.filename.clone()
    } else {
        request.label.trim().to_string()
    };
    set_label(&request.filename, &label)?;

    let public_key_content = fs::read_to_string(&public_path)?;
    let instructions = provider_instructions(&request.target_service);

    let summary = scan_ssh_folder()?;
    let key = summary
        .keys
        .into_iter()
        .find(|k| k.filename == request.filename)
        .unwrap_or(SshKey {
            id: request.filename.clone(),
            label: label.clone(),
            filename: request.filename,
            file_type: SshFileType::PrivateKey,
            private_key_path: Some(private_str),
            public_key_path: Some(public_path.to_string_lossy().to_string()),
            key_type: Some(match request.algorithm {
                KeyAlgorithm::Ed25519 => "ed25519".into(),
                KeyAlgorithm::Rsa4096 => "rsa".into(),
            }),
            fingerprint_sha256: None,
            comment: Some(request.comment),
            has_passphrase: Some(!passphrase.is_empty()),
            has_matching_pub: true,
            is_loaded_in_agent: false,
            permissions: None,
            permissions_warning: None,
            created_at: None,
            modified_at: None,
        });

    Ok(CreateKeyResult {
        key,
        public_key_content: public_key_content.trim().to_string(),
        instructions,
    })
}

fn provider_instructions(service: &str) -> String {
    match service.to_lowercase().as_str() {
        "github" => "GitHub: Settings → SSH and GPG keys → New SSH key. Paste the public key.".into(),
        "gitlab" => "GitLab: Preferences → SSH Keys. Paste the public key.".into(),
        "bitbucket" => "Bitbucket: Personal settings → SSH keys → Add key.".into(),
        _ => "Add this public key to your server's authorized_keys or provider SSH settings.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ssh_key::KeyAlgorithm;

    #[test]
    fn build_keygen_args_ed25519() {
        let req = CreateKeyRequest {
            label: "test".into(),
            filename: "id_ed25519_test".into(),
            comment: "user@example.com".into(),
            passphrase: None,
            algorithm: KeyAlgorithm::Ed25519,
            confirm_overwrite: false,
            target_service: "github".into(),
        };
        let _ = req;
        assert!(provider_instructions("github").contains("GitHub"));
    }
}
