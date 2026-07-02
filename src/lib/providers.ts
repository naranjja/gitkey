import type { GitProvider } from "@/lib/providerInstructions";

export const SETUP_PROVIDERS: GitProvider[] = ["github", "gitlab", "bitbucket"];

export function getProviderLabel(provider: GitProvider): string {
  switch (provider) {
    case "github":
      return "GitHub";
    case "gitlab":
      return "GitLab";
    case "bitbucket":
      return "Bitbucket";
    default:
      return "your Git host";
  }
}

export function getProviderHostname(provider: GitProvider): string {
  switch (provider) {
    case "github":
      return "github.com";
    case "gitlab":
      return "gitlab.com";
    case "bitbucket":
      return "bitbucket.org";
    default:
      return "your-server.com";
  }
}

export function getAliasExample(provider: GitProvider, identity = "personal"): string {
  if (provider === "custom") return "my-server-personal";
  return `${provider}-${identity}`;
}

export function getLabelExample(provider: GitProvider): string {
  return getAliasExample(provider);
}

export function getRemoteExample(provider: GitProvider, alias?: string): string {
  const hostAlias = alias ?? getAliasExample(provider);
  return `git@${hostAlias}:user/repo.git`;
}
