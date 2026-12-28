import { act, fireEvent, render, waitFor } from "@testing-library/react";
import { beforeEach, expect, it, vi } from "vitest";
import { openPrintedPath } from "@/features/documents";
import { FakePaneGrid, installFakePaneGrid } from "@/features/layout/testing";
import { useProjectsStore } from "@/features/projects";
import { resetTerminalPool, resetTerminalsApiFake } from "@/features/terminals/testing";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { pngOf } from "@/shared/testing/pictures";
import { session } from "../../domain/sessions.fixtures";
import { useSessionsStore } from "../stores/sessionsStore";
import { SessionPane } from "./SessionPane";

vi.mock("@/features/documents", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/documents")>()),
  openPrintedPath: vi.fn(() => Promise.resolve()),
}));
const previewPrintedImage = vi.hoisted(() => vi.fn());
vi.mock("@/features/documents/adapters/documentsApi", async (importOriginal) => ({
  ...(await (await import("@/features/documents/adapters/documentsApi.fake")).mockDocumentsApi(importOriginal)),
  previewPrintedImage,
}));
vi.mock("@/features/documents/adapters/thumbnail", async () => (await import("@/features/documents/adapters/thumbnail.fake")).mockThumbnail());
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

it("shows the image at the path the mouse rests on, until the session's project is hidden; a click still opens it", async () => {
  previewPrintedImage.mockResolvedValue(pngOf());
  useProjectsStore.setState({ activeProjectId: "p" });
  useSessionsStore.getState().upsert(session("a", { projectId: "p", cwd: "/app", activeWorktree: "/app/.worktrees/x" }));
  const { container } = render(<FakePaneGrid projectId="p" sessions={["a"]} SessionPane={SessionPane} />);
  const terminal = container.querySelector("[data-session-pane=a]")?.firstElementChild ?? container;
  const preview = () => document.querySelector("[data-printed-image]");

  fireEvent.mouseMove(terminal, { clientX: 10, clientY: 10 });
  fireEvent(terminal, new CustomEvent("terminal-file-hover", { bubbles: true, detail: { uri: "shots/a.png" } }));
  await waitFor(() => { expect(preview()).not.toBeNull(); });
  // The file the click opens: the worktree's, never the main checkout's of the same name.
  expect(previewPrintedImage).toHaveBeenCalledExactlyOnceWith("a", "/app/.worktrees/x/shots/a.png");

  fireEvent(terminal, new CustomEvent("terminal-file", { bubbles: true, detail: "shots/a.png" }));
  expect(openPrintedPath).toHaveBeenLastCalledWith({ id: "a", root: "/app/.worktrees/x" }, "shots/a.png");
  expect(preview()).not.toBeNull();

  act(() => { useProjectsStore.setState({ activeProjectId: "other" }); });
  expect(preview()).toBeNull();
});
