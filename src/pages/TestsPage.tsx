import { useState } from "react";
import { Play, Terminal } from "lucide-react";
import { toast } from "sonner";
import { api } from "@/lib/api";
import { getAliasExample } from "@/lib/providers";
import type { DiagnosticResult } from "@/types";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Badge, FormField, InfoCallout, PageHeader } from "@/components/ui/common";

export function TestsPage() {
  const [target, setTarget] = useState("github-personal");
  const [verbose, setVerbose] = useState(false);
  const [result, setResult] = useState<DiagnosticResult | null>(null);
  const [loading, setLoading] = useState(false);

  async function runTest() {
    setLoading(true);
    try {
      const res = await api.runSshTest({ target, verbose });
      setResult(res);
      if (res.status === "success") toast.success(res.summary);
      else toast.error(res.summary);
    } catch (e) {
      toast.error(String(e));
    } finally {
      setLoading(false);
    }
  }

  return (
    <div>
      <PageHeader
        icon={Terminal}
        title="Tests / Diagnostics"
        description="Check that your Git host recognizes your SSH key. Use your profile alias, not the hostname directly."
      />

      <div className="mb-6">
        <InfoCallout variant="tip" title="When to use this">
          Run a test after loading your key into the agent. A success message means your Git host knows
          who you are — you&apos;re one step closer to git push working.
        </InfoCallout>
      </div>

      <Card>
        <CardHeader>
          <CardTitle>Connection test</CardTitle>
        </CardHeader>
        <CardContent className="space-y-4">
          <FormField
            label="Host alias or target"
            hint={`The alias from your profile — not gitlab.com or github.com directly. Example: ${getAliasExample("gitlab")}.`}
          >
            <Input
              value={target}
              onChange={(e) => setTarget(e.target.value)}
              placeholder={getAliasExample("github")}
            />
          </FormField>
          <label className="flex items-center gap-2 text-sm">
            <input
              type="checkbox"
              checked={verbose}
              onChange={(e) => setVerbose(e.target.checked)}
            />
            Verbose output (ssh -vT)
          </label>
          <Button onClick={() => void runTest()} disabled={loading || !target}>
            <Play className="h-4 w-4" />
            Run test
          </Button>
        </CardContent>
      </Card>

      {result ? (
        <Card className="mt-6">
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              Result
              <StatusBadge status={result.status} />
            </CardTitle>
          </CardHeader>
          <CardContent className="space-y-3 text-sm">
            <p>{result.summary}</p>
            {result.recommended_fix ? (
              <div className="rounded-lg bg-amber-50 p-3 text-amber-900">
                {result.recommended_fix}
              </div>
            ) : null}
            <details>
              <summary className="cursor-pointer font-medium">Raw output</summary>
              <pre className="mt-2 max-h-64 overflow-auto rounded-lg bg-zinc-950 p-4 text-xs text-zinc-100">
                {result.raw_output || "(no output)"}
              </pre>
            </details>
          </CardContent>
        </Card>
      ) : null}
    </div>
  );
}

function StatusBadge({ status }: { status: DiagnosticResult["status"] }) {
  const variant =
    status === "success"
      ? "success"
      : status === "agent_not_running" || status === "key_not_loaded"
        ? "warning"
        : "destructive";
  return <Badge variant={variant}>{status.replace(/_/g, " ")}</Badge>;
}
