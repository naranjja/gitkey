import { NavLink, Outlet } from "react-router-dom";
import {
  FolderGit2,
  KeyRound,
  Rocket,
  Server,
  Settings,
  Shield,
  Sparkles,
  Terminal,
  UserRound,
} from "lucide-react";
import { cn } from "@/lib/utils";

const navItems = [
  { to: "/", label: "Get started", icon: Rocket, end: true, color: "text-indigo-600" },
  { to: "/agent", label: "Agent", icon: Shield, color: "text-sky-600" },
  { to: "/keys", label: "Keys", icon: KeyRound, color: "text-violet-600" },
  { to: "/profiles", label: "Profiles", icon: UserRound, color: "text-emerald-600" },
  { to: "/repos", label: "Git Repositories", icon: FolderGit2, color: "text-amber-600" },
  { to: "/config", label: "SSH Config", icon: Server, color: "text-slate-600" },
  { to: "/tests", label: "Tests", icon: Terminal, color: "text-rose-600" },
  { to: "/settings", label: "Settings", icon: Settings, color: "text-slate-500" },
];

export function AppShell() {
  return (
    <div className="flex min-h-screen">
      <aside className="w-64 border-r border-[var(--color-border)] bg-white px-4 py-6">
        <div className="mb-8 px-2">
          <div className="flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-gradient-to-br from-indigo-500 to-violet-600 text-white shadow-sm">
              <KeyRound className="h-5 w-5" />
            </div>
            <div>
              <div className="text-lg font-bold tracking-tight">Gitkey</div>
              <p className="flex items-center gap-1 text-xs text-[var(--color-muted-foreground)]">
                <Sparkles className="h-3 w-3" />
                Git identity manager
              </p>
            </div>
          </div>
        </div>
        <nav className="space-y-1">
          {navItems.map(({ to, label, icon: Icon, end, color }) => (
            <NavLink
              key={to}
              to={to}
              end={end}
              className={({ isActive }) =>
                cn(
                  "flex items-center gap-3 rounded-xl px-3 py-2.5 text-sm font-medium transition-colors",
                  isActive
                    ? "bg-[var(--color-primary-soft)] text-[var(--color-primary)] shadow-sm ring-1 ring-indigo-100"
                    : "text-[var(--color-muted-foreground)] hover:bg-[var(--color-muted)] hover:text-[var(--color-foreground)]",
                )
              }
            >
              {({ isActive }) => (
                <>
                  <span
                    className={cn(
                      "flex h-7 w-7 items-center justify-center rounded-lg",
                      isActive ? "bg-white text-[var(--color-primary)]" : cn("bg-[var(--color-muted)]", color),
                    )}
                  >
                    <Icon className="h-4 w-4" />
                  </span>
                  {label}
                </>
              )}
            </NavLink>
          ))}
        </nav>
      </aside>
      <main className="flex-1 overflow-auto bg-[var(--color-background)] p-8">
        <Outlet />
      </main>
    </div>
  );
}
