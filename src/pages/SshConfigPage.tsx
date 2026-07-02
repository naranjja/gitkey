import { useEffect, useState } from "react";
import { Plus, RefreshCw, RotateCcw, Server } from "lucide-react";
import { toast } from "sonner";
import { api } from "@/lib/api";
import type { SshConfigBackup, SshHostEntry, UpsertHostRequest } from "@/types";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input, Label } from "@/components/ui/input";
import { Badge, EmptyState, PageHeader } from "@/components/ui/common";

const templates: Record<string, Partial<UpsertHostRequest>> = {
  github: { hostname: "github.com", user: "git" },
  gitlab: { hostname: "gitlab.com", user: "git" },
  bitbucket: { hostname: "bitbucket.org", user: "git" },
};

export function SshConfigPage() {
  const [hosts, setHosts] = useState<SshHostEntry[]>([]);
  const [backups, setBackups] = useState<SshConfigBackup[]>([]);
  const [loading, setLoading] = useState(true);
  const [dialogOpen, setDialogOpen] = useState(false);
  const [form, setForm] = useState<UpsertHostRequest>({
    alias: "",
    hostname: "github.com",
    user: "git",
    identity_file: "~/.ssh/id_ed25519",
    identities_only: true,
    port: null,
    add_keys_to_agent: true,
    use_keychain: true,
    profile_id: null,
    confirm_unmanaged_overwrite: false,
  });

  async function load() {
    setLoading(true);
    try {
      const [hostList, backupList] = await Promise.all([
        api.listSshHosts(),
        api.listConfigBackups(),
      ]);
      setHosts(hostList);
      setBackups(backupList);
    } catch (e) {
      toast.error(String(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void load();
  }, []);

  async function saveHost() {
    try {
      const updated = await api.upsertSshHost(form);
      setHosts(updated);
      setDialogOpen(false);
      toast.success("SSH config updated (backup created)");
      setBackups(await api.listConfigBackups());
    } catch (e) {
      const msg = String(e);
      if (msg.includes("not managed")) {
        setForm((f) => ({ ...f, confirm_unmanaged_overwrite: true }));
      }
      toast.error(msg);
    }
  }

  async function restore(filename: string) {
    if (!confirm(`Restore backup ${filename}? Current config will be backed up first.`)) return;
    try {
      setHosts(await api.restoreConfigBackup(filename));
      toast.success("Config restored");
      await load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  function applyTemplate(name: keyof typeof templates) {
    const t = templates[name];
    setForm((f) => ({
      ...f,
      hostname: t.hostname ?? f.hostname,
      user: t.user ?? f.user,
      alias: f.alias || `${name}-personal`,
    }));
    setDialogOpen(true);
  }

  return (
    <div>
      <PageHeader
        icon={Server}
        title="SSH Config"
        description="Advanced: view and edit host aliases in ~/.ssh/config. Profiles usually manage this for you automatically."
        action={
          <div className="flex gap-2">
            <Button variant="outline" onClick={() => void load()} disabled={loading}>
              <RefreshCw className="h-4 w-4" />
              Refresh
            </Button>
            <Button onClick={() => setDialogOpen(true)}>
              <Plus className="h-4 w-4" />
              Add host alias
            </Button>
          </div>
        }
      />

      <div className="mb-4 flex flex-wrap gap-2">
        <Button size="sm" variant="outline" onClick={() => applyTemplate("github")}>
          GitHub template
        </Button>
        <Button size="sm" variant="outline" onClick={() => applyTemplate("gitlab")}>
          GitLab template
        </Button>
        <Button size="sm" variant="outline" onClick={() => applyTemplate("bitbucket")}>
          Bitbucket template
        </Button>
      </div>

      {hosts.length === 0 && !loading ? (
        <EmptyState
          title="No Host entries"
          description="Create a Git identity alias (e.g. gitlab-personal or github-work) that points to the right key."
          action={<Button onClick={() => setDialogOpen(true)}>Add host alias</Button>}
        />
      ) : (
        <div className="grid gap-4">
          {hosts.map((host) => (
            <Card key={`${host.alias}-${host.profile_id ?? "manual"}`}>
              <CardHeader className="flex-row items-start justify-between space-y-0">
                <div>
                  <CardTitle>{host.alias}</CardTitle>
                  <p className="text-sm text-[var(--color-muted-foreground)]">
                    {host.hostname} · {host.identity_file}
                  </p>
                </div>
                {host.is_managed ? <Badge variant="success">Managed by Gitkey</Badge> : <Badge>Manual</Badge>}
              </CardHeader>
              <CardContent>
                <pre className="overflow-auto rounded-lg bg-zinc-950 p-4 text-xs text-zinc-100">
                  {host.raw_block}
                </pre>
              </CardContent>
            </Card>
          ))}
        </div>
      )}

      {backups.length > 0 ? (
        <Card className="mt-6">
          <CardHeader>
            <CardTitle>Backups</CardTitle>
          </CardHeader>
          <CardContent className="space-y-2">
            {backups.map((b) => (
              <div key={b.filename} className="flex items-center justify-between rounded-lg border p-3 text-sm">
                <div>
                  <div>{b.filename}</div>
                  <div className="text-[var(--color-muted-foreground)]">{b.created_at}</div>
                </div>
                <Button size="sm" variant="outline" onClick={() => void restore(b.filename)}>
                  <RotateCcw className="h-4 w-4" />
                  Restore
                </Button>
              </div>
            ))}
          </CardContent>
        </Card>
      ) : null}

      <Dialog open={dialogOpen} onOpenChange={setDialogOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Git identity alias</DialogTitle>
            <DialogDescription>
              Example: gitlab-personal → gitlab.com with a specific IdentityFile.
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-3">
            {(["alias", "hostname", "user", "identity_file"] as const).map((field) => (
              <div key={field}>
                <Label>{field}</Label>
                <Input
                  value={(form[field] as string) ?? ""}
                  onChange={(e) => setForm({ ...form, [field]: e.target.value })}
                />
              </div>
            ))}
            {form.confirm_unmanaged_overwrite ? (
              <p className="text-sm text-amber-700">This will overwrite an existing unmanaged Host entry.</p>
            ) : null}
            <Button className="w-full" onClick={() => void saveHost()}>
              Save Host entry
            </Button>
          </div>
        </DialogContent>
      </Dialog>
    </div>
  );
}
