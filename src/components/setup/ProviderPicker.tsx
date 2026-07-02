import type { GitProvider } from "@/lib/providerInstructions";
import { SETUP_PROVIDERS, getProviderLabel } from "@/lib/providers";
import { cn } from "@/lib/utils";

export function ProviderPicker({
  value,
  onChange,
  disabled,
}: {
  value: GitProvider;
  onChange: (provider: GitProvider) => void;
  disabled?: boolean;
}) {
  return (
    <div className="flex flex-wrap gap-2">
      {SETUP_PROVIDERS.map((provider) => {
        const selected = value === provider;
        return (
          <button
            key={provider}
            type="button"
            disabled={disabled}
            onClick={() => onChange(provider)}
            className={cn(
              "rounded-lg border px-4 py-2 text-sm font-medium transition-colors disabled:opacity-50",
              selected
                ? "border-[var(--color-primary)] bg-[var(--color-primary-soft)] text-[var(--color-primary)] ring-1 ring-indigo-200"
                : "border-[var(--color-border)] bg-white text-[var(--color-muted-foreground)] hover:bg-[var(--color-muted)] hover:text-[var(--color-foreground)]",
            )}
          >
            {getProviderLabel(provider)}
          </button>
        );
      })}
    </div>
  );
}
