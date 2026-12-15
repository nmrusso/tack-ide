import { create } from "zustand";
import { loadDismissedCliNotices, saveDismissedCliNotices } from "@/features/providers/adapters/cliNoticeStorage";
import { cliNoticeKey, type UntestedCli } from "../../domain/untestedClis";

interface CliNoticeState {
  /** `provider + version` keys the user dismissed (kept between runs). */
  dismissed: readonly string[];
  dismiss: (cli: UntestedCli) => void;
}

export const useCliNoticeStore = create<CliNoticeState>()((set, get) => ({
  dismissed: loadDismissedCliNotices(),
  dismiss: (cli) => {
    const key = cliNoticeKey(cli);
    if (get().dismissed.includes(key)) return;
    const dismissed = [...get().dismissed, key];
    set({ dismissed });
    saveDismissedCliNotices(dismissed);
  },
}));

/** Reads the dismissals from storage again, as a new run would (tests). */
export function reloadCliNotices(): void {
  useCliNoticeStore.setState({ dismissed: loadDismissedCliNotices() });
}
