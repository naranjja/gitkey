import { invoke } from "@tauri-apps/api/core";
import type {
  AgentStatus,
  ApplyProfileToRepoRequest,
  ApplyRemoteRequest,
  CreateKeyRequest,
  CreateKeyResult,
  DeleteKeyRequest,
  CreateProfileRequest,
  DashboardSummary,
  DeleteProfileRequest,
  DiagnosticResult,
  GitRepository,
  IdentityProfile,
  RemoteChangePreview,
  SshConfigBackup,
  SshFolderSummary,
  SshHostEntry,
  SshTestRequest,
  SystemDiagnostics,
  SetupStatus,
  UpdateProfileRequest,
  UpdateKeyLabelRequest,
  UpsertHostRequest,
} from "@/types";

export const api = {
  listSshKeys: () => invoke<SshFolderSummary>("list_ssh_keys"),
  createSshKey: (request: CreateKeyRequest) =>
    invoke<CreateKeyResult>("create_ssh_key", { request }),
  updateSshKeyLabel: (request: UpdateKeyLabelRequest) =>
    invoke<SshFolderSummary>("update_ssh_key_label", { request }),
  deleteSshKey: (request: DeleteKeyRequest) =>
    invoke<SshFolderSummary>("delete_ssh_key_files", { request }),
  suggestSshKeyFilename: (label: string) =>
    invoke<string>("suggest_ssh_key_filename", { label }),
  getPublicKey: (path: string) =>
    invoke<{ path: string; content: string; fingerprint_sha256: string }>(
      "get_public_key",
      { path },
    ),
  revealPrivateKey: (path: string, confirmed: boolean) =>
    invoke<string>("reveal_private_key", { path, confirmed }),

  getAgentStatus: () => invoke<AgentStatus>("get_ssh_agent_status"),
  agentAddKey: (privateKeyPath: string) =>
    invoke<string>("ssh_agent_add_key", { privateKeyPath }),
  agentRemoveKey: (privateKeyPath: string) =>
    invoke<string>("ssh_agent_remove_key", { privateKeyPath }),
  agentRemoveAll: (confirm: boolean) =>
    invoke<string>("ssh_agent_remove_all_keys", { confirm }),
  agentStartWindows: () => invoke<string>("ssh_agent_start_windows"),

  listSshHosts: () => invoke<SshHostEntry[]>("list_ssh_hosts"),
  upsertSshHost: (request: UpsertHostRequest) =>
    invoke<SshHostEntry[]>("upsert_ssh_host", { request }),
  deleteSshHost: (alias: string, profileId?: string) =>
    invoke<SshHostEntry[]>("delete_ssh_host", { alias, profileId }),
  listConfigBackups: () =>
    invoke<SshConfigBackup[]>("list_ssh_config_backups"),
  restoreConfigBackup: (filename: string) =>
    invoke<SshHostEntry[]>("restore_ssh_config_backup", { filename }),

  inspectGitRepo: (repoPath: string) =>
    invoke<GitRepository>("inspect_git_repository", { repoPath }),
  previewRemoteChange: (
    repoPath: string,
    remoteName: string,
    hostAlias: string,
  ) =>
    invoke<RemoteChangePreview>("preview_git_remote_change", {
      repoPath,
      remoteName,
      hostAlias,
    }),
  applyRemoteChange: (request: ApplyRemoteRequest) =>
    invoke<GitRepository>("apply_git_remote_change", { request }),
  previewProfileApply: (
    profileId: string,
    repoPath: string,
    remoteName?: string,
    setGlobalGitConfig = false,
  ) =>
    invoke<string[]>("preview_profile_apply_to_repo", {
      profileId,
      repoPath,
      remoteName,
      setGlobalGitConfig,
    }),
  applyProfileToRepo: (request: ApplyProfileToRepoRequest) =>
    invoke<GitRepository>("apply_profile_to_git_repo", { request }),

  runSshTest: (request: SshTestRequest) =>
    invoke<DiagnosticResult>("run_ssh_test", { request }),
  runProfileSshTest: (profileId: string, verbose = false) =>
    invoke<DiagnosticResult>("run_profile_ssh_test", { profileId, verbose }),

  getSystemDiagnostics: () =>
    invoke<SystemDiagnostics>("get_system_diagnostics"),
  getDashboardSummary: () =>
    invoke<DashboardSummary>("get_dashboard_summary"),
  fixSshPermissions: () =>
    invoke<string[]>("fix_ssh_folder_permissions"),

  listProfiles: () => invoke<IdentityProfile[]>("list_identity_profiles"),
  getProfile: (id: string) =>
    invoke<IdentityProfile>("get_identity_profile", { id }),
  createProfile: (request: CreateProfileRequest) =>
    invoke<IdentityProfile>("create_identity_profile", { request }),
  updateProfile: (request: UpdateProfileRequest) =>
    invoke<IdentityProfile>("update_identity_profile", { request }),
  deleteProfile: (request: DeleteProfileRequest) =>
    invoke<void>("delete_identity_profile", { request }),
  loadProfileKey: (profileId: string) =>
    invoke<string>("load_profile_agent_key", { profileId }),
  unloadProfileKey: (profileId: string) =>
    invoke<string>("unload_profile_agent_key", { profileId }),
  suggestProfileAlias: (
    provider: string,
    identityType: string,
    displayName: string,
  ) =>
    invoke<string>("suggest_profile_alias", {
      provider,
      identityType,
      displayName,
    }),

  getSetupStatus: () => invoke<SetupStatus>("get_gitkey_setup_status"),
  markGithubKeyAdded: (added: boolean) =>
    invoke<SetupStatus>("mark_github_key_added_step", { added }),
  fixGitSsh: () => invoke<SetupStatus>("fix_git_ssh_setup"),
};
