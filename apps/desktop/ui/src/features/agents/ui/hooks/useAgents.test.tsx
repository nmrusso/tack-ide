import { act, renderHook } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/agents/adapters/agentsApi";
import type { AgentsChange } from "@/features/agents/domain/types";
import { agentRun } from "@/features/agents/domain/agentRuns.fixtures";
import { useAgentsStore } from "@/features/agents/ui/stores/agentsStore";
import { useAgents } from "./useAgents";
import { flushPromises } from "@/shared/testing/settle";

vi.mock("@/features/agents/adapters/agentsApi");

let agentsChanged: ((change: AgentsChange) => void) | undefined;
const unlisten = vi.fn();

async function mount() {
  const view = renderHook(() => {
    useAgents();
  });
  await act(async () => {
    await flushPromises();
  });
  return view;
}

beforeEach(() => {
  vi.mocked(api.onAgentsChanged).mockImplementation((listener) => {
    agentsChanged = listener;
    return Promise.resolve(unlisten);
  });
});

describe("useAgents", () => {
  it("feeds agents-changed into the store until unmounted", async () => {
    const view = await mount();

    act(() => {
      agentsChanged?.({ change: "started", sessionId: "s-1", run: agentRun({ id: "a" }) });
    });
    expect(useAgentsStore.getState().runs["s-1"]?.map((r) => r.id)).toEqual(["a"]);

    view.unmount();
    expect(unlisten).toHaveBeenCalled();
  });
});
