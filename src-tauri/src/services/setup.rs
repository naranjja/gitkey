use crate::models::setup::SetupStatus;
use crate::services::agent::is_agent_running;
use crate::services::git_ssh::{
    current_git_ssh_command, is_git_ssh_configured, recommended_git_ssh_command,
};
use crate::services::key_detect::scan_ssh_folder;
use crate::services::key_store::get_label;
use crate::services::profile_store::list_profiles;
use crate::services::setup_store::is_github_key_added;

const STEPS_TOTAL: u8 = 6;

pub fn get_setup_status() -> SetupStatus {
    let agent_running = is_agent_running();
    let folder = scan_ssh_folder().ok();
    let private_keys: Vec<_> = folder
        .as_ref()
        .map(|f| {
            f.keys
                .iter()
                .filter(|k| k.file_type == crate::models::ssh_key::SshFileType::PrivateKey)
                .collect()
        })
        .unwrap_or_default();

    let has_ssh_key = !private_keys.is_empty();
    let github_key_added = is_github_key_added();

    let profiles = list_profiles().unwrap_or_default();
    let primary_profile = profiles
        .iter()
        .find(|p| p.is_default)
        .or_else(|| profiles.first());

    let has_profile = primary_profile.is_some();
    let profile_key_loaded = primary_profile
        .and_then(|p| p.ssh_key_id.as_ref())
        .and_then(|id| private_keys.iter().find(|k| k.id == *id))
        .map(|k| k.is_loaded_in_agent)
        .unwrap_or(false);
    let profile_test_passed = primary_profile
        .map(|p| p.last_test_status == crate::models::profile::TestStatus::Success)
        .unwrap_or(false);

    let git_ssh_configured = is_git_ssh_configured();

    let mut steps_complete = 0u8;
    if agent_running {
        steps_complete += 1;
    }
    if has_ssh_key {
        steps_complete += 1;
    }
    if github_key_added {
        steps_complete += 1;
    }
    if has_profile {
        steps_complete += 1;
    }
    if profile_key_loaded && profile_test_passed {
        steps_complete += 1;
    }
    if git_ssh_configured {
        steps_complete += 1;
    }

    let ready_for_git_push = agent_running
        && has_ssh_key
        && github_key_added
        && has_profile
        && profile_key_loaded
        && profile_test_passed
        && git_ssh_configured;

    let primary_key_filename = primary_profile
        .and_then(|p| p.ssh_key_id.clone())
        .or_else(|| private_keys.first().map(|k| k.filename.clone()));
    let primary_key_label = primary_key_filename
        .as_ref()
        .map(|f| get_label(f).unwrap_or_else(|| f.to_string()));

    SetupStatus {
        agent_running,
        has_ssh_key,
        github_key_added,
        has_profile,
        profile_key_loaded,
        profile_test_passed,
        git_ssh_configured,
        recommended_ssh_command: recommended_git_ssh_command(),
        current_ssh_command: current_git_ssh_command(),
        primary_profile_id: primary_profile.map(|p| p.id.clone()),
        primary_profile_alias: primary_profile.map(|p| p.ssh_host_alias.clone()),
        primary_key_filename,
        primary_key_label,
        steps_complete,
        steps_total: STEPS_TOTAL,
        ready_for_git_push,
    }
}
