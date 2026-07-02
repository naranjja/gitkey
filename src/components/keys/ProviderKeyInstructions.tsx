import { ExternalLink, ShieldAlert } from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Button } from "@/components/ui/button";
import { InfoCallout } from "@/components/ui/common";
import {
  getProviderInstructions,
  type GitProvider,
} from "@/lib/providerInstructions";
import { getProviderLabel } from "@/lib/providers";

export function ProviderKeyInstructions({
  provider = "github",
  compact = false,
}: {
  provider?: GitProvider;
  compact?: boolean;
}) {
  const info = getProviderInstructions(provider);
  const host = getProviderLabel(provider);

  return (
    <div className="space-y-3 text-sm">
      <InfoCallout variant="warning" icon={ShieldAlert} title="Public key only">
        {info.warning}
      </InfoCallout>

      {!compact ? (
        <p className="leading-relaxed text-[var(--color-muted-foreground)]">
          {host} needs your <strong>public</strong> key. Your private key stays on this computer in{" "}
          <code>~/.ssh</code> and in the ssh-agent after you load it.
        </p>
      ) : null}

      <ol className="list-decimal space-y-2 pl-5 leading-relaxed">
        {info.steps.map((step) => (
          <li key={step}>{step}</li>
        ))}
      </ol>

      {info.settingsUrl ? (
        <Button
          type="button"
          variant="outline"
          className="w-full"
          onClick={() => void openUrl(info.settingsUrl!)}
        >
          <ExternalLink className="h-4 w-4" />
          {info.settingsLabel ?? `Open ${host} SSH settings`}
        </Button>
      ) : null}
    </div>
  );
}
