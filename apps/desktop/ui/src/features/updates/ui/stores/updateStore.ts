import { create } from "zustand";
import { createKeyedLoader, type LoadState } from "@/shared/lib/resource";
import * as api from "@/features/updates/adapters/updatesApi";
import type { AvailableUpdate } from "../../domain/types";
import { isBusy, isOpenToOffers, type UpdatePhase } from "../../domain/updatePhase";

interface UpdateState {
  /** The newer release found on this run; `null` while there is none. */
  update: AvailableUpdate | null;
  phase: UpdatePhase;
  /** The user chose Later: nothing shows again until the next start. */
  hidden: boolean;
  /** Where the run's check for a newer release stands; absent until asked. */
  checkState: LoadState | undefined;
  /** Takes a release found by the startup event or the check (ignored once an install started). */
  offer: (update: AvailableUpdate) => void;
  /** Asks the backend once per run (StrictMode mounts twice). */
  check: () => Promise<void>;
  install: () => Promise<void>;
  restart: () => Promise<void>;
  later: () => void;
}

/** The one thing checked: this run's newer release. */
const CHECK = "check";

export const useUpdateStore = create<UpdateState>()((set, get) => {
  const checker = createKeyedLoader<typeof CHECK, AvailableUpdate | null>({
    key: () => CHECK,
    fetch: () => api.checkForUpdate(),
    stateOf: () => get().checkState,
    onStart: () => {
      set({ checkState: "loading" });
    },
    onLoad: (_, update) => {
      set({ checkState: "loaded" });
      if (update) get().offer(update);
    },
    onFail: (_, error) => {
      set({ checkState: "failed" });
      // Updates off (a `.deb`, a local build) is the normal case, not a problem.
      if (api.isUpdateCommandError(error) && error.kind === "disabled") return;
      console.warn("cannot check for updates", error);
    },
  });
  return {
    update: null,
    phase: { kind: "offered" },
    hidden: false,
    checkState: undefined,
    offer: (update) => {
      const { update: current, phase } = get();
      if (!isOpenToOffers(phase) || current?.version === update.version) return;
      set({ update, phase: { kind: "offered" } });
    },
    check: () => checker.ensure(CHECK),
    install: async () => {
      const { update, phase } = get();
      if (!update || !isOpenToOffers(phase)) return;
      set({ phase: { kind: "installing", downloadedBytes: 0, totalBytes: null } });
      try {
        await api.installUpdate(({ downloadedBytes, totalBytes }) => {
          if (get().phase.kind !== "installing") return;
          set({ phase: { kind: "installing", downloadedBytes, totalBytes } });
        });
        set({ phase: { kind: "installed" } });
      } catch (error) {
        console.warn("cannot install the update", error);
        set({ phase: { kind: "installFailed", error: api.isUpdateCommandError(error) ? error.kind : "failed" } });
      }
    },
    restart: async () => {
      const { phase } = get();
      if (phase.kind !== "installed" && phase.kind !== "restartFailed") return;
      set({ phase: { kind: "restarting" } });
      try {
        await api.restartApp();
      } catch (error) {
        console.warn("cannot restart the app", error);
        set({ phase: { kind: "restartFailed" } });
      }
    },
    later: () => {
      if (isBusy(get().phase)) return;
      set({ hidden: true });
    },
  };
});
