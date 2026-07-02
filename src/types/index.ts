export type SshFileType =
  | "private_key"
  | "public_key"
  | "config"
  | "known_hosts"
  | "authorized_keys"
  | "other";

export interface SshKey {
  id: string;
  label: string;
  filename: string;
  file_type: SshFileType;
  private_key_path?: string | null;
  public_key_path?: string | null;
  key_type?: string | null;
  fingerprint_sha256?: string | null;
  comment?: string | null;
  has_passphrase?: boolean | null;
  has_matching_pub: boolean;
  is_loaded_in_agent: boolean;
  permissions?: string | null;
  permissions_warning?: string | null;
  created_at?: string | null;
  modified_at?: string | null;
}

export interface SshFolderSummary {
  ssh_dir: string;
  private_key_count: number;
  public_key_count: number;
  keys: SshKey[];
  warnings: string[];
}

export type KeyAlgorithm = "ed25519" | "rsa4096";

export interface CreateKeyRequest {
  label: string;
  filename: string;
  comment: string;
  passphrase?: string | null;
  algorithm: KeyAlgorithm;
  confirm_overwrite: boolean;
  target_service: string;
}

export interface CreateKeyResult {
  key: SshKey;
  public_key_content: string;
  instructions: string;
}

export interface UpdateKeyLabelRequest {
  filename: string;
  label: string;
}

export interface DeleteKeyRequest {
  filename: string;
  confirm: boolean;
  unload_from_agent: boolean;
}

export interface SshHostEntry {
  alias: string;
  hostname?: string | null;
  user?: string | null;
  identity_file?: string | null;
  identities_only?: boolean | null;
  port?: number | null;
  add_keys_to_agent?: boolean | null;
  use_keychain?: boolean | null;
  extra_options: Record<string, string>;
  is_managed: boolean;
  profile_id?: string | null;
  raw_block: string;
}

export interface UpsertHostRequest {
  alias: string;
  hostname: string;
  user?: string | null;
  identity_file: string;
  identities_only?: boolean | null;
  port?: number | null;
  add_keys_to_agent?: boolean | null;
  use_keychain?: boolean | null;
  profile_id?: string | null;
  confirm_unmanaged_overwrite: boolean;
}

export interface SshConfigBackup {
  filename: string;
  path: string;
  created_at: string;
}

export type GitProvider = "github" | "gitlab" | "bitbucket" | "custom" | "unknown";

export interface GitRemote {
  name: string;
  url: string;
  fetch_url?: string | null;
  push_url?: string | null;
  protocol: string;
  detected_provider: GitProvider;
  detected_host_alias?: string | null;
  detected_hostname?: string | null;
  repo_path?: string | null;
}

export interface GitRepository {
  path: string;
  remotes: GitRemote[];
  local_user_name?: string | null;
  local_user_email?: string | null;
  detected_profile_id?: string | null;
}

export interface RemoteChangePreview {
  commands: string[];
  new_url: string;
}

export interface ApplyRemoteRequest {
  repo_path: string;
  remote_name: string;
  host_alias: string;
  confirm: boolean;
}

export type ProfileProvider = "github" | "gitlab" | "bitbucket" | "custom";
export type IdentityType = "personal" | "work" | "client" | "other";
export type TestStatus = "success" | "failed" | "unknown";

export interface IdentityProfile {
  id: string;
  display_name: string;
  description?: string | null;
  provider: ProfileProvider;
  identity_type: IdentityType;
  ssh_key_id?: string | null;
  ssh_host_alias: string;
  hostname: string;
  git_user_name?: string | null;
  git_user_email?: string | null;
  default_namespace?: string | null;
  linked_repository_paths: string[];
  color?: string | null;
  icon?: string | null;
  is_default: boolean;
  last_test_status: TestStatus;
  last_test_at?: string | null;
  created_at: string;
  updated_at: string;
}

export interface CreateProfileRequest {
  display_name: string;
  description?: string | null;
  provider: ProfileProvider;
  identity_type: IdentityType;
  ssh_key_id?: string | null;
  ssh_host_alias?: string | null;
  hostname?: string | null;
  git_user_name?: string | null;
  git_user_email?: string | null;
  default_namespace?: string | null;
  color?: string | null;
  confirm_duplicate_alias: boolean;
}

export interface UpdateProfileRequest {
  id: string;
  display_name?: string | null;
  description?: string | null;
  ssh_key_id?: string | null;
  ssh_host_alias?: string | null;
  hostname?: string | null;
  git_user_name?: string | null;
  git_user_email?: string | null;
  default_namespace?: string | null;
  color?: string | null;
  is_default?: boolean | null;
  confirm_duplicate_alias: boolean;
}

export interface DeleteProfileRequest {
  id: string;
  remove_ssh_config_alias: boolean;
  unload_key_from_agent: boolean;
  delete_ssh_key_files: boolean;
  confirm_delete_key_files: boolean;
}

export interface ApplyProfileToRepoRequest {
  repo_path: string;
  profile_id: string;
  remote_name?: string | null;
  set_global_git_config: boolean;
  confirm: boolean;
}

export type DiagnosticStatus =
  | "success"
  | "permission_denied"
  | "wrong_key"
  | "host_unknown"
  | "agent_not_running"
  | "key_not_loaded"
  | "config_error"
  | "tool_missing"
  | "error";

export interface DiagnosticResult {
  status: DiagnosticStatus;
  summary: string;
  raw_output: string;
  recommended_fix?: string | null;
}

export interface ToolInfo {
  name: string;
  path?: string | null;
  version?: string | null;
  available: boolean;
}

export interface SystemDiagnostics {
  ssh_dir: string;
  app_data_dir: string;
  ssh_auth_sock?: string | null;
  tools: ToolInfo[];
  agent_running: boolean;
  warnings: string[];
}

export interface DashboardSummary {
  ssh_dir: string;
  private_key_count: number;
  public_key_count: number;
  agent_running: boolean;
  loaded_key_count: number;
  host_entry_count: number;
  profile_count: number;
  warnings: string[];
}

export interface AgentStatus {
  running: boolean;
  message: string;
  loaded_keys: {
    fingerprint: string;
    key_type: string;
    comment: string;
  }[];
}

export interface SshTestRequest {
  target: string;
  verbose: boolean;
}

export type { SetupStatus } from "./setup";
