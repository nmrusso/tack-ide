import { useEffect } from "react";
import type { ProviderKindView, ProviderModelView } from "@/bindings";
import { loadProviderModels, useProviderModelsStore } from "../stores/providerModelsStore";

const NONE: readonly ProviderModelView[] = [];

/** The models to offer for `provider`: the last ones listed, listed again on mount. */
export function useProviderModels(provider: ProviderKindView): readonly ProviderModelView[] {
  const models = useProviderModelsStore((s) => s.models[provider]);
  useEffect(() => {
    void loadProviderModels(provider);
  }, [provider]);
  return models ?? NONE;
}
