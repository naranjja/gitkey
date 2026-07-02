export type GitProvider = "github" | "gitlab" | "bitbucket" | "custom";

export interface ProviderInstructions {
  title: string;
  warning: string;
  steps: string[];
  settingsUrl?: string;
  settingsLabel?: string;
}

export function getProviderInstructions(provider: GitProvider): ProviderInstructions {
  const warning =
    "Add your PUBLIC key only (.pub file). Never upload or paste your private key to GitHub or any website.";

  switch (provider) {
    case "github":
      return {
        title: "Add this key to GitHub",
        warning,
        settingsUrl: "https://github.com/settings/ssh/new",
        settingsLabel: "Open GitHub → New SSH key",
        steps: [
          "Click Copy public key in Gitkey (starts with ssh-ed25519 or ssh-rsa).",
          "Open GitHub → Settings → SSH and GPG keys → New SSH key.",
          "Choose a title (e.g. your laptop name or github_naranjja).",
          "Paste the public key into the Key field.",
          "Click Add SSH key.",
          "Optional: in Gitkey, create a Profile and SSH config alias (e.g. github-personal), then test with ssh -T git@github-personal on the Tests page.",
        ],
      };
    case "gitlab":
      return {
        title: "Add this key to GitLab",
        warning,
        settingsUrl: "https://gitlab.com/-/user_settings/ssh_keys",
        settingsLabel: "Open GitLab SSH keys",
        steps: [
          "Copy the public key from Gitkey.",
          "Open GitLab → Preferences → SSH Keys.",
          "Paste the key and give it a title.",
          "Click Add key.",
        ],
      };
    case "bitbucket":
      return {
        title: "Add this key to Bitbucket",
        warning,
        settingsUrl: "https://bitbucket.org/account/settings/ssh-keys/",
        settingsLabel: "Open Bitbucket SSH keys",
        steps: [
          "Copy the public key from Gitkey.",
          "Open Bitbucket → Personal settings → SSH keys → Add key.",
          "Paste the key and save.",
        ],
      };
    default:
      return {
        title: "Add this key to your server",
        warning,
        steps: [
          "Copy the public key from Gitkey.",
          "Add it to the server's ~/.ssh/authorized_keys for your user.",
          "Never share the private key.",
        ],
      };
  }
}
