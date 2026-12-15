import { create } from "zustand";
import type { ProviderView } from "@/bindings";
import { listProviders } from "@/features/providers/adapters/providersApi";

/** The agent CLIs as last detected (the new-session dialog, the sidebar's "+", the status bar). */
interface ProvidersState {
  /** `null` until the first detection answers. */
  providers: ProviderView[] | null;
  setProviders: (providers: ProviderView[]) => void;
}

export const useProvidersStore = create<ProvidersState>()((set) => ({
  providers: null,
  setProviders: (providers) => {
    set({ providers });
  },
}));

/** Detects the providers again (callers show the last result meanwhile); a failure keeps it. */
export async function loadProviders(): Promise<void> {
  const store = () => useProvidersStore.getState();
  try {
    store().setProviders(await listProviders());
  } catch (error) {
    console.warn("cannot list the providers", error);
    if (store().providers === null) store().setProviders([]);
  }
}
