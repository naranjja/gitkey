import type { LucideIcon } from "lucide-react";
import {
  AlertTriangle,
  CheckCircle2,
  Info,
  Lightbulb,
  Sparkles,
} from "lucide-react";
import { cn } from "@/lib/utils";

export function Badge({
  className,
  variant = "default",
  children,
}: {
  className?: string;
  variant?: "default" | "success" | "warning" | "destructive" | "muted" | "info";
  children: React.ReactNode;
}) {
  const variants = {
    default: "bg-indigo-50 text-indigo-700 ring-1 ring-indigo-100",
    success: "bg-emerald-50 text-emerald-700 ring-1 ring-emerald-100",
    warning: "bg-amber-50 text-amber-800 ring-1 ring-amber-100",
    destructive: "bg-rose-50 text-rose-700 ring-1 ring-rose-100",
    muted: "bg-slate-100 text-slate-600 ring-1 ring-slate-200/60",
    info: "bg-sky-50 text-sky-700 ring-1 ring-sky-100",
  };
  return (
    <span
      className={cn(
        "inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-xs font-medium",
        variants[variant],
        className,
      )}
    >
      {children}
    </span>
  );
}

export function HelperText({
  children,
  className,
}: {
  children: React.ReactNode;
  className?: string;
}) {
  return (
    <p
      className={cn(
        "mt-1.5 text-xs leading-relaxed text-[var(--color-muted-foreground)]",
        className,
      )}
    >
      {children}
    </p>
  );
}

export function FormField({
  label,
  hint,
  htmlFor,
  children,
}: {
  label: string;
  hint?: string;
  htmlFor?: string;
  children: React.ReactNode;
}) {
  return (
    <div>
      <label
        htmlFor={htmlFor}
        className="text-sm font-medium text-[var(--color-foreground)]"
      >
        {label}
      </label>
      <div className="mt-1.5">{children}</div>
      {hint ? <HelperText>{hint}</HelperText> : null}
    </div>
  );
}

type CalloutVariant = "info" | "warning" | "success" | "tip";

const calloutStyles: Record<
  CalloutVariant,
  { box: string; icon: string; Icon: LucideIcon }
> = {
  info: {
    box: "border-sky-200 bg-sky-50 text-sky-950",
    icon: "text-sky-600",
    Icon: Info,
  },
  warning: {
    box: "border-amber-200 bg-amber-50 text-amber-950",
    icon: "text-amber-600",
    Icon: AlertTriangle,
  },
  success: {
    box: "border-emerald-200 bg-emerald-50 text-emerald-950",
    icon: "text-emerald-600",
    Icon: CheckCircle2,
  },
  tip: {
    box: "border-violet-200 bg-violet-50 text-violet-950",
    icon: "text-violet-600",
    Icon: Lightbulb,
  },
};

export function InfoCallout({
  variant = "info",
  title,
  children,
  icon: CustomIcon,
}: {
  variant?: CalloutVariant;
  title?: string;
  children: React.ReactNode;
  icon?: LucideIcon;
}) {
  const { box, icon, Icon } = calloutStyles[variant];
  const DisplayIcon = CustomIcon ?? Icon;
  return (
    <div className={cn("flex gap-3 rounded-[var(--radius-lg)] border p-4 text-sm", box)}>
      <DisplayIcon className={cn("mt-0.5 h-4 w-4 shrink-0", icon)} />
      <div className="min-w-0 space-y-1">
        {title ? <p className="font-medium">{title}</p> : null}
        <div className="leading-relaxed opacity-90">{children}</div>
      </div>
    </div>
  );
}

export function EmptyState({
  title,
  description,
  action,
  icon: Icon = Sparkles,
}: {
  title: string;
  description: string;
  action?: React.ReactNode;
  icon?: LucideIcon;
}) {
  return (
    <div className="flex flex-col items-center justify-center rounded-[var(--radius-lg)] border border-dashed border-[var(--color-border)] bg-white px-6 py-14 text-center">
      <div className="mb-4 flex h-12 w-12 items-center justify-center rounded-2xl bg-[var(--color-primary-soft)] text-[var(--color-primary)]">
        <Icon className="h-6 w-6" />
      </div>
      <h3 className="text-lg font-semibold">{title}</h3>
      <p className="mt-2 max-w-md text-sm leading-relaxed text-[var(--color-muted-foreground)]">
        {description}
      </p>
      {action ? <div className="mt-5">{action}</div> : null}
    </div>
  );
}

export function PageHeader({
  title,
  description,
  action,
  icon: Icon,
}: {
  title: string;
  description?: string;
  action?: React.ReactNode;
  icon?: LucideIcon;
}) {
  return (
    <div className="mb-6 flex items-start justify-between gap-4">
      <div className="flex gap-4">
        {Icon ? (
          <div className="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl bg-[var(--color-primary-soft)] text-[var(--color-primary)]">
            <Icon className="h-5 w-5" />
          </div>
        ) : null}
        <div>
          <h1 className="text-2xl font-bold tracking-tight">{title}</h1>
          {description ? (
            <p className="mt-1 max-w-2xl text-sm leading-relaxed text-[var(--color-muted-foreground)]">
              {description}
            </p>
          ) : null}
        </div>
      </div>
      {action}
    </div>
  );
}

export function CommandPreview({ commands }: { commands: string[] }) {
  return (
    <div className="rounded-lg bg-slate-900 p-4 font-mono text-xs text-slate-100">
      {commands.map((cmd) => (
        <div key={cmd} className="whitespace-pre-wrap break-all">
          $ {cmd}
        </div>
      ))}
    </div>
  );
}
