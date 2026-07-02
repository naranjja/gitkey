import { BrowserRouter, Navigate, Route, Routes } from "react-router-dom";
import { Toaster } from "sonner";
import { AppShell } from "@/components/layout/AppShell";
import { DashboardPage } from "@/pages/DashboardPage";
import { KeysPage } from "@/pages/KeysPage";
import { AgentPage } from "@/pages/AgentPage";
import { SshConfigPage } from "@/pages/SshConfigPage";
import { RepositoriesPage } from "@/pages/RepositoriesPage";
import { ProfilesPage } from "@/pages/ProfilesPage";
import { TestsPage } from "@/pages/TestsPage";
import { SettingsPage } from "@/pages/SettingsPage";

export default function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route element={<AppShell />}>
          <Route index element={<DashboardPage />} />
          <Route path="profiles" element={<ProfilesPage />} />
          <Route path="keys" element={<KeysPage />} />
          <Route path="agent" element={<AgentPage />} />
          <Route path="config" element={<SshConfigPage />} />
          <Route path="repos" element={<RepositoriesPage />} />
          <Route path="tests" element={<TestsPage />} />
          <Route path="settings" element={<SettingsPage />} />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Route>
      </Routes>
      <Toaster richColors position="top-right" />
    </BrowserRouter>
  );
}
