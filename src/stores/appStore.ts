import { create } from "zustand";
import type { DashboardSummary, IdentityProfile, SshKey } from "@/types";

interface AppState {
  keys: SshKey[];
  profiles: IdentityProfile[];
  dashboard: DashboardSummary | null;
  setKeys: (keys: SshKey[]) => void;
  setProfiles: (profiles: IdentityProfile[]) => void;
  setDashboard: (dashboard: DashboardSummary | null) => void;
}

export const useAppStore = create<AppState>((set) => ({
  keys: [],
  profiles: [],
  dashboard: null,
  setKeys: (keys) => set({ keys }),
  setProfiles: (profiles) => set({ profiles }),
  setDashboard: (dashboard) => set({ dashboard }),
}));
