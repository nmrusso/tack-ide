import { apiFake } from "@/shared/testing/mockApi";
import type * as ProvidersApi from "./providersApi";

/**
 * The mock factory for `vi.mock("@/features/providers/adapters/providersApi", …)`: no provider detected, no model known. Call
 * `resetProvidersApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof ProvidersApi>({
  listProviders: () => Promise.resolve([]),
  listProviderModels: () => Promise.resolve([]),
});
export const mockProvidersApi = fake.mock;
export const resetProvidersApiFake = fake.reset;
