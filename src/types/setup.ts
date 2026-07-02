export interface SetupStatus {
  agent_running: boolean;
  has_ssh_key: boolean;
  github_key_added: boolean;
  has_profile: boolean;
  profile_key_loaded: boolean;
  profile_test_passed: boolean;
  git_ssh_configured: boolean;
  recommended_ssh_command?: string | null;
  current_ssh_command?: string | null;
  primary_profile_id?: string | null;
  primary_profile_alias?: string | null;
  primary_key_filename?: string | null;
  primary_key_label?: string | null;
  steps_complete: number;
  steps_total: number;
  ready_for_git_push: boolean;
}
