import { useEffect, useState } from "react";
import { Copy, Link2, Play, Plus, RefreshCw, Trash2, UserRound } from "lucide-react";
import { toast } from "sonner";
import { api } from "@/lib/api";
import { copyToClipboard, formatSshKeyLabel } from "@/lib/utils";
import type {
  CreateProfileRequest,
  IdentityProfile,
  IdentityType,
  ProfileProvider,
  SshKey,
} from "@/types";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input, Select } from "@/components/ui/input";
import { Badge, EmptyState, FormField, InfoCallout, PageHeader } from "@/components/ui/common";

export function ProfilesPage() {
  const [profiles, setProfiles] = useState<IdentityProfile[]>([]);
  const [keys, setKeys] = useState<SshKey[]>([]);
  const [loading, setLoading] = useState(true);
  const [wizardOpen, setWizardOpen] = useState(false);
  const [form, setForm] = useState<CreateProfileRequest>({
    display_name: "",
    description: "",
    provider: "github",
    identity_type: "personal",
    ssh_key_id: null,
    ssh_host_alias: null,
    hostname: null,
    git_user_name: "",
    git_user_email: "",
    default_namespace: null,
    color: "#3b82f6",
    confirm_duplicate_alias: false,
  });

  async function load() {
    setLoading(true);
    try {
      const [profileList, keySummary] = await Promise.all([
        api.listProfiles(),
        api.listSshKeys(),
      ]);
      setProfiles(profileList);
      setKeys(keySummary.keys.filter((k) => k.file_type === "private_key"));
    } catch (e) {
      toast.error(String(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void load();
  }, []);

  async function suggestAlias() {
    if (!form.display_name) return;
    try {
      const alias = await api.suggestProfileAlias(
        form.provider,
        form.identity_type,
        form.display_name,
      );
      setForm((f) => ({ ...f, ssh_host_alias: alias }));
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function createProfile() {
    try {
      await api.createProfile(form);
      toast.success("Profile created");
      setWizardOpen(false);
      await load();
    } catch (e) {
      const msg = String(e);
      if (msg.includes("alias already exists")) {
        setForm((f) => ({ ...f, confirm_duplicate_alias: true }));
      }
      toast.error(msg);
    }
  }

  async function testProfile(id: string) {
    try {
      const result = await api.runProfileSshTest(id, false);
      if (result.status === "success") toast.success(result.summary);
      else toast.error(result.summary);
      await load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function loadKey(id: string) {
    try {
      toast.success(await api.loadProfileKey(id));
      await load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function unloadKey(id: string) {
    try {
      toast.success(await api.unloadProfileKey(id));
      await load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function copyProfilePublicKey(keyId?: string | null) {
    const key = keys.find((k) => k.id === keyId);
    if (!key?.public_key_path) return;
    try {
      const data = await api.getPublicKey(key.public_key_path);
      await copyToClipboard(data.content);
      toast.success("Public key copied");
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function deleteProfile(id: string) {
    if (!confirm("Delete this profile? SSH keys are kept by default.")) return;
    try {
      await api.deleteProfile({
        id,
        remove_ssh_config_alias: true,
        unload_key_from_agent: false,
        delete_ssh_key_files: false,
        confirm_delete_key_files: false,
      });
      toast.success("Profile deleted");
      await load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  return (
    <div>
      <PageHeader
        icon={UserRound}
        title="Profiles"
        description="A profile bundles your SSH key, a short host alias (like gitlab-personal), and optional Git name/email into one identity."
        action={
          <div className="flex gap-2">
            <Button variant="outline" onClick={() => void load()} disabled={loading}>
              <RefreshCw className="h-4 w-4" />
              Refresh
            </Button>
            <Button onClick={() => setWizardOpen(true)}>
              <Plus className="h-4 w-4" />
              Create profile
            </Button>
          </div>
        }
      />

      <div className="mb-6">
        <InfoCallout variant="info" title="What is a host alias?">
          Instead of connecting directly to <code>github.com</code> or <code>gitlab.com</code>, you use
          a short alias like <code>github-personal</code> or <code>gitlab-work</code> in your remote
          URL. SSH config tells Git which key belongs to which alias.
        </InfoCallout>
      </div>

      {profiles.length === 0 && !loading ? (
        <EmptyState
          icon={UserRound}
          title="No profiles yet"
          description="Create a profile for Personal, Work, or a client account. Each profile can use a different SSH key."
          action={<Button onClick={() => setWizardOpen(true)}><Plus className="h-4 w-4" />Create profile</Button>}
        />
      ) : (
        <div className="grid gap-4 xl:grid-cols-2">
          {profiles.map((profile) => {
            const linkedKey = keys.find((k) => k.id === profile.ssh_key_id);
            return (
              <Card key={profile.id}>
                <CardHeader className="flex-row items-start justify-between space-y-0">
                  <div>
                    <CardTitle>{profile.display_name}</CardTitle>
                    <p className="text-sm text-[var(--color-muted-foreground)]">
                      {profile.provider} · {profile.ssh_host_alias}
                    </p>
                  </div>
                  <div className="flex flex-wrap gap-2">
                    {profile.is_default ? <Badge variant="success">Default</Badge> : null}
                    <Badge variant={profile.last_test_status === "success" ? "success" : "muted"}>
                      {profile.last_test_status}
                    </Badge>
                  </div>
                </CardHeader>
                <CardContent className="space-y-3 text-sm">
                  <div>Hostname: {profile.hostname}</div>
                  <div>Git email: {profile.git_user_email ?? "—"}</div>
                  <div>
                    Linked key:{" "}
                    {linkedKey ? formatSshKeyLabel(linkedKey) : "—"}
                  </div>
                  <div>Fingerprint: {linkedKey?.fingerprint_sha256 ?? "—"}</div>
                  <div>Repos linked: {profile.linked_repository_paths.length}</div>
                  <div className="flex flex-wrap gap-2">
                    <Button size="sm" onClick={() => void loadKey(profile.id)}>
                      Load key
                    </Button>
                    <Button size="sm" variant="outline" onClick={() => void unloadKey(profile.id)}>
                      Unload key
                    </Button>
                    <Button size="sm" variant="outline" onClick={() => void copyProfilePublicKey(profile.ssh_key_id)}>
                      <Copy className="h-4 w-4" />
                      Copy public key
                    </Button>
                    <Button size="sm" variant="outline" onClick={() => void testProfile(profile.id)}>
                      <Play className="h-4 w-4" />
                      Test
                    </Button>
                    <Button size="sm" variant="destructive" onClick={() => void deleteProfile(profile.id)} title="Delete profile">
                      <Trash2 className="h-4 w-4" />
                    </Button>
                  </div>
                </CardContent>
              </Card>
            );
          })}
        </div>
      )}

      <Dialog open={wizardOpen} onOpenChange={setWizardOpen}>
        <DialogContent className="max-h-[90vh] overflow-y-auto">
          <DialogHeader>
            <DialogTitle>Create Git identity profile</DialogTitle>
            <DialogDescription>
              Link a key, generate a managed SSH config alias, and set Git identity fields.
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-3">
            <FormField label="Display name" hint="A name you'll recognize — e.g. Personal GitLab or Acme Work.">
              <Input
                value={form.display_name}
                onChange={(e) => setForm({ ...form, display_name: e.target.value })}
                onBlur={() => void suggestAlias()}
              />
            </FormField>
            <div className="grid grid-cols-2 gap-3">
              <FormField label="Provider">
                <Select
                  value={form.provider}
                  onChange={(e) =>
                    setForm({ ...form, provider: e.target.value as ProfileProvider })
                  }
                >
                  <option value="github">GitHub</option>
                  <option value="gitlab">GitLab</option>
                  <option value="bitbucket">Bitbucket</option>
                  <option value="custom">Custom</option>
                </Select>
              </FormField>
              <FormField label="Identity type">
                <Select
                  value={form.identity_type}
                  onChange={(e) =>
                    setForm({ ...form, identity_type: e.target.value as IdentityType })
                  }
                >
                  <option value="personal">Personal</option>
                  <option value="work">Work</option>
                  <option value="client">Client</option>
                  <option value="other">Other</option>
                </Select>
              </FormField>
            </div>
            <FormField label="SSH key" hint="Which private key should this identity use?">
              <Select
                value={form.ssh_key_id ?? ""}
                onChange={(e) => setForm({ ...form, ssh_key_id: e.target.value || null })}
              >
                <option value="">Select existing key</option>
                {keys.map((k) => (
                  <option key={k.id} value={k.id}>
                    {formatSshKeyLabel(k)}
                  </option>
                ))}
              </Select>
            </FormField>
            <FormField
              label="Git identity alias"
              hint="Short name used in SSH config and remote URLs — e.g. gitlab-personal or github-work."
            >
              <div className="flex gap-2">
                <Input
                  value={form.ssh_host_alias ?? ""}
                  onChange={(e) => setForm({ ...form, ssh_host_alias: e.target.value })}
                />
                <Button type="button" variant="outline" onClick={() => void suggestAlias()} title="Suggest alias">
                  <Link2 className="h-4 w-4" />
                </Button>
              </div>
            </FormField>
            <div className="grid grid-cols-2 gap-3">
              <FormField label="Git user.name" hint="Shown as the author on commits.">
                <Input
                  value={form.git_user_name ?? ""}
                  onChange={(e) => setForm({ ...form, git_user_name: e.target.value })}
                />
              </FormField>
              <FormField label="Git user.email" hint="Should match your Git provider email when possible.">
                <Input
                  value={form.git_user_email ?? ""}
                  onChange={(e) => setForm({ ...form, git_user_email: e.target.value })}
                />
              </FormField>
            </div>
            {form.confirm_duplicate_alias ? (
              <p className="text-sm text-amber-700">Duplicate alias confirmed.</p>
            ) : null}
            <Button className="w-full" onClick={() => void createProfile()}>
              Create profile
            </Button>
          </div>
        </DialogContent>
      </Dialog>
    </div>
  );
}
