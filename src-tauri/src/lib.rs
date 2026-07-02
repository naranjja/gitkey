mod commands;
mod error;
mod models;
mod services;

use commands::{
    diagnostics::{
        fix_ssh_folder_permissions, get_dashboard_summary, get_system_diagnostics,
        run_profile_ssh_test, run_ssh_test,
    },
    git_repo::{
        apply_git_remote_change, apply_profile_to_git_repo, inspect_git_repository,
        preview_git_remote_change, preview_profile_apply_to_repo,
    },
    profiles::{
        create_identity_profile, delete_identity_profile, get_identity_profile,
        link_repo_to_profile, list_identity_profiles, load_profile_agent_key,
        suggest_profile_alias, unload_profile_agent_key, update_identity_profile,
    },
    setup::{
        fix_git_ssh_setup, get_gitkey_setup_status, mark_github_key_added_step,
    },
    ssh_agent::{
        get_ssh_agent_status, ssh_agent_add_key, ssh_agent_remove_all_keys,
        ssh_agent_remove_key, ssh_agent_start_windows,
    },
    ssh_config::{
        delete_ssh_host, list_ssh_config_backups, list_ssh_hosts, restore_ssh_config_backup,
        upsert_ssh_host,
    },
    ssh_keys::{
        create_ssh_key, delete_ssh_key_files, get_public_key, list_ssh_keys, reveal_private_key,
        suggest_ssh_key_filename, update_ssh_key_label,
    },
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            list_ssh_keys,
            create_ssh_key,
            update_ssh_key_label,
            delete_ssh_key_files,
            suggest_ssh_key_filename,
            get_public_key,
            reveal_private_key,
            get_ssh_agent_status,
            ssh_agent_add_key,
            ssh_agent_remove_key,
            ssh_agent_remove_all_keys,
            ssh_agent_start_windows,
            list_ssh_hosts,
            upsert_ssh_host,
            delete_ssh_host,
            list_ssh_config_backups,
            restore_ssh_config_backup,
            inspect_git_repository,
            preview_git_remote_change,
            apply_git_remote_change,
            preview_profile_apply_to_repo,
            apply_profile_to_git_repo,
            run_ssh_test,
            run_profile_ssh_test,
            get_system_diagnostics,
            get_dashboard_summary,
            fix_ssh_folder_permissions,
            list_identity_profiles,
            get_identity_profile,
            create_identity_profile,
            update_identity_profile,
            delete_identity_profile,
            load_profile_agent_key,
            unload_profile_agent_key,
            link_repo_to_profile,
            suggest_profile_alias,
            get_gitkey_setup_status,
            mark_github_key_added_step,
            fix_git_ssh_setup,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
