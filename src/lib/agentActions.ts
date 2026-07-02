import { toast } from "sonner";
import { api } from "@/lib/api";

export async function startSshAgent(refresh?: () => void | Promise<void>) {
  try {
    const msg = await api.agentStartWindows();
    toast.success(msg);
    await refresh?.();
  } catch (e) {
    toast.error(String(e));
  }
}
