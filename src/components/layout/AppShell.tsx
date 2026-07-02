import { NavLink, Outlet } from "react-router-dom";
import {
  FolderGit2,
  KeyRound,
  LayoutDashboard,
  Server,
  Settings,
  Shield,
  Terminal,
  UserRound,
} from "lucide-react";
import { cn } from "@/lib/utils";

const navItems = [
  { to: "/", label: "Dashboard", icon: LayoutDashboard, end: true },
  { to: "/profiles", label: "Profiles", icon: UserRound },
  { to: "/keys", label: "Keys", icon: KeyRound },
  { to: "/agent", label: "Agent", icon: Shield },
  { to: "/config", label: "SSH Config", icon: Server },
  { to: "/repos", label: "Git Repositories", icon: FolderGit2 },
  { to: "/tests", label: "Tests", icon: Terminal },
  { to: "/settings", label: "Settings", icon: Settings },
];

export function AppShell() {
  return (
    <div className="flex min-h-screen">
      <aside className="w-64 border-r border-[var(--color-border)] bg-white px-4 py-6">
        <div className="mb-8 px-2">
          <div className="text-xl font-bold tracking-tight">Gitkey</div>
          <p className="text-xs text-[var(--color-muted-foreground)]">
            Git Identity Manager
          </p>
        </div>
        <nav className="space-y-1">
          {navItems.map(({ to, label, icon: Icon, end }) => (
            <NavLink
              key={to}
              to={to}
              end={end}
              className={({ isActive }) =>
                cn(
                  "flex items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition-colors",
                  isActive
                    ? "bg-[var(--color-primary)] text-[var(--color-primary-foreground)]"
                    : "text-[var(--color-muted-foreground)] hover:bg-[var(--color-muted)] hover:text-[var(--color-foreground)]",
                )
              }
            >
              <Icon className="h-4 w-4" />
              {label}
            </NavLink>
          ))}
        </nav>
      </aside>
      <main className="flex-1 overflow-auto p-8">
        <Outlet />
      </main>
    </div>
  );
}
