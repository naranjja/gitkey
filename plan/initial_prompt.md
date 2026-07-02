Build a local-first cross-platform Git Identity Manager for Windows, macOS, and Linux. The app should manage SSH keys, SSH agents, SSH config Host aliases, and per-repository Git identity settings through a GUI, centered around user-friendly identity profiles such as Personal, Work, and Client.

Goal:
Create a clean GUI for users who do not want to remember ssh-keygen, ssh-add, ssh-agent, or ~/.ssh/config syntax. The app should let the user inspect, create, label, organize, activate, deactivate, and test SSH keys used for GitHub, GitLab, Bitbucket, servers, and other SSH targets.

Tech stack:

* Tauri v2
* Rust backend
* Frontend: React + TypeScript
* UI: modern, minimal, native-feeling
* Styling: Tailwind CSS or equivalent
* State management: keep simple; Zustand is acceptable
* Data storage: local encrypted or local config file, depending on what is safest/practical
* No server
* No account system
* No telemetry

Core features:

1. SSH folder scanner

* Detect the user’s SSH directory:

  * Windows: %USERPROFILE%.ssh
  * macOS/Linux: ~/.ssh
* List files found in the SSH folder.
* Detect likely private keys, public keys, config files, known_hosts, authorized_keys, and unrelated files.
* Never print private key contents to the UI by default.
* Show metadata:

  * filename
  * file type
  * key type if detectable: ed25519, rsa, ecdsa, etc.
  * public key fingerprint
  * whether a matching .pub file exists
  * created/modified date
  * file permissions where relevant
  * whether it appears to be encrypted/passphrase-protected if detectable
  * whether it is currently loaded in ssh-agent, if detectable

2. SSH key creation

* Allow creating new SSH key pairs from the GUI.
* Supported key types:

  * ed25519 as default/recommended
  * rsa 4096 as optional compatibility mode
* Fields:

  * key label / friendly name
  * filename
  * comment/email
  * optional passphrase
  * confirm passphrase
  * target service: GitHub, GitLab, Bitbucket, Server/Custom
* Run key generation locally using native functionality or safe subprocess invocation.
* Prefer Rust-native generation if secure and practical; otherwise call ssh-keygen with carefully validated arguments.
* Prevent overwriting existing keys unless the user explicitly confirms.
* Save keys to ~/.ssh with safe permissions.
* Create both private and public key files.
* After creation, show the public key with a copy button and service-specific instructions.

3. Public key viewer

* Allow viewing/copying only public keys by default.
* For private keys:

  * do not display the private key unless the user explicitly chooses “Reveal private key”
  * require confirmation before revealing
  * add warning text
  * provide copy only after confirmation
* Show key fingerprint in SHA256 format.

4. SSH agent management

* Detect available SSH agent:

  * Windows OpenSSH Authentication Agent service
  * macOS ssh-agent
  * Linux ssh-agent where available
* Show whether an agent is running.
* Show keys currently loaded in the agent by calling equivalent of ssh-add -l.
* Allow adding a key to the agent.
* Allow removing a key from the agent.
* Allow removing all keys from the agent, with confirmation.
* On Windows, allow starting/enabling the OpenSSH Authentication Agent service if available.
* The user should not have to manually run ssh-add.
* If a key has a passphrase, the app should allow the normal OS/terminal prompt or provide a secure prompt if feasible.
* Be transparent if the OS requires additional setup.

5. SSH config manager

* Parse ~/.ssh/config safely.
* Preserve comments and existing formatting as much as practical.
* Show Host entries in a GUI.
* Allow creating/editing Host aliases for Git identities.
* Fields:

  * Host alias, e.g. github-personal
  * HostName, e.g. github.com
  * User, usually git
  * IdentityFile
  * IdentitiesOnly yes/no
  * Port
  * AddKeysToAgent
  * UseKeychain for macOS, if relevant
* Provide templates:

  * GitHub personal
  * GitHub work
  * GitLab personal
  * GitLab work
  * Bitbucket
  * Custom server
* Automatically suggest aliases like:

  * github-personal
  * github-work
  * gitlab-personal
  * gitlab-work
* Validate config before saving.
* Always create a timestamped backup before modifying ~/.ssh/config.
* Provide a rollback/restore-from-backup option.

6. Git repo helper

* Allow the user to select a local Git repository folder.
* Read its current remotes.
* Show whether the remote uses HTTPS or SSH.
* Show which Host alias the remote currently uses.
* Allow changing the remote to use a selected SSH Host alias.
* Example:

  * from: [git@github.com](mailto:git@github.com):user/repo.git
  * to: git@github-personal:user/repo.git
* Support GitHub, GitLab, Bitbucket, and custom SSH remotes.
* Do not push, pull, or mutate anything except the remote URL unless explicitly requested.
* Confirm before changing a repo remote.
* Show the exact command that will be run:

  * git remote set-url origin ...

7. Connection testing

* Allow testing a Host alias or raw host.
* Run commands like:

  * ssh -T git@github-personal
  * ssh -T git@gitlab-work
  * ssh -vT git@github-personal, optionally in verbose/debug mode
* Display human-readable results:

  * success
  * permission denied
  * wrong key
  * host unknown
  * agent not running
  * key not loaded
  * config error
* Preserve raw output in an expandable “details” section.
* Never hide errors.

8. Safety and permissions

* The app must be conservative with private key handling.
* Never upload keys.
* Never log private key contents.
* Never store passphrases in plaintext.
* Avoid storing passphrases at all unless OS keychain integration is explicitly implemented.
* File writes must be atomic where possible.
* Always back up config before modification.
* Warn if private key file permissions are too open on macOS/Linux.
* Offer to fix permissions:

  * chmod 700 ~/.ssh
  * chmod 600 private keys
  * chmod 644 public keys/config as appropriate
* On Windows, provide guidance rather than unsafe chmod equivalents unless proper ACL handling is implemented.

9. UX design

* Main sections:

  * Dashboard
  * Keys
  * Agent
  * SSH Config
  * Git Repositories
  * Tests / Diagnostics
  * Settings
* Dashboard should show:

  * SSH folder path
  * number of private keys
  * number of public keys
  * agent status
  * loaded keys
  * config status
  * recent issues/warnings
* Use clear language:

  * “Loaded in agent” instead of “ssh-add’d”
  * “Git identity alias” instead of only “Host alias”
  * “Public key to add to GitHub/GitLab”
* Provide copy buttons for public keys, fingerprints, and commands.
* Provide a command preview before running destructive or mutating commands.
* Add empty states and explanations for non-expert users.

10. Diagnostics

* Show detected paths:

  * ssh executable path
  * ssh-add executable path
  * ssh-keygen executable path
  * git executable path
  * SSH_AUTH_SOCK if available
* Check versions:

  * ssh -V
  * git --version
* Check if OpenSSH tools are installed.
* If a dependency is missing, show instructions for the current OS.

11. Identity profiles

Add a first-class concept called “Profiles” or “Git Identities.” A profile represents a complete SSH/Git identity such as Personal, Work, Client X, or Open Source.

Profile fields:

* profile_id
* display_name, e.g. Personal, Laureate, Client X
* description
* default_provider:

  * GitHub
  * GitLab
  * Bitbucket
  * Custom
* ssh_key_id
* ssh_host_alias
* hostname, e.g. github.com or gitlab.com
* git_user_name
* git_user_email
* default_remote_username_or_namespace
* color/icon
* created_at
* updated_at

Profile behavior:

* A profile should connect the following pieces:

  * one SSH key
  * one SSH config Host alias
  * optional Git user.name
  * optional Git user.email
  * one or more Git repositories
* The user should be able to create a profile from a wizard:

  1. Choose provider: GitHub, GitLab, Bitbucket, Custom
  2. Choose identity type: Personal, Work, Client, Other
  3. Select existing SSH key or create a new one
  4. Create or select SSH Host alias
  5. Add Git name/email for this identity
  6. Optionally test connection
  7. Optionally apply profile to a selected Git repo
* Suggested aliases:

  * github-personal
  * github-work
  * github-client-name
  * gitlab-personal
  * gitlab-work
  * gitlab-client-name
* The app should prevent duplicate confusing aliases unless the user explicitly confirms.
* Profiles should be editable and deletable.
* Deleting a profile should not delete SSH keys by default.
* Deleting a profile should offer separate options:

  * remove profile only
  * remove SSH config alias
  * unload key from agent
  * delete SSH key files, with strong warning
* Profiles should make it obvious which SSH key, Host alias, and Git email are being used.

Profile dashboard:

* Show all profiles as cards.
* Each card should show:

  * profile name
  * provider
  * hostname
  * Host alias
  * linked SSH key
  * fingerprint
  * whether the key is loaded in the agent
  * number of linked repositories
  * last successful connection test
* Add quick actions:

  * Load key
  * Unload key
  * Copy public key
  * Test connection
  * Apply to repo
  * Edit SSH config entry
  * Open linked repos

Repository-profile mapping:

* When selecting a Git repo, detect whether it matches an existing profile by:

  * remote host alias
  * remote hostname
  * Git user.email
  * linked SSH key if detectable
* Show the currently detected profile.
* Allow applying a profile to a repo.
* Applying a profile to a repo should be able to:

  * update the Git remote URL to use the profile’s Host alias
  * set local Git config user.name
  * set local Git config user.email
* Do not modify global Git config unless the user explicitly chooses “Set as global default.”
* Always show a preview before applying:

  * git remote set-url origin ...
  * git config user.name ...
  * git config user.email ...
* Confirm before making changes.

Global default profile:

* Allow marking one profile as the default for new repositories.
* The default profile can be used for suggestions, but the app should not silently apply it to repos.
* Optional future feature:

  * monitor/open recently used Git repos and suggest applying the correct profile.

Profile-specific SSH config generation:

* A profile should be able to generate or update an SSH config entry like:

Host github-personal
HostName github.com
User git
IdentityFile ~/.ssh/id_ed25519_github_personal
IdentitiesOnly yes
AddKeysToAgent yes

* On macOS, optionally support:
  UseKeychain yes

* The app should preserve manual edits where possible.

* If the generated block is managed by the app, mark it with comments:

# ssh-profile-manager:start profile_id=<id>

Host github-personal
HostName github.com
User git
IdentityFile ~/.ssh/id_ed25519_github_personal
IdentitiesOnly yes
AddKeysToAgent yes

# ssh-profile-manager:end profile_id=<id>

* Managed blocks are easier to update safely.
* Existing unmanaged Host entries should not be overwritten unless the user confirms.

Additional data model:

* IdentityProfile:

  * id
  * display_name
  * description
  * provider
  * identity_type
  * ssh_key_id
  * ssh_host_alias
  * hostname
  * git_user_name
  * git_user_email
  * default_namespace
  * linked_repository_paths
  * color
  * icon
  * is_default
  * last_test_status
  * last_test_at
  * created_at
  * updated_at

Additional MVP requirement:
Add Profiles to the MVP. The first MVP should support:

1. Create a profile.
2. Link a profile to an existing or newly created SSH key.
3. Generate a managed SSH config Host alias for the profile.
4. Load/unload the profile’s key into/from ssh-agent.
5. Test the profile’s SSH connection.
6. Apply the profile to a selected Git repository by updating the repo remote and local Git user.name/user.email.


Implementation requirements:

* Use Tauri commands for all filesystem and process operations.
* Never allow arbitrary command execution from the frontend.
* Validate all user inputs before passing them to subprocesses.
* Use allowlisted commands and structured arguments.
* Do not invoke shell=True / shell command strings unless absolutely necessary.
* Use Rust std::process::Command with argument arrays.
* Handle paths safely across Windows/macOS/Linux.
* Use serde types for command inputs/outputs.
* Keep private key content out of logs.
* Add unit tests for:

  * SSH config parser
  * SSH config writer/backup behavior
  * key file detection
  * remote URL parsing/conversion
  * command argument construction
* Add integration tests where feasible.

MVP scope:
Implement the following first:

1. Detect ~/.ssh folder and list keys safely.
2. Show public keys and fingerprints.
3. Create new ed25519 key pair.
4. Detect ssh-agent status and list loaded keys.
5. Add/remove keys from ssh-agent.
6. Parse and edit ~/.ssh/config Host aliases.
7. Select a Git repo and switch remote to a selected Host alias.
8. Test SSH connection for a selected alias.

Do not implement cloud sync, team sharing, or password-manager integration in the MVP.

Important user story:
I have several SSH identities: personal, work, and client. I often forget how to run ssh-add, how to enable the agent, and how to configure Git to use the right key. I want a GUI where I can see my stored SSH keys, see which are active, create new ones, assign them to Git host aliases, and update a repo to use the correct identity without manually editing files or remembering commands.

Suggested internal data model:

* SshKey:

  * id
  * label
  * private_key_path
  * public_key_path
  * key_type
  * fingerprint_sha256
  * comment
  * has_passphrase
  * is_loaded_in_agent
  * created_at
  * modified_at
* SshHostEntry:

  * alias
  * hostname
  * user
  * identity_file
  * identities_only
  * port
  * extra_options
* GitRepository:

  * path
  * remotes
* GitRemote:

  * name
  * url
  * detected_provider
  * detected_host_alias
* DiagnosticResult:

  * status
  * summary
  * raw_output
  * recommended_fix

Design the project structure cleanly:

* src-tauri/src/commands/

  * ssh_keys.rs
  * ssh_agent.rs
  * ssh_config.rs
  * git_repo.rs
  * diagnostics.rs
* src-tauri/src/models/
* src-tauri/src/services/
* frontend src/

  * components/
  * pages/
  * hooks/
  * lib/api.ts
  * types/

Start by generating the app scaffold and implementing the MVP in small, testable steps. Before writing code, produce a short implementation plan and identify any platform-specific caveats for Windows, macOS, and Linux.
