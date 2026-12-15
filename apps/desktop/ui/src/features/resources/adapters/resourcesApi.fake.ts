import { vi } from "vitest";
import type * as ResourcesApi from "./resourcesApi";

/**
 * The mock factory for `vi.mock("@/features/resources/adapters/resourcesApi", …)`: watching and unwatching
 * resolve, no sample ever arrives until a test says otherwise. Never reads `/proc`.
 */
export function mockResourcesApi(): typeof ResourcesApi {
  return {
    watchResourceUsage: vi.fn(() => Promise.resolve()),
    unwatchResourceUsage: vi.fn(() => Promise.resolve()),
    onResourceUsageChanged: vi.fn(() => Promise.resolve(() => undefined)),
  };
}
