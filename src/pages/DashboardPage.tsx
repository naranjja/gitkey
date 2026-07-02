import { useEffect, useState } from "react";
import { Link, useNavigate } from "react-router-dom";
import { AlertTriangle, RefreshCw } from "lucide-react";
import { api } from "@/lib/api";
import { startSshAgent } from "@/lib/agentActions";
import type { DashboardSummary } from "@/types";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge, PageHeader } from "@/components/ui/common";
import { ContextMenu, useContextMenu } from "@/components/ui/context-menu";

export function DashboardPage() {
  const [summary, setSummary] = useState<DashboardSummary | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [startingAgent, setStartingAgent] = useState(false);
  const menu = useContextMenu();
  const navigate = useNavigate();

  async function load() {
    setLoading(true);
    setError(null);
    try {
      setSummary(await api.getDashboardSummary());
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void load();
  }, []);

  async function handleStartAgent() {
    setStartingAgent(true);
    try {
      await startSshAgent(load);
    } finally {
      setStartingAgent(false);
    }
  }

  return (
    <div>
      <PageHeader
        title="Dashboard"
        description="Overview of your SSH folder, agent, and Git identities."
        action={
          <Button variant="outline" onClick={() => void load()} disabled={loading}>
            <RefreshCw className="h-4 w-4" />
            Refresh
          </Button>
        }
      />

      {error ? (
        <div className="mb-4 rounded-lg border border-red-200 bg-red-50 p-4 text-sm text-red-700">
          {error}
        </div>
      ) : null}

      {summary ? (
        <>
          <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-4">
            <StatCard title="Private keys" value={summary.private_key_count} />
            <StatCard title="Public keys" value={summary.public_key_count} />
            <StatCard
              title="Agent"
              value={summary.agent_running ? "Running" : "Stopped"}
              badge={summary.agent_running ? "success" : "warning"}
              hint={summary.agent_running ? undefined : "Right-click to start"}
              onContextMenu={
                !summary.agent_running
                  ? (e) => {
                      e.preventDefault();
                      menu.openMenu(e.clientX, e.clientY);
                    }
                  : undefined
              }
            />
            <StatCard title="Loaded keys" value={summary.loaded_key_count} />
            <StatCard title="SSH hosts" value={summary.host_entry_count} />
            <StatCard title="Profiles" value={summary.profile_count} />
          </div>

          <ContextMenu
            open={menu.open}
            x={menu.x}
            y={menu.y}
            onClose={menu.closeMenu}
            items={[
              {
                label: startingAgent ? "Starting agent..." : "Start SSH agent",
                onClick: () => void handleStartAgent(),
                disabled: startingAgent,
              },
              {
                label: "Open Agent page",
                onClick: () => navigate("/agent"),
              },
            ]}
          />

          <Card className="mt-6">
            <CardHeader>
              <CardTitle>SSH folder</CardTitle>
            </CardHeader>
            <CardContent>
              <code className="text-sm">{summary.ssh_dir}</code>
            </CardContent>
          </Card>

          {summary.warnings.length > 0 ? (
            <Card className="mt-6 border-amber-200 bg-amber-50">
              <CardHeader>
                <CardTitle className="flex items-center gap-2 text-amber-900">
                  <AlertTriangle className="h-5 w-5" />
                  Warnings
                </CardTitle>
              </CardHeader>
              <CardContent className="space-y-2 text-sm text-amber-900">
                {summary.warnings.map((w) => (
                  <div key={w}>{w}</div>
                ))}
              </CardContent>
            </Card>
          ) : null}

          <div className="mt-6 flex flex-wrap gap-3">
            <Button asChild>
              <Link to="/profiles">Manage profiles</Link>
            </Button>
            <Button variant="outline" asChild>
              <Link to="/keys">View keys</Link>
            </Button>
            <Button variant="outline" asChild>
              <Link to="/agent">SSH agent</Link>
            </Button>
          </div>
        </>
      ) : loading ? (
        <p className="text-sm text-[var(--color-muted-foreground)]">Loading...</p>
      ) : null}
    </div>
  );
}

function StatCard({
  title,
  value,
  badge,
  hint,
  onContextMenu,
}: {
  title: string;
  value: string | number;
  badge?: "success" | "warning";
  hint?: string;
  onContextMenu?: (e: React.MouseEvent) => void;
}) {
  return (
    <Card
      className={onContextMenu ? "cursor-context-menu" : undefined}
      onContextMenu={onContextMenu}
    >
      <CardHeader>
        <CardTitle className="text-sm font-medium text-[var(--color-muted-foreground)]">
          {title}
        </CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-1">
        <div className="flex items-center gap-2">
          <div className="text-2xl font-semibold">{value}</div>
          {badge ? <Badge variant={badge}>{badge === "success" ? "OK" : "Check"}</Badge> : null}
        </div>
        {hint ? (
          <p className="text-xs text-[var(--color-muted-foreground)]">{hint}</p>
        ) : null}
      </CardContent>
    </Card>
  );
}
