import { apiFake } from "@/shared/testing/mockApi";
import type * as TerminalsApi from "./terminalsApi";

/**
 * The mock factory for `vi.mock("@/features/terminals/adapters/terminalsApi", …)`: writes and resizes are taken.
 * Call `resetTerminalsApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof TerminalsApi>({
  writeTerminal: () => Promise.resolve(),
  resizeTerminal: () => Promise.resolve(),
});
export const mockTerminalsApi = fake.mock;
export const resetTerminalsApiFake = fake.reset;
