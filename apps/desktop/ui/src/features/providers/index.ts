/**
 * Public API of the providers module (the agent CLIs), for other modules.
 *
 * - `useProvidersStore`: the providers as last detected (`null` until the first detection answers);
 *   `loadProviders()` detects them again.
 * - `UntestedCliIndicator` / `CliCompatibilityNote`: the status bar's warning about CLI versions the
 *   app was not tested with, and the note a provider shows about its own.
 * - `ModelSelect`: the model a CLI runs, from a list (Default, the provider's models, Other…).
 * - `ProviderIcon`: a provider's fixed icon (session rows, pane headers, dialogs).
 */
export { loadProviders, useProvidersStore } from "./ui/stores/providersStore";
export { UntestedCliIndicator } from "./ui/components/UntestedCliIndicator";
export { CliCompatibilityNote } from "./ui/components/CliCompatibilityNote";
export { ModelSelect } from "./ui/components/ModelSelect";
export { ProviderIcon } from "./ui/components/ProviderIcon";
