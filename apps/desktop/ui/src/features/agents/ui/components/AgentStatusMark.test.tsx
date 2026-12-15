import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { AgentRun } from "@/features/agents/domain/types";
import { AgentStatusMark } from "./AgentStatusMark";

type State = AgentRun["status"]["state"];
const STATES: readonly State[] = ["running", "waiting", "stalled", "silent", "done", "failed"];

/** A mark's shape: its markup without any color. */
function shapeOf(state: State): string {
  const { container } = render(<AgentStatusMark state={state} />);
  const mark = container.querySelector(`[data-agent-state=${state}]`);
  return (mark?.innerHTML ?? "").replace(/\b(?:text|bg|border|ring)-(?:sky|warning|success|destructive)[\w/-]*/g, "");
}

describe("AgentStatusMark", () => {
  it("gives each state its own shape, never only its color", () => {
    expect(new Set(STATES.map(shapeOf)).size).toBe(STATES.length);
  });

  it("pulses while it works, and waits with the ring a waiting session has", () => {
    const { container } = render(
      <>
        <AgentStatusMark state="running" />
        <AgentStatusMark state="waiting" />
      </>,
    );
    const [running, waiting] = container.querySelectorAll("[data-agent-state] > *");
    expect(running?.className).toMatch(/animate-pulse/);
    expect(running?.className).toMatch(/bg-sky-500/);
    expect(waiting?.className).toMatch(/bg-warning/);
    expect(waiting?.className).toMatch(/ring-/);
  });
});
