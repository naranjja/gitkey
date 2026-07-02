import { useEffect, useState } from "react";
import { RefreshCw, Settings, ShieldCheck } from "lucide-react";
import { toast } from "sonner";
import { api } from "@/lib/api";
import type { SystemDiagnostics } from "@/types";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge, PageHeader } from "@/components/ui/common";

export function SettingsPage() {
  const [diagnostics, setDiagnostics] = useState<SystemDiagnostics | null>(null);
  const [loading, setLoading] = useState(true);
  const [fixing, setFixing] = useState(false);

  async function load() {
    setLoading(true);
    try {
      setDiagnostics(await api.getSystemDiagnostics());
    } catch (e) {
      toast.error(String(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void load();
  }, []);

  async function fixPermissions() {
    setFixing(true);
    try {
      const actions = await api.fixSshPermissions();
      toast.success(actions.join(" · ") || "Permissions checked");
      await load();
    } catch (e) {
      toast.error(String(e));
    } finally {
      setFixing(false);
    }
  }

  return (
    <div>
      <PageHeader
        icon={Settings}
        title="Settings"
        description="System diagnostics, tool paths, and SSH folder permissions. Most beginners can skip this page."
        action={
          <Button variant="outline" onClick={() => void load()} disabled={loading}>
            <RefreshCw className="h-4 w-4" />
            Refresh
          </Button>
        }
      />

      {diagnostics ? (
        <>
          <div className="grid gap-4 md:grid-cols-2">
            <Card>
              <CardHeader>
                <CardTitle>Paths</CardTitle>
              </CardHeader>
              <CardContent className="space-y-2 text-sm">
                <div>SSH dir: <code>{diagnostics.ssh_dir}</code></div>
                <div>App data: <code>{diagnostics.app_data_dir}</code></div>
                <div>SSH_AUTH_SOCK: {diagnostics.ssh_auth_sock ?? "—"}</div>
                <div>
                  Agent:{" "}
                  <Badge variant={diagnostics.agent_running ? "success" : "warning"}>
                    {diagnostics.agent_running ? "Running" : "Stopped"}
                  </Badge>
                </div>
              </CardContent>
            </Card>

            <Card>
              <CardHeader>
                <CardTitle>Tools</CardTitle>
              </CardHeader>
              <CardContent className="space-y-3 text-sm">
                {diagnostics.tools.map((tool) => (
                  <div key={tool.name} className="rounded-lg border p-3">
                    <div className="flex items-center justify-between">
                      <span className="font-medium">{tool.name}</span>
                      <Badge variant={tool.available ? "success" : "destructive"}>
                        {tool.available ? "Found" : "Missing"}
                      </Badge>
                    </div>
                    <div className="mt-1 text-[var(--color-muted-foreground)]">
                      {tool.path ?? "Not on PATH"}
                    </div>
                    {tool.version ? <div>{tool.version}</div> : null}
                  </div>
                ))}
              </CardContent>
            </Card>
          </div>

          {diagnostics.warnings.length > 0 ? (
            <Card className="mt-4 border-amber-200 bg-amber-50">
              <CardHeader>
                <CardTitle>Warnings</CardTitle>
              </CardHeader>
              <CardContent className="space-y-2 text-sm">
                {diagnostics.warnings.map((w) => (
                  <div key={w}>{w}</div>
                ))}
              </CardContent>
            </Card>
          ) : null}

          <Card className="mt-4">
            <CardHeader>
              <CardTitle>Permissions</CardTitle>
            </CardHeader>
            <CardContent>
              <p className="mb-4 text-sm text-[var(--color-muted-foreground)]">
                On macOS/Linux, Gitkey can chmod 700 ~/.ssh and 600 private keys. On Windows, review ACL guidance in the UI.
              </p>
              <Button onClick={() => void fixPermissions()} disabled={fixing}>
                <ShieldCheck className="h-4 w-4" />
                Fix SSH folder permissions
              </Button>
            </CardContent>
          </Card>
        </>
      ) : loading ? (
        <p className="text-sm text-[var(--color-muted-foreground)]">Loading...</p>
      ) : null}
    </div>
  );
}
