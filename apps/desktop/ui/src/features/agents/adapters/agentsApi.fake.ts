import { act } from "@testing-library/react";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import { apiFake } from "@/shared/testing/mockApi";
import type * as AgentsApi from "./agentsApi";
import type { AgentsChange } from "../domain/types";

const agentsChanged = fakeEvent<AgentsChange>();

/**
 * The mock factory for `vi.mock("@/features/agents/adapters/agentsApi", …)`: no session has
 * subagents, transcripts can be watched, nothing changes until `emitAgentsChanged`; the rest are bare
 * mocks. Call `resetAgentsApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof AgentsApi>({
  listSessionAgents: () => Promise.resolve([]),
  watchAgentTranscript: () => Promise.resolve(),
  unwatchAgentTranscript: () => Promise.resolve(),
  onAgentsChanged: agentsChanged.listen,
});
export const mockAgentsApi = fake.mock;

/** The backend reports a session's subagents changed, inside `act`. */
export function emitAgentsChanged(payload: AgentsChange): void {
  act(() => {
    agentsChanged.emit(payload);
  });
}

/** Every call on its fake again, no listener (call in `beforeEach`). */
export function resetAgentsApiFake(): void {
  fake.reset();
  agentsChanged.reset();
}
