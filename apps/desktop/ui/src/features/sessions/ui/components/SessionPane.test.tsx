import { act, render } from "@testing-library/react";
import { beforeEach, expect, it, vi } from "vitest";
import { openPrintedPath } from "@/features/documents";
import { FakePaneGrid, installFakePaneGrid } from "@/features/layout/testing";
import { resetTerminalPool, resetTerminalsApiFake } from "@/features/terminals/testing";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { session } from "../../domain/sessions.fixtures";
import { useSessionsStore } from "../stores/sessionsStore";
import { SessionPane } from "./SessionPane";

vi.mock("@/features/documents", () => ({ openPrintedPath: vi.fn(() => Promise.resolve()) }));
vi.mock("@/features/terminals/adapters/terminalsApi", async (importOriginal) =>
  (await import("@/features/terminals/adapters/terminalsApi.fake")).mockTerminalsApi(importOriginal),
);
vi.mock("@/features/terminals/adapters/xtermFactory", async () => (await import("@/features/terminals/adapters/xtermFactory.fake")).mockXtermFactory());

beforeEach(() => {
  resetTerminalsApiFake();
  resetTerminalPool();
  installFakePaneGrid();
  installFakeResizeObserver();
});

it("opens a path clicked in its terminal as printed, from the folder the session works in", () => {
  useSessionsStore.getState().upsert(session("a", { cwd: "/app", activeWorktree: "/app/.worktrees/x" }));
  const { container } = render(<FakePaneGrid projectId="p" sessions={["a"]} SessionPane={SessionPane} />);
  expect(openPrintedPath).not.toHaveBeenCalled();

  act(() => {
    container
      .querySelector("[data-session-pane=a]")
      ?.firstElementChild?.dispatchEvent(new CustomEvent("terminal-file", { bubbles: true, detail: "~/shots/a.png:3" }));
  });

  expect(openPrintedPath).toHaveBeenCalledExactlyOnceWith({ id: "a", root: "/app/.worktrees/x" }, "~/shots/a.png:3");
});
