import { commands, type ProviderKindView, type ProviderModelView, type ProviderView } from "@/bindings";

/**
 * Every provider (Claude, Codex) and whether it can start sessions. Detection runs `--version` on
 * each binary, so it may take a moment.
 */
export function listProviders(): Promise<ProviderView[]> {
  return commands.listProviders();
}

/**
 * The models to offer for a provider, in the order to show: Claude's documented aliases, the list
 * Codex keeps itself. May be empty (any model name can still be typed). No CLI runs.
 */
export function listProviderModels(provider: ProviderKindView): Promise<ProviderModelView[]> {
  return commands.listProviderModels({ provider });
}
