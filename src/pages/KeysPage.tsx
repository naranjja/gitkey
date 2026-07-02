import { useEffect, useState } from "react";
import { Copy, Eye, Pencil, Plus, RefreshCw, Trash2 } from "lucide-react";
import { toast } from "sonner";
import { api } from "@/lib/api";
import { copyToClipboard } from "@/lib/utils";
import type { CreateKeyRequest, KeyAlgorithm, SshKey } from "@/types";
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
import { Badge, EmptyState, PageHeader } from "@/components/ui/common";

export function KeysPage() {
  const [keys, setKeys] = useState<SshKey[]>([]);
  const [sshDir, setSshDir] = useState("");
  const [warnings, setWarnings] = useState<string[]>([]);
  const [loading, setLoading] = useState(true);
  const [createOpen, setCreateOpen] = useState(false);
  const [editOpen, setEditOpen] = useState(false);
  const [editingKey, setEditingKey] = useState<SshKey | null>(null);
  const [editLabel, setEditLabel] = useState("");
  const [publicKeyPreview, setPublicKeyPreview] = useState<string | null>(null);
  const [filenameTouched, setFilenameTouched] = useState(false);

  const [form, setForm] = useState({
    label: "",
    filename: "id_ed25519_gitkey",
    comment: "",
    passphrase: "",
    confirmPassphrase: "",
    algorithm: "ed25519" as KeyAlgorithm,
    target_service: "github",
    confirm_overwrite: false,
  });

  async function load() {
    setLoading(true);
    try {
      const summary = await api.listSshKeys();
      setKeys(summary.keys.filter((k) => k.file_type === "private_key"));
      setSshDir(summary.ssh_dir);
      setWarnings(summary.warnings);
    } catch (e) {
      toast.error(String(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void load();
  }, []);

  async function handleLabelChange(label: string) {
    setForm((f) => ({ ...f, label }));
    if (!filenameTouched && label.trim()) {
      try {
        const suggested = await api.suggestSshKeyFilename(label);
        setForm((f) => ({ ...f, label, filename: suggested }));
      } catch {
        setForm((f) => ({ ...f, label }));
      }
    }
  }

  async function handleCreate() {
    if (form.passphrase !== form.confirmPassphrase) {
      toast.error("Passphrases do not match");
      return;
    }
    const request: CreateKeyRequest = {
      label: form.label || form.filename,
      filename: form.filename,
      comment: form.comment,
      passphrase: form.passphrase || null,
      algorithm: form.algorithm,
      confirm_overwrite: form.confirm_overwrite,
      target_service: form.target_service,
    };
    try {
      const result = await api.createSshKey(request);
      toast.success("SSH key created");
      setPublicKeyPreview(result.public_key_content);
      setCreateOpen(false);
      setFilenameTouched(false);
      await load();
    } catch (e) {
      const msg = String(e);
      if (msg.includes("already exists")) {
        setForm((f) => ({ ...f, confirm_overwrite: true }));
      }
      toast.error(msg);
    }
  }

  function openEdit(key: SshKey) {
    setEditingKey(key);
    setEditLabel(key.label);
    setEditOpen(true);
  }

  async function saveLabel() {
    if (!editingKey) return;
    try {
      await api.updateSshKeyLabel({
        filename: editingKey.filename,
        label: editLabel,
      });
      toast.success("Label updated");
      setEditOpen(false);
      setEditingKey(null);
      await load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function deleteKey(key: SshKey) {
    if (
      !confirm(
        `Delete ${key.label}?\n\nThis permanently removes:\n• ${key.filename}\n• ${key.filename}.pub\n\nThis cannot be undone.`,
      )
    ) {
      return;
    }
    try {
      await api.deleteSshKey({
        filename: key.filename,
        confirm: true,
        unload_from_agent: true,
      });
      toast.success("SSH key deleted");
      await load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function copyPublicKey(path?: string | null) {
    if (!path) return;
    try {
      const data = await api.getPublicKey(path);
      await copyToClipboard(data.content);
      toast.success("Public key copied");
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function revealPrivate(path?: string | null) {
    if (!path) return;
    if (!confirm("Reveal private key? This is sensitive. Only continue if you understand the risk.")) {
      return;
    }
    try {
      const content = await api.revealPrivateKey(path, true);
      await copyToClipboard(content);
      toast.success("Private key copied to clipboard");
    } catch (e) {
      toast.error(String(e));
    }
  }

  return (
    <div>
      <PageHeader
        title="Keys"
        description="Inspect SSH keys in your folder. Labels are friendly names; filenames are the actual files in ~/.ssh."
        action={
          <div className="flex gap-2">
            <Button variant="outline" onClick={() => void load()} disabled={loading}>
              <RefreshCw className="h-4 w-4" />
              Refresh
            </Button>
            <Button
              onClick={() => {
                setFilenameTouched(false);
                setCreateOpen(true);
              }}
            >
              <Plus className="h-4 w-4" />
              Create key
            </Button>
          </div>
        }
      />

      <p className="mb-4 text-sm text-[var(--color-muted-foreground)]">
        SSH folder: <code>{sshDir}</code>
      </p>

      {warnings.length > 0 ? (
        <div className="mb-4 rounded-lg border border-amber-200 bg-amber-50 p-4 text-sm">
          {warnings.map((w) => (
            <div key={w}>{w}</div>
          ))}
        </div>
      ) : null}

      {keys.length === 0 && !loading ? (
        <EmptyState
          title="No SSH keys found"
          description="Create a new ed25519 key pair to get started with GitHub, GitLab, or your own server."
          action={<Button onClick={() => setCreateOpen(true)}>Create key</Button>}
        />
      ) : (
        <div className="grid gap-4">
          {keys.map((key) => (
            <Card key={key.id}>
              <CardHeader className="flex-row items-start justify-between space-y-0">
                <div>
                  <CardTitle>{key.label}</CardTitle>
                  <p className="text-sm text-[var(--color-muted-foreground)]">
                    File: <code>{key.filename}</code>
                  </p>
                </div>
                <div className="flex gap-2">
                  {key.is_loaded_in_agent ? (
                    <Badge variant="success">Loaded in agent</Badge>
                  ) : (
                    <Badge variant="muted">Not loaded</Badge>
                  )}
                  {key.has_passphrase ? <Badge variant="warning">Passphrase</Badge> : null}
                </div>
              </CardHeader>
              <CardContent className="space-y-3 text-sm">
                <div className="grid gap-2 md:grid-cols-2">
                  <div>Type: {key.key_type ?? "unknown"}</div>
                  <div>Fingerprint: {key.fingerprint_sha256 ?? "—"}</div>
                  <div>Comment: {key.comment ?? "—"}</div>
                  <div>Modified: {key.modified_at ?? "—"}</div>
                </div>
                {key.permissions_warning ? (
                  <div className="rounded-md bg-amber-50 p-2 text-amber-900">
                    {key.permissions_warning}
                  </div>
                ) : null}
                <div className="flex flex-wrap gap-2">
                  <Button size="sm" variant="outline" onClick={() => void copyPublicKey(key.public_key_path)}>
                    <Copy className="h-4 w-4" />
                    Copy public key
                  </Button>
                  <Button size="sm" variant="outline" onClick={() => openEdit(key)}>
                    <Pencil className="h-4 w-4" />
                    Edit label
                  </Button>
                  <Button size="sm" variant="ghost" onClick={() => void revealPrivate(key.private_key_path)}>
                    <Eye className="h-4 w-4" />
                    Reveal private key
                  </Button>
                  <Button size="sm" variant="destructive" onClick={() => void deleteKey(key)}>
                    <Trash2 className="h-4 w-4" />
                    Delete key
                  </Button>
                </div>
              </CardContent>
            </Card>
          ))}
        </div>
      )}

      <Dialog open={createOpen} onOpenChange={setCreateOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Create SSH key pair</DialogTitle>
            <DialogDescription>
              The label is shown in Gitkey. The filename is the actual key file saved to ~/.ssh.
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-4">
            <div>
              <Label>Label (friendly name)</Label>
              <Input
                value={form.label}
                onChange={(e) => void handleLabelChange(e.target.value)}
                placeholder="github_naranjja"
              />
            </div>
            <div>
              <Label>Filename</Label>
              <Input
                value={form.filename}
                onChange={(e) => {
                  setFilenameTouched(true);
                  setForm({ ...form, filename: e.target.value });
                }}
              />
            </div>
            <div>
              <Label>Comment / email</Label>
              <Input value={form.comment} onChange={(e) => setForm({ ...form, comment: e.target.value })} />
            </div>
            <div>
              <Label>Algorithm</Label>
              <Select
                value={form.algorithm}
                onChange={(e) =>
                  setForm({ ...form, algorithm: e.target.value as KeyAlgorithm })
                }
              >
                <option value="ed25519">ed25519 (recommended)</option>
                <option value="rsa4096">RSA 4096</option>
              </Select>
            </div>
            <div>
              <Label>Target service</Label>
              <Select value={form.target_service} onChange={(e) => setForm({ ...form, target_service: e.target.value })}>
                <option value="github">GitHub</option>
                <option value="gitlab">GitLab</option>
                <option value="bitbucket">Bitbucket</option>
                <option value="custom">Server / Custom</option>
              </Select>
            </div>
            <div>
              <Label>Passphrase (optional)</Label>
              <Input type="password" value={form.passphrase} onChange={(e) => setForm({ ...form, passphrase: e.target.value })} />
            </div>
            <div>
              <Label>Confirm passphrase</Label>
              <Input type="password" value={form.confirmPassphrase} onChange={(e) => setForm({ ...form, confirmPassphrase: e.target.value })} />
            </div>
            {form.confirm_overwrite ? (
              <p className="text-sm text-amber-700">A file with this name exists. Saving will overwrite it.</p>
            ) : null}
            <Button className="w-full" onClick={() => void handleCreate()}>
              Generate key pair
            </Button>
          </div>
        </DialogContent>
      </Dialog>

      <Dialog open={editOpen} onOpenChange={setEditOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Edit label</DialogTitle>
            <DialogDescription>
              Rename how this key appears in Gitkey. The file on disk stays{" "}
              <code>{editingKey?.filename}</code>.
            </DialogDescription>
          </DialogHeader>
          <div className="space-y-4">
            <div>
              <Label>Label</Label>
              <Input value={editLabel} onChange={(e) => setEditLabel(e.target.value)} />
            </div>
            <Button className="w-full" onClick={() => void saveLabel()}>
              Save label
            </Button>
          </div>
        </DialogContent>
      </Dialog>

      <Dialog open={!!publicKeyPreview} onOpenChange={() => setPublicKeyPreview(null)}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Public key created</DialogTitle>
            <DialogDescription>Add this public key to your Git provider.</DialogDescription>
          </DialogHeader>
          <pre className="max-h-48 overflow-auto rounded-lg bg-zinc-950 p-4 text-xs text-zinc-100">
            {publicKeyPreview}
          </pre>
          <Button
            onClick={() => {
              if (publicKeyPreview) void copyToClipboard(publicKeyPreview).then(() => toast.success("Copied"));
            }}
          >
            Copy public key
          </Button>
        </DialogContent>
      </Dialog>
    </div>
  );
}
