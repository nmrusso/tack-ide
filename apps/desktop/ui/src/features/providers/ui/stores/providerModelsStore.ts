import { create } from "zustand";
import type { ProviderKindView, ProviderModelView } from "@/bindings";
import { listProviderModels } from "@/features/providers/adapters/providersApi";

interface ProviderModelsState {
  /** Each provider's models as last listed; none for a provider until the first answer. */
  models: Readonly<Partial<Record<ProviderKindView, readonly ProviderModelView[]>>>;
  setModels: (provider: ProviderKindView, models: readonly ProviderModelView[]) => void;
}

export const useProviderModelsStore = create<ProviderModelsState>()((set) => ({
  models: {},
  setModels: (provider, models) => {
    set((state) => ({ models: { ...state.models, [provider]: models } }));
  },
}));

/** Lists a provider's models again (the last ones show meanwhile); a failure keeps them. */
export async function loadProviderModels(provider: ProviderKindView): Promise<void> {
  try {
    useProviderModelsStore.getState().setModels(provider, await listProviderModels(provider));
  } catch (error) {
    console.warn("cannot list the provider's models", error);
  }
}
