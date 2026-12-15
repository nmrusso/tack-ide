import { act, render, screen } from "@testing-library/react";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/changes/adapters/changesApi";
import * as windowApi from "@/features/changes/adapters/diffWindowApi";
import { changeSet, fileChange } from "@/features/changes/domain/changes.fixtures";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import { uncommittedDiff } from "@/features/changes/domain/diffSources";
import type { DiffWindowState } from "@/features/changes/domain/types";
import type { SessionView } from "@/features/sessions";
import { fakeDiffEditors } from "../../adapters/diffEditorFactory.fake";
import { DiffWindow } from "./DiffWindow";
import type { ChangesSlots, DiffBodyProps } from "./changesSlots";
import { alpha, emitProjectTrustChanged, resetProjectsApiFake, seedOpenProjects } from "@/features/projects/testing";
import { rejection } from "@/features/changes/domain/changes.fixtures";
import { useDiffWindowReview } from "../hooks/diffWindowReview";
import { settle } from "@/shared/testing/settle";

vi.mock("@/bindings", async () =>
  (await import("@/shared/testing/quietBackend")).quietBindings((await import("@/features/settings/testing")).appSettings()),
);
vi.mock("@/features/changes/adapters/changesApi");
vi.mock("@/features/changes/adapters/diffWindowApi");
vi.mock("../../adapters/diffEditorFactory", async () => {
  const fake = await import("../../adapters/diffEditorFactory.fake");
  return { createDiffEditor: fake.createFakeDiffEditor };
});

vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
const projectsApi = await vi.importMock<typeof import("@/features/projects/adapters/projectsApi")>("@/features/projects/adapters/projectsApi");

const source = uncommittedDiff(changeSet(), fileChange("src/app.ts", "modified"));
const session = {
  id: "s-1",
  projectId: "p-alpha",
  provider: "claude",
  name: "api",
  cwd: "/work/alpha",
  providerSessionId: null,
  status: { state: "running" },
  tabOrder: 0,
  terminalId: "t-1",
  launchOptions: { provider: "claude", permissionMode: "default", extraArgs: [] },
  dangerous: false,
} as SessionView;

/** The reviews' diff, as the workbench fills it: here it says whose work its comments would be about. */
function ReviewedStub({ source: shown }: DiffBodyProps) {
  const review = useDiffWindowReview();
  return <p>{`${shown.file.path} for ${review === undefined ? "the active session" : (review?.session.name ?? "nobody")}`}</p>;
}
const SLOTS: ChangesSlots = { Diff: ReviewedStub };

let sendState: (state: DiffWindowState) => void = () => undefined;
let mainClosed: () => void = () => undefined;

beforeEach(() => {
  fakeDiffEditors.length = 0;
  resetProjectsApiFake();
  vi.mocked(api.onChangesUpdated).mockResolvedValue(() => undefined);
  vi.mocked(api.readFileAtRevision).mockResolvedValue({ kind: "text", text: "x" });
  vi.mocked(windowApi.onDiffWindowState).mockImplementation((listener) => {
    sendState = listener;
    return Promise.resolve(() => undefined);
  });
  vi.mocked(windowApi.onMainWindowClosed).mockImplementation((listener) => {
    mainClosed = listener;
    return Promise.resolve(() => undefined);
  });
  vi.mocked(windowApi.announceDiffWindowReady).mockResolvedValue(undefined);
  vi.mocked(windowApi.closeThisWindow).mockResolvedValue(undefined);
  vi.mocked(windowApi.setThisWindowTitle).mockResolvedValue(undefined);
});

describe("the diff's own window", () => {
  it("asks for the diff once it listens, shows what the main window sends, titled after the file", async () => {
    render(
      <StrictMode>
        <DiffWindow slots={SLOTS} />
      </StrictMode>,
    );
    expect(screen.getByText("Waiting for the diff…")).toBeInTheDocument();
    await settle();
    expect(windowApi.announceDiffWindowReady).toHaveBeenCalled();

    act(() => {
      sendState({ source, mode: "unified", review: { session, subagent: null } });
    });
    await settle();

    expect(api.readFileAtRevision).toHaveBeenCalled();
    expect(useChangesStore.getState().diffMode).toBe("unified");
    expect(screen.getByRole("button", { name: "Wrap long lines" })).toBeInTheDocument();
    expect(windowApi.setThisWindowTitle).toHaveBeenLastCalledWith("Diff: src/app.ts");
    // Comments are the main window's active session's: its review slot is told so.
    expect(screen.getByText("src/app.ts for api")).toBeInTheDocument();
  });

  it("takes no comments with no active session in the main window, and says when no diff is open", async () => {
    render(<DiffWindow slots={SLOTS} />);
    await settle();
    act(() => {
      sendState({ source, mode: "split", review: null });
    });
    await settle();
    expect(screen.getByText("src/app.ts for nobody")).toBeInTheDocument();

    act(() => {
      sendState({ source: null, mode: "split", review: null });
    });
    await settle();
    expect(screen.getByText("No diff open. Pick a file in Changes, in the main window.")).toBeInTheDocument();
  });

  it("shows the plain diff when nothing fills its slots", async () => {
    render(<DiffWindow />);
    await settle();
    act(() => {
      sendState({ source, mode: "split", review: { session, subagent: null } });
    });
    await settle();
    expect(fakeDiffEditors.at(-1)?.options).toMatchObject({ original: "x", modified: "x", mode: "split" });
    expect(fakeDiffEditors.at(-1)?.options.annotations).toBeUndefined();
  });

  it("offers to trust the project by its name, and reads the diff again once it is trusted", async () => {
    vi.mocked(api.isChangesCommandError).mockReturnValue(true);
    seedOpenProjects([{ ...alpha, name: "Shop", trusted: false }]);
    vi.mocked(projectsApi.getFolderTrust).mockResolvedValue({ trusted: false, projectId: alpha.id });
    vi.mocked(api.readFileAtRevision).mockRejectedValue(rejection("needsTrust"));
    render(<DiffWindow />);
    await settle();
    act(() => {
      sendState({ source, mode: "split", review: null });
    });
    await settle();
    act(() => {
      screen.getByRole("button", { name: "Trust the project…" }).click();
    });
    expect(screen.getByRole("alertdialog", { name: "Trust Shop?" })).toBeInTheDocument();

    vi.mocked(projectsApi.getFolderTrust).mockResolvedValue({ trusted: true, projectId: alpha.id });
    vi.mocked(api.readFileAtRevision).mockResolvedValue({ kind: "text", text: "x" });
    emitProjectTrustChanged({ projectId: alpha.id, trusted: true });
    await settle();

    expect(fakeDiffEditors.at(-1)?.options).toMatchObject({ original: "x" });
  });

  it("closes with the main window", async () => {
    render(<DiffWindow />);
    await settle();
    act(() => {
      mainClosed();
    });
    expect(windowApi.closeThisWindow).toHaveBeenCalled();
  });
});
