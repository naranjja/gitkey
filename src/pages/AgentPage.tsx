import { useEffect, useState } from "react";
import { KeyRound, RefreshCw, Shield, Trash2, Upload } from "lucide-react";
import { toast } from "sonner";
import { api } from "@/lib/api";
import { startSshAgent } from "@/lib/agentActions";
import type { AgentStatus, SshKey } from "@/types";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge, EmptyState, InfoCallout, PageHeader } from "@/components/ui/common";

export function AgentPage() {
  const [status, setStatus] = useState<AgentStatus | null>(null);
  const [keys, setKeys] = useState<SshKey[]>([]);
  const [loading, setLoading] = useState(true);

  async function load() {
    setLoading(true);
    try {
      const [agent, summary] = await Promise.all([
        api.getAgentStatus(),
        api.listSshKeys(),
      ]);
      setStatus(agent);
      setKeys(summary.keys.filter((k) => k.file_type === "private_key"));
    } catch (e) {
      toast.error(String(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void load();
  }, []);

  async function addKey(path?: string | null) {
    if (!path) return;
    try {
      const msg = await api.agentAddKey(path);
      toast.success(msg);
      await load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function removeKey(path?: string | null) {
    if (!path) return;
    try {
      const msg = await api.agentRemoveKey(path);
      toast.success(msg);
      await load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function removeAll() {
    if (!confirm("Remove all keys from the SSH agent?")) return;
    try {
      const msg = await api.agentRemoveAll(true);
      toast.success(msg);
      await load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function startWindowsAgent() {
    await startSshAgent(load);
  }

  return (
    <div>
      <PageHeader
        icon={Shield}
        title="SSH Agent"
        description="The agent is a secure locker for your private keys. Git and SSH ask the agent for your key instead of reading the file directly."
        action={
          <Button variant="outline" onClick={() => void load()} disabled={loading}>
            <RefreshCw className="h-4 w-4" />
            Refresh
          </Button>
        }
      />

      <div className="mb-6">
        <InfoCallout variant="tip" title="Think of it like a keychain">
          Keys must be <strong>loaded</strong> into the agent before git push or ssh will work. Loading
          does not copy your key anywhere — it just unlocks it in memory for this session.
        </InfoCallout>
      </div>

      {status ? (
        <Card className="mb-6">
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <Shield className="h-5 w-5 text-sky-600" />
              Agent status
              <Badge variant={status.running ? "success" : "warning"}>
                {status.running ? "Running" : "Stopped"}
              </Badge>
            </CardTitle>
          </CardHeader>
          <CardContent className="space-y-4 text-sm">
            <p className="text-[var(--color-muted-foreground)]">{status.message}</p>
            {!status.running ? (
              <Button onClick={() => void startWindowsAgent()}>
                <Shield className="h-4 w-4" />
                Start SSH agent
              </Button>
            ) : null}
            {status.loaded_keys.length > 0 ? (
              <div>
                <div className="mb-2 font-medium">Loaded in agent</div>
                <div className="space-y-2">
                  {status.loaded_keys.map((k) => (
                    <div key={k.fingerprint} className="rounded-lg bg-[var(--color-muted)] p-3">
                      <div className="font-medium">{k.key_type}</div>
                      <div className="text-[var(--color-muted-foreground)]">{k.fingerprint}</div>
                      <div className="text-[var(--color-muted-foreground)]">{k.comment}</div>
                    </div>
                  ))}
                </div>
                <Button variant="destructive" className="mt-4" onClick={() => void removeAll()}>
                  <Trash2 className="h-4 w-4" />
                  Remove all keys
                </Button>
              </div>
            ) : (
              <EmptyState
                icon={Upload}
                title="No keys loaded"
                description="Load a private key below so Git and SSH can use it. If you just created a key, start from Get started or click Load key on a profile."
              />
            )}
          </CardContent>
        </Card>
      ) : null}

      <h2 className="mb-3 text-sm font-semibold text-[var(--color-muted-foreground)]">Your keys</h2>
      <div className="grid gap-4">
        {keys.map((key) => (
          <Card key={key.id}>
            <CardHeader className="flex-row items-center justify-between space-y-0">
              <CardTitle className="flex items-center gap-2 text-base">
                <KeyRound className="h-4 w-4 text-violet-600" />
                {key.label}
              </CardTitle>
              {key.is_loaded_in_agent ? (
                <Badge variant="success">Loaded</Badge>
              ) : (
                <Badge variant="muted">Not loaded</Badge>
              )}
            </CardHeader>
            <CardContent className="flex gap-2">
              <Button size="sm" onClick={() => void addKey(key.private_key_path)} disabled={key.is_loaded_in_agent}>
                <Upload className="h-4 w-4" />
                Load key
              </Button>
              <Button size="sm" variant="outline" onClick={() => void removeKey(key.private_key_path)} disabled={!key.is_loaded_in_agent}>
                Unload key
              </Button>
            </CardContent>
          </Card>
        ))}
      </div>
    </div>
  );
}
