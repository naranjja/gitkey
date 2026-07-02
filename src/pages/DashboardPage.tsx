import { useCallback, useEffect, useState } from "react";
import { Link } from "react-router-dom";
import {
  CheckCircle2,
  Copy,
  GitBranch,
  KeyRound,
  PartyPopper,
  RefreshCw,
  Shield,
  Terminal,
  Upload,
  UserRound,
} from "lucide-react";
import { toast } from "sonner";
import { api } from "@/lib/api";
import type { GitProvider } from "@/lib/providerInstructions";
import {
  getAliasExample,
  getLabelExample,
  getProviderLabel,
  getRemoteExample,
} from "@/lib/providers";
import { copyToClipboard } from "@/lib/utils";
import type { CreateKeyRequest, KeyAlgorithm, SetupStatus, SshKey } from "@/types";
import { ProviderKeyInstructions } from "@/components/keys/ProviderKeyInstructions";
import { ProviderPicker } from "@/components/setup/ProviderPicker";
import { SetupStepCard } from "@/components/setup/SetupStepCard";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Input, Select } from "@/components/ui/input";
import { FormField, InfoCallout, PageHeader } from "@/components/ui/common";

export function DashboardPage() {
  const [status, setStatus] = useState<SetupStatus | null>(null);
  const [keys, setKeys] = useState<SshKey[]>([]);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);

  const [setupProvider, setSetupProvider] = useState<GitProvider>("github");
  const [keyLabel, setKeyLabel] = useState("github-personal");
  const [keyFilename, setKeyFilename] = useState("id_ed25519_gitkey");
  const [keyComment, setKeyComment] = useState("");

  const [profileName, setProfileName] = useState("Personal");
  const [profileEmail, setProfileEmail] = useState("");
  const [selectedKeyId, setSelectedKeyId] = useState("");

  const hostLabel = getProviderLabel(setupProvider);
  const aliasExample = getAliasExample(setupProvider);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const [setup, keySummary] = await Promise.all([
        api.getSetupStatus(),
        api.listSshKeys(),
      ]);
      setStatus(setup);
      const privateKeys = keySummary.keys.filter((k) => k.file_type === "private_key");
      setKeys(privateKeys);
      if (!selectedKeyId && privateKeys[0]) {
        setSelectedKeyId(privateKeys[0].id);
      }
    } catch (e) {
      toast.error(String(e));
    } finally {
      setLoading(false);
    }
  }, [selectedKeyId]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  async function suggestFilename(label: string) {
    if (!label.trim()) return;
    try {
      setKeyFilename(await api.suggestSshKeyFilename(label));
    } catch {
      /* ignore */
    }
  }

  function handleProviderChange(provider: GitProvider) {
    setSetupProvider(provider);
    const label = getAliasExample(provider);
    setKeyLabel(label);
    void suggestFilename(label);
  }

  async function runStep(action: () => Promise<void>) {
    setBusy(true);
    try {
      await action();
      await refresh();
    } finally {
      setBusy(false);
    }
  }

  async function createKey() {
    const request: CreateKeyRequest = {
      label: keyLabel,
      filename: keyFilename,
      comment: keyComment || keyLabel,
      passphrase: null,
      algorithm: "ed25519" as KeyAlgorithm,
      confirm_overwrite: false,
      target_service: setupProvider,
    };
    try {
      await api.createSshKey(request);
      toast.success("SSH key created");
      await refresh();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function createProfile() {
    try {
      const alias = await api.suggestProfileAlias(setupProvider, "personal", profileName);
      await api.createProfile({
        display_name: profileName,
        provider: setupProvider,
        identity_type: "personal",
        ssh_key_id: selectedKeyId || keys[0]?.id || null,
        ssh_host_alias: alias,
        git_user_name: profileName,
        git_user_email: profileEmail || null,
        confirm_duplicate_alias: false,
      });
      toast.success("Profile created");
      await refresh();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function loadAndTest() {
    const profileId = status?.primary_profile_id;
    if (!profileId) return;
    try {
      await api.loadProfileKey(profileId);
      toast.success("Key loaded into agent");
      const result = await api.runProfileSshTest(profileId, false);
      if (result.status === "success") toast.success(`${hostLabel} connection test passed`);
      else toast.error(result.summary);
      await refresh();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function copyPrimaryPublicKey() {
    const key =
      keys.find((k) =>
        status?.primary_key_filename
          ? k.filename === status.primary_key_filename
          : k.id === selectedKeyId,
      ) ?? keys[0];
    const path = key?.public_key_path;
    if (!path) {
      toast.error("No public key found");
      return;
    }
    const data = await api.getPublicKey(path);
    await copyToClipboard(data.content);
    toast.success("Public key copied");
  }

  if (!status && loading) {
    return <p className="text-sm text-[var(--color-muted-foreground)]">Loading setup...</p>;
  }

  if (!status) return null;

  const progress = Math.round((status.steps_complete / status.steps_total) * 100);
  const remoteExample = getRemoteExample(
    setupProvider,
    status.primary_profile_alias ?? aliasExample,
  );

  return (
    <div className="mx-auto max-w-3xl">
      <PageHeader
        icon={PartyPopper}
        title="Get started"
        description="New to SSH keys? Follow these six steps in order. Works with GitHub, GitLab, Bitbucket, and other Git hosts."
        action={
          <Button variant="outline" onClick={() => void refresh()} disabled={loading || busy}>
            <RefreshCw className="h-4 w-4" />
            Refresh
          </Button>
        }
      />

      <div className="mb-6 space-y-4">
        <FormField
          label="Git host"
          hint="Pick where you push code. Steps below will show instructions for this host."
        >
          <ProviderPicker value={setupProvider} onChange={handleProviderChange} disabled={busy} />
        </FormField>
        <InfoCallout variant="tip" title="What is this setup?">
          Gitkey helps your computer prove who you are to {hostLabel}. You create a key pair
          (private + public), add the public key to your Git host, then tell Git which key to use.
        </InfoCallout>
      </div>

      {status.ready_for_git_push ? (
        <Card className="mb-6 border-emerald-200 bg-emerald-50">
          <CardContent className="flex items-center gap-3 p-5 text-emerald-900">
            <CheckCircle2 className="h-6 w-6 shrink-0 text-emerald-600" />
            <div>
              <p className="font-semibold">You&apos;re ready to push!</p>
              <p className="mt-1 text-sm leading-relaxed">
                Open your project folder in a terminal and run{" "}
                <code>git push -u origin main</code>. Your remote can look like{" "}
                <code>{remoteExample}</code>.
              </p>
            </div>
          </CardContent>
        </Card>
      ) : (
        <div className="mb-6 rounded-[var(--radius-lg)] border border-[var(--color-border)] bg-white p-4">
          <div className="mb-2 flex justify-between text-sm font-medium">
            <span>Setup progress</span>
            <span className="text-[var(--color-primary)]">
              {status.steps_complete} / {status.steps_total}
            </span>
          </div>
          <div className="h-2.5 overflow-hidden rounded-full bg-[var(--color-muted)]">
            <div
              className="h-full rounded-full bg-gradient-to-r from-indigo-500 to-violet-500 transition-all"
              style={{ width: `${progress}%` }}
            />
          </div>
        </div>
      )}

      <div className="space-y-4">
        <SetupStepCard
          step={1}
          icon={Shield}
          tone="blue"
          title="Start the SSH agent"
          description="The SSH agent is a small background service that holds your private key safely while you work."
          done={status.agent_running}
          active={!status.agent_running}
        >
          <InfoCallout variant="info" title="Why this matters">
            Without the agent running, Git cannot use your key — even if everything else is set up
            correctly.
          </InfoCallout>
          <Button
            className="mt-3"
            disabled={busy || status.agent_running}
            onClick={() =>
              void runStep(async () => {
                await api.agentStartWindows();
                toast.success("SSH agent started");
              })
            }
          >
            <Shield className="h-4 w-4" />
            {status.agent_running ? "Agent running" : "Start SSH agent"}
          </Button>
        </SetupStepCard>

        <SetupStepCard
          step={2}
          icon={KeyRound}
          tone="violet"
          title="Create an SSH key"
          description="This generates two files in your ~/.ssh folder: a private key (secret) and a public key (safe to share)."
          done={status.has_ssh_key}
          active={status.agent_running && !status.has_ssh_key}
        >
          <div className="space-y-3">
            <FormField
              label="Label"
              hint={`A friendly name you'll see in Gitkey — e.g. “${getLabelExample(setupProvider)}”.`}
            >
              <Input
                value={keyLabel}
                onChange={(e) => {
                  setKeyLabel(e.target.value);
                  void suggestFilename(e.target.value);
                }}
                placeholder={aliasExample}
              />
            </FormField>
            <FormField
              label="Filename"
              hint="The actual file name saved to ~/.ssh. You rarely need to change this."
            >
              <Input value={keyFilename} onChange={(e) => setKeyFilename(e.target.value)} />
            </FormField>
            <FormField
              label="Email"
              hint={`Usually your ${hostLabel} email. It's stored as a comment inside the key file.`}
            >
              <Input
                value={keyComment}
                onChange={(e) => setKeyComment(e.target.value)}
                placeholder="you@example.com"
              />
            </FormField>
            <Button disabled={busy} onClick={() => void createKey()}>
              <KeyRound className="h-4 w-4" />
              Create key pair
            </Button>
          </div>
        </SetupStepCard>

        <SetupStepCard
          step={3}
          icon={Upload}
          tone="emerald"
          title={`Add public key to ${hostLabel}`}
          description={`Copy your public key and paste it into ${hostLabel}'s SSH settings. Never upload the private key.`}
          done={status.github_key_added}
          active={status.has_ssh_key && !status.github_key_added}
        >
          <div className="space-y-3">
            <Button variant="outline" disabled={!status.has_ssh_key} onClick={() => void copyPrimaryPublicKey()}>
              <Copy className="h-4 w-4" />
              Copy public key
            </Button>
            <ProviderKeyInstructions provider={setupProvider} compact />
            <Button
              disabled={busy}
              onClick={() =>
                void runStep(async () => {
                  await api.markGithubKeyAdded(true);
                  toast.success(`Marked as added to ${hostLabel}`);
                })
              }
            >
              I&apos;ve added it to {hostLabel}
            </Button>
          </div>
        </SetupStepCard>

        <SetupStepCard
          step={4}
          icon={UserRound}
          tone="indigo"
          title="Create a Git identity profile"
          description={`A profile links your key to a short name like ${aliasExample} so SSH knows which key to use.`}
          done={status.has_profile}
          active={status.github_key_added && !status.has_profile}
        >
          <div className="space-y-3">
            <FormField label="Profile name" hint="How you'll recognize this identity — e.g. Personal or Work.">
              <Input value={profileName} onChange={(e) => setProfileName(e.target.value)} />
            </FormField>
            <FormField
              label="Git email"
              hint={`Shown in your commits. Use the same email as your ${hostLabel} account if possible.`}
            >
              <Input
                value={profileEmail}
                onChange={(e) => setProfileEmail(e.target.value)}
                placeholder="you@example.com"
              />
            </FormField>
            {keys.length > 1 ? (
              <FormField label="SSH key" hint="Which key should this profile use?">
                <Select value={selectedKeyId} onChange={(e) => setSelectedKeyId(e.target.value)}>
                  {keys.map((k) => (
                    <option key={k.id} value={k.id}>
                      {k.label}
                    </option>
                  ))}
                </Select>
              </FormField>
            ) : null}
            <Button disabled={busy || !status.has_ssh_key} onClick={() => void createProfile()}>
              <UserRound className="h-4 w-4" />
              Create profile
            </Button>
          </div>
        </SetupStepCard>

        <SetupStepCard
          step={5}
          icon={Terminal}
          tone="amber"
          title={`Load key and test ${hostLabel}`}
          description={`Load your private key into the agent, then check that ${hostLabel} recognizes you.`}
          done={status.profile_key_loaded && status.profile_test_passed}
          active={status.has_profile && !(status.profile_key_loaded && status.profile_test_passed)}
        >
          <InfoCallout variant="info">
            This loads your key into the SSH agent and runs a quick connection test to {hostLabel}.
            If it passes, your key is working.
          </InfoCallout>
          <Button className="mt-3" disabled={busy || !status.has_profile} onClick={() => void loadAndTest()}>
            <Terminal className="h-4 w-4" />
            Load key and test connection
          </Button>
          {status.primary_profile_alias ? (
            <p className="mt-2 text-xs text-[var(--color-muted-foreground)]">
              Tests connection as <code>git@{status.primary_profile_alias}</code>
            </p>
          ) : null}
        </SetupStepCard>

        <SetupStepCard
          step={6}
          icon={GitBranch}
          tone="rose"
          title="Make Git use your SSH agent"
          description="On Windows, Git ships with its own SSH that doesn't talk to the agent. This one-click fix aligns them."
          done={status.git_ssh_configured}
          active={status.profile_test_passed && !status.git_ssh_configured}
        >
          <div className="space-y-3 text-sm">
            {status.current_ssh_command ? (
              <p>
                Current: <code>{status.current_ssh_command}</code>
              </p>
            ) : (
              <p>Git is not yet configured to use Windows OpenSSH.</p>
            )}
            {status.recommended_ssh_command ? (
              <p>
                Recommended: <code>{status.recommended_ssh_command}</code>
              </p>
            ) : null}
            <Button
              disabled={busy || status.git_ssh_configured}
              onClick={() =>
                void runStep(async () => {
                  await api.fixGitSsh();
                  toast.success("Git SSH configured");
                })
              }
            >
              <GitBranch className="h-4 w-4" />
              Fix Git SSH for Windows
            </Button>
            <p className="text-[var(--color-muted-foreground)]">
              Then try <code>git push -u origin main</code> in your repo. Need to change the remote
              URL? Use{" "}
              <Link className="font-medium text-[var(--color-primary)] underline" to="/repos">
                Git Repositories
              </Link>
              .
            </p>
          </div>
        </SetupStepCard>
      </div>

      <p className="mt-8 text-center text-xs text-[var(--color-muted-foreground)]">
        Advanced tools:{" "}
        <Link className="underline hover:text-[var(--color-primary)]" to="/keys">Keys</Link>
        {" · "}
        <Link className="underline hover:text-[var(--color-primary)]" to="/agent">Agent</Link>
        {" · "}
        <Link className="underline hover:text-[var(--color-primary)]" to="/profiles">Profiles</Link>
        {" · "}
        <Link className="underline hover:text-[var(--color-primary)]" to="/settings">Settings</Link>
      </p>
    </div>
  );
}
