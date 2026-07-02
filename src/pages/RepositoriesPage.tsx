import { useEffect, useState } from "react";
import { FolderGit2, FolderOpen } from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";
import { toast } from "sonner";
import { getAliasExample } from "@/lib/providers";
import { api } from "@/lib/api";
import type { GitRepository, IdentityProfile } from "@/types";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input, Label, Select } from "@/components/ui/input";
import { Badge, CommandPreview, EmptyState, InfoCallout, PageHeader } from "@/components/ui/common";

export function RepositoriesPage() {
  const [repoPath, setRepoPath] = useState("");
  const [repo, setRepo] = useState<GitRepository | null>(null);
  const [profiles, setProfiles] = useState<IdentityProfile[]>([]);
  const [hosts, setHosts] = useState<string[]>([]);
  const [selectedRemote, setSelectedRemote] = useState("origin");
  const [selectedAlias, setSelectedAlias] = useState("");
  const [previewCommands, setPreviewCommands] = useState<string[]>([]);
  const [previewOpen, setPreviewOpen] = useState(false);
  const [selectedProfileId, setSelectedProfileId] = useState("");

  useEffect(() => {
    void api.listProfiles().then(setProfiles);
    void api.listSshHosts().then((h) => setHosts(h.map((x) => x.alias)));
  }, []);

  async function pickFolder() {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === "string") {
      setRepoPath(selected);
      await inspect(selected);
    }
  }

  async function inspect(path: string) {
    try {
      const data = await api.inspectGitRepo(path);
      setRepo(data);
      setSelectedRemote(data.remotes[0]?.name ?? "origin");
      if (data.detected_profile_id) setSelectedProfileId(data.detected_profile_id);
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function previewRemoteChange() {
    if (!repo) return;
    try {
      const preview = await api.previewRemoteChange(repo.path, selectedRemote, selectedAlias);
      setPreviewCommands(preview.commands);
      setPreviewOpen(true);
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function applyRemoteChange() {
    if (!repo) return;
    try {
      const updated = await api.applyRemoteChange({
        repo_path: repo.path,
        remote_name: selectedRemote,
        host_alias: selectedAlias,
        confirm: true,
      });
      setRepo(updated);
      setPreviewOpen(false);
      toast.success("Remote updated");
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function previewProfileApply() {
    if (!repo || !selectedProfileId) return;
    try {
      const commands = await api.previewProfileApply(
        selectedProfileId,
        repo.path,
        selectedRemote,
        false,
      );
      setPreviewCommands(commands);
      setPreviewOpen(true);
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function applyProfile() {
    if (!repo || !selectedProfileId) return;
    try {
      const updated = await api.applyProfileToRepo({
        repo_path: repo.path,
        profile_id: selectedProfileId,
        remote_name: selectedRemote,
        set_global_git_config: false,
        confirm: true,
      });
      setRepo(updated);
      setPreviewOpen(false);
      toast.success("Profile applied to repository");
    } catch (e) {
      toast.error(String(e));
    }
  }

  return (
    <div>
      <PageHeader
        icon={FolderGit2}
        title="Git Repositories"
        description="Connect a local project folder to the right Git identity. Gitkey can update your remote URL and local git config for you."
        action={
          <Button onClick={() => void pickFolder()}>
            <FolderOpen className="h-4 w-4" />
            Select repository
          </Button>
        }
      />

      <div className="mb-4">
        <InfoCallout variant="info" title="Remote URL tip">
          If your remote uses a hostname like <code>git@github.com:...</code> or{" "}
          <code>git@gitlab.com:...</code>, you can switch it to a profile alias like{" "}
          <code>git@{getAliasExample("github")}:...</code> so Git uses the right key for that project.
        </InfoCallout>
      </div>

      <div className="mb-4 flex gap-2">
        <Input
          placeholder="C:\path\to\repo"
          value={repoPath}
          onChange={(e) => setRepoPath(e.target.value)}
        />
        <Button variant="outline" onClick={() => void inspect(repoPath)} disabled={!repoPath}>
          Inspect
        </Button>
      </div>

      {!repo ? (
        <EmptyState
          title="No repository selected"
          description="Choose a local Git folder to inspect remotes and apply a profile."
        />
      ) : (
        <>
          <Card className="mb-6">
            <CardHeader>
              <CardTitle>{repo.path}</CardTitle>
            </CardHeader>
            <CardContent className="space-y-2 text-sm">
              <div>user.name: {repo.local_user_name ?? "—"}</div>
              <div>user.email: {repo.local_user_email ?? "—"}</div>
              {repo.detected_profile_id ? (
                <Badge variant="success">Detected profile linked</Badge>
              ) : null}
            </CardContent>
          </Card>

          <div className="grid gap-4">
            {repo.remotes.map((remote) => (
              <Card key={remote.name}>
                <CardHeader>
                  <CardTitle>{remote.name}</CardTitle>
                  <p className="text-sm text-[var(--color-muted-foreground)]">{remote.url}</p>
                </CardHeader>
                <CardContent className="text-sm">
                  <div>Protocol: {remote.protocol}</div>
                  <div>Provider: {remote.detected_provider}</div>
                  <div>Host alias: {remote.detected_host_alias ?? "—"}</div>
                </CardContent>
              </Card>
            ))}
          </div>

          <Card className="mt-6">
            <CardHeader>
              <CardTitle>Switch remote to Host alias</CardTitle>
            </CardHeader>
            <CardContent className="space-y-3">
              <div>
                <Label>Remote</Label>
                <Select value={selectedRemote} onChange={(e) => setSelectedRemote(e.target.value)}>
                  {repo.remotes.map((r) => (
                    <option key={r.name} value={r.name}>
                      {r.name}
                    </option>
                  ))}
                </Select>
              </div>
              <div>
                <Label>Git identity alias</Label>
                <Select value={selectedAlias} onChange={(e) => setSelectedAlias(e.target.value)}>
                  <option value="">Select alias</option>
                  {hosts.map((h) => (
                    <option key={h} value={h}>
                      {h}
                    </option>
                  ))}
                </Select>
              </div>
              <Button disabled={!selectedAlias} onClick={() => void previewRemoteChange()}>
                Preview remote change
              </Button>
            </CardContent>
          </Card>

          <Card className="mt-6">
            <CardHeader>
              <CardTitle>Apply profile to repository</CardTitle>
            </CardHeader>
            <CardContent className="space-y-3">
              <div>
                <Label>Profile</Label>
                <Select value={selectedProfileId} onChange={(e) => setSelectedProfileId(e.target.value)}>
                  <option value="">Select profile</option>
                  {profiles.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.display_name} ({p.ssh_host_alias})
                    </option>
                  ))}
                </Select>
              </div>
              <Button disabled={!selectedProfileId} onClick={() => void previewProfileApply()}>
                Preview profile apply
              </Button>
            </CardContent>
          </Card>
        </>
      )}

      <Dialog open={previewOpen} onOpenChange={setPreviewOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Command preview</DialogTitle>
            <DialogDescription>These commands will run after you confirm.</DialogDescription>
          </DialogHeader>
          <CommandPreview commands={previewCommands} />
          <div className="flex gap-2">
            <Button
              onClick={() =>
                selectedProfileId ? void applyProfile() : void applyRemoteChange()
              }
            >
              Confirm and run
            </Button>
            <Button variant="outline" onClick={() => setPreviewOpen(false)}>
              Cancel
            </Button>
          </div>
        </DialogContent>
      </Dialog>
    </div>
  );
}
