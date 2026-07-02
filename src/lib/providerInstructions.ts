import { getProviderLabel } from "@/lib/providers";

export type GitProvider = "github" | "gitlab" | "bitbucket" | "custom";

export interface ProviderInstructions {
  title: string;
  warning: string;
  steps: string[];
  settingsUrl?: string;
  settingsLabel?: string;
}

const PUBLIC_KEY_WARNING =
  "Add your PUBLIC key only (.pub file). Never upload or paste your private key to any website or Git host.";

export function getProviderInstructions(provider: GitProvider): ProviderInstructions {
  const host = getProviderLabel(provider);

  switch (provider) {
    case "github":
      return {
        title: "Add this key to GitHub",
        warning: PUBLIC_KEY_WARNING,
        settingsUrl: "https://github.com/settings/ssh/new",
        settingsLabel: "Open GitHub SSH settings",
        steps: [
          "Click Copy public key in Gitkey (starts with ssh-ed25519 or ssh-rsa).",
          "Open GitHub → Settings → SSH and GPG keys → New SSH key.",
          "Choose a title (e.g. your laptop name or gitkey-personal).",
          "Paste the public key into the Key field.",
          "Click Add SSH key.",
          "Back in Gitkey, create a Profile with an SSH alias (e.g. github-personal), then test the connection on the Tests page.",
        ],
      };
    case "gitlab":
      return {
        title: "Add this key to GitLab",
        warning: PUBLIC_KEY_WARNING,
        settingsUrl: "https://gitlab.com/-/user_settings/ssh_keys",
        settingsLabel: "Open GitLab SSH keys",
        steps: [
          "Click Copy public key in Gitkey (starts with ssh-ed25519 or ssh-rsa).",
          "Open GitLab → Preferences → SSH Keys (or User Settings → SSH Keys on self-hosted).",
          "Paste the public key into the Key field.",
          "Give it a title (e.g. your laptop name or gitlab-work).",
          "Optional: set an expiration date, or leave blank for no expiry.",
          "Click Add key.",
          "Back in Gitkey, create a Profile with an SSH alias (e.g. gitlab-personal), then test the connection on the Tests page.",
        ],
      };
    case "bitbucket":
      return {
        title: "Add this key to Bitbucket",
        warning: PUBLIC_KEY_WARNING,
        settingsUrl: "https://bitbucket.org/account/settings/ssh-keys/",
        settingsLabel: "Open Bitbucket SSH keys",
        steps: [
          "Click Copy public key in Gitkey.",
          "Open Bitbucket → Personal settings → SSH keys → Add key.",
          "Give the key a label (e.g. gitkey-personal).",
          "Paste the public key and save.",
          "Back in Gitkey, create a Profile with an SSH alias (e.g. bitbucket-personal), then test the connection.",
        ],
      };
    default:
      return {
        title: `Add this key to ${host}`,
        warning: PUBLIC_KEY_WARNING,
        steps: [
          "Copy the public key from Gitkey.",
          "Add it to the server's ~/.ssh/authorized_keys for your user.",
          "Never share the private key.",
          "In Gitkey, create a Profile with a host alias that points at your server.",
        ],
      };
  }
}
