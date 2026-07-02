import type { LucideIcon } from "lucide-react";
import { CheckCircle2, Circle } from "lucide-react";
import { cn } from "@/lib/utils";
import { Badge } from "@/components/ui/common";

export type StepTone = "blue" | "violet" | "emerald" | "indigo" | "amber" | "rose";

const toneStyles: Record<
  StepTone,
  { iconBg: string; iconText: string; activeBorder: string; doneBorder: string; doneBg: string }
> = {
  blue: {
    iconBg: "bg-sky-100",
    iconText: "text-sky-600",
    activeBorder: "border-sky-200",
    doneBorder: "border-emerald-200",
    doneBg: "bg-emerald-50/60",
  },
  violet: {
    iconBg: "bg-violet-100",
    iconText: "text-violet-600",
    activeBorder: "border-violet-200",
    doneBorder: "border-emerald-200",
    doneBg: "bg-emerald-50/60",
  },
  emerald: {
    iconBg: "bg-emerald-100",
    iconText: "text-emerald-600",
    activeBorder: "border-emerald-200",
    doneBorder: "border-emerald-200",
    doneBg: "bg-emerald-50/60",
  },
  indigo: {
    iconBg: "bg-indigo-100",
    iconText: "text-indigo-600",
    activeBorder: "border-indigo-200",
    doneBorder: "border-emerald-200",
    doneBg: "bg-emerald-50/60",
  },
  amber: {
    iconBg: "bg-amber-100",
    iconText: "text-amber-600",
    activeBorder: "border-amber-200",
    doneBorder: "border-emerald-200",
    doneBg: "bg-emerald-50/60",
  },
  rose: {
    iconBg: "bg-rose-100",
    iconText: "text-rose-600",
    activeBorder: "border-rose-200",
    doneBorder: "border-emerald-200",
    doneBg: "bg-emerald-50/60",
  },
};

export function SetupStepCard({
  step,
  title,
  description,
  done,
  active,
  icon: Icon,
  tone = "indigo",
  children,
}: {
  step: number;
  title: string;
  description: string;
  done: boolean;
  active: boolean;
  icon: LucideIcon;
  tone?: StepTone;
  children?: React.ReactNode;
}) {
  const styles = toneStyles[tone];

  return (
    <div
      className={cn(
        "rounded-[var(--radius-lg)] border p-5 transition-all",
        done
          ? cn(styles.doneBorder, styles.doneBg)
          : active
            ? cn("border bg-white shadow-sm", styles.activeBorder)
            : "border-[var(--color-border)] bg-white/60 opacity-70",
      )}
    >
      <div className="mb-3 flex items-start gap-3">
        <div
          className={cn(
            "flex h-10 w-10 shrink-0 items-center justify-center rounded-xl",
            done ? "bg-emerald-100 text-emerald-600" : cn(styles.iconBg, styles.iconText),
          )}
        >
          {done ? <CheckCircle2 className="h-5 w-5" /> : <Icon className="h-5 w-5" />}
        </div>
        <div className="flex-1">
          <div className="flex items-center gap-2">
            <span className="text-xs font-semibold uppercase tracking-wide text-[var(--color-muted-foreground)]">
              Step {step}
            </span>
            {done ? (
              <Badge variant="success">Done</Badge>
            ) : active ? (
              <Badge variant="info">Current step</Badge>
            ) : (
              <Badge variant="muted">
                <Circle className="h-3 w-3" />
                Up next
              </Badge>
            )}
          </div>
          <h3 className="mt-1 text-lg font-semibold">{title}</h3>
          <p className="mt-1 text-sm leading-relaxed text-[var(--color-muted-foreground)]">
            {description}
          </p>
        </div>
      </div>
      {active ? <div className="pl-[52px]">{children}</div> : null}
    </div>
  );
}
