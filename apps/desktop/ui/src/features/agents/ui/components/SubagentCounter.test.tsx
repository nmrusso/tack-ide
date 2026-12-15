import { act, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/agents/adapters/agentsApi";
import { agentRun } from "@/features/agents/domain/agentRuns.fixtures";
import { useAgentsStore } from "@/features/agents/ui/stores/agentsStore";
import { SubagentCounter } from "./SubagentCounter";
import { flushPromises } from "@/shared/testing/settle";

vi.mock("@/features/agents/adapters/agentsApi");

async function renderCounter(sessionId = "s-1") {
  const view = render(<SubagentCounter sessionId={sessionId} />);
  await act(async () => {
    await flushPromises();
  });
  return view;
}

beforeEach(() => {
  vi.mocked(api.listSessionAgents).mockResolvedValue([]);
});

describe("SubagentCounter", () => {
  it("shows nothing while no subagent runs", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([agentRun({ id: "d", status: { state: "done" } })]);

    const { container } = await renderCounter();

    expect(api.listSessionAgents).toHaveBeenCalledWith("s-1");
    expect(container).toBeEmptyDOMElement();
  });

  it("counts the running subagents of its session", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([
      agentRun({ id: "a" }),
      agentRun({ id: "b" }),
      agentRun({ id: "d", status: { state: "done" } }),
    ]);

    await renderCounter();

    const counter = screen.getByRole("status", { name: "Subagents running: 2" });
    expect(counter).toHaveTextContent("2");
    expect(counter).toHaveAttribute("data-alert", "false");
  });

  it("says how many wait for the user, before any that stalled", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([
      agentRun({ id: "a", status: { state: "waiting", since: 0 } }),
      agentRun({ id: "b", status: { state: "silent", since: 0 } }),
      agentRun({ id: "c" }),
    ]);

    await renderCounter();

    const counter = screen.getByRole("status", { name: "Subagents running: 3. Waiting for you: 1. Stalled or silent: 1" });
    expect(counter.className).toMatch(/warning/);
  });

  it("turns to alert when one is stalled or silent, and follows live changes", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([agentRun({ id: "a" })]);
    await renderCounter();

    act(() => {
      useAgentsStore.getState().apply({
        change: "stalled",
        sessionId: "s-1",
        run: agentRun({ id: "a", status: { state: "silent", since: 0 } }),
      });
    });

    const counter = screen.getByRole("status", { name: "Subagents running: 1. Stalled or silent: 1" });
    expect(counter).toHaveAttribute("data-alert", "true");

    act(() => {
      useAgentsStore.getState().apply({
        change: "finished",
        sessionId: "s-1",
        run: agentRun({ id: "a", status: { state: "done" } }),
      });
    });

    expect(screen.queryByRole("status")).not.toBeInTheDocument();
  });
});
