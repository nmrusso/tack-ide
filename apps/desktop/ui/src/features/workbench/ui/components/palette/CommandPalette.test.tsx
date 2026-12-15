import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useAgentsStore } from "@/features/agents";
import { agentRun } from "@/features/agents/testing";
import type { ProjectView } from "@/bindings";
import { catalogBackend, installFakeCatalog } from "@/features/catalog/testing";
import { openFile } from "@/features/files";
import { useProjectsStore, useWorkContextStore, useWorktreesStore, type ProjectWorktree } from "@/features/projects";
import { firstSessionOf, showProject, useSessionsStore, type SessionView } from "@/features/sessions";
import { i18n } from "@/shared/i18n";
import { useToastsStore } from "@/shared/state/toasts";
import {
  applyKeybindingOverrides,
  attachShortcutDispatcher,
  registerShortcutHandler,
  resetShortcutHandlers,
  resetShortcutOverrides,
} from "@/shared/shortcuts";
import { isDialogOpen } from "@/shared/state/overlays";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { CommandPalette } from "./CommandPalette";

vi.mock("@/features/catalog/adapters/catalogApi", async (importOriginal) =>
  (await import("@/features/catalog/adapters/catalogApi.fake")).mockCatalogApi(importOriginal),
);
vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/features/sessions/adapters/sessionsApi")>();
  return { ...actual, typeIntoSession: vi.fn(() => Promise.resolve()) };
});
vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/features/files/adapters/filesApi")>();
  return { isFilesCommandError: actual.isFilesCommandError, readFile: vi.fn() };
});

// The mocked adapters, as the factories above made them (to stub and inspect their calls).
const catalogApi = await vi.importMock<typeof import("@/features/catalog/adapters/catalogApi")>("@/features/catalog/adapters/catalogApi");
const sessionsApi = await vi.importMock<typeof import("@/features/sessions/adapters/sessionsApi")>("@/features/sessions/adapters/sessionsApi");
const filesApi = await vi.importMock<typeof import("@/features/files/adapters/filesApi")>("@/features/files/adapters/filesApi");

const alpha: ProjectView = { id: "p-alpha", name: "alpha", root: "/work/alpha", worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true };
const beta: ProjectView = { id: "p-beta", name: "beta", root: "/work/beta", worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true };

function session(id: string, name: string, overrides: Partial<SessionView> = {}): SessionView {
  return {
    id,
    projectId: alpha.id,
    provider: "claude",
    name,
    cwd: alpha.root,
    providerSessionId: null,
    status: { state: "idle" },
    tabOrder: 0,
    terminalId: `t-${id}`,
    launchOptions: { provider: "claude", permissionMode: "default", extraArgs: [] },
    dangerous: false,
    ...overrides,
  };
}

const worktree = (path: string, branch: string, isMain = false): ProjectWorktree => ({
  path,
  branch,
  head: "abc",
  isMain,
  locked: false,
  prunable: false,
});

let detach: () => void;

beforeEach(() => {
  // cmdk measures its list.
  installFakeResizeObserver();
  resetShortcutHandlers();
  detach = attachShortcutDispatcher();
  vi.mocked(filesApi.readFile).mockResolvedValue({ kind: "text", content: "x", version: { hash: "h", modifiedMs: 1 } });
  useProjectsStore.setState({ projects: [alpha, beta], activeProjectId: alpha.id, loaded: true });
  useSessionsStore.setState({
    sessions: [
      session("s-1", "build", { tabOrder: 0, status: { state: "working" } }),
      session("s-2", "docs", { tabOrder: 1, projectId: beta.id, cwd: beta.root }),
      session("s-3", "api", { tabOrder: 2, status: { state: "waiting", reason: "permission" } }),
    ],
    activeId: "s-1",
  });
  useWorktreesStore.setState({
    byProject: { [alpha.id]: [worktree(alpha.root, "main", true), worktree("/work/alpha/.worktrees/feat", "feat/login")] },
  });
});

afterEach(() => {
  detach();
  resetShortcutOverrides();
});

function renderPalette() {
  const user = userEvent.setup();
  render(
    <StrictMode>
      <CommandPalette />
    </StrictMode>,
  );
  return user;
}

async function openPalette(user: ReturnType<typeof userEvent.setup>) {
  await user.keyboard("{Control>}{Shift>}K{/Shift}{/Control}");
  return screen.getByRole("dialog", { name: "Command palette" });
}

const group = (palette: HTMLElement, name: string) =>
  within(palette).getByRole("group", { name });
const optionTexts = (element: HTMLElement) => within(element).getAllByRole("option").map((o) => o.textContent);

describe("command palette (Ctrl+Shift+K)", () => {
  it("lists sessions with the waiting ones first, then projects and worktrees", async () => {
    const user = renderPalette();

    const palette = await openPalette(user);

    // The same overlay as the file finder.
    expect(palette).toHaveAttribute("data-slot", "command-dialog");
    expect(within(palette).getByRole("combobox", { name: "Command palette" })).toHaveFocus();
    expect(optionTexts(group(palette, "Sessions"))).toEqual(["apialphaWaiting", "buildalpha", "docsbeta"]);
    expect(optionTexts(group(palette, "Projects"))).toEqual(["alpha/work/alpha", "beta/work/beta"]);
    expect(optionTexts(group(palette, "Worktrees"))).toEqual(["mainalpha", "feat/loginalpha"]);
  });

  it("a session whose subagent waits for the user is a waiting one", async () => {
    const run = agentRun({ id: "a1", sessionId: "s-2", status: { state: "waiting", since: 0 } });
    useAgentsStore.getState().apply({ change: "waiting", sessionId: "s-2", run });
    const user = renderPalette();

    const palette = await openPalette(user);

    const sessions = optionTexts(group(palette, "Sessions")).filter((text) => /alpha|beta/.test(text));
    expect(sessions).toEqual(["apialphaWaiting", "docsbetaWaiting", "buildalpha"]);
  });

  it("lists the actions someone handles, with their effective keys", async () => {
    registerShortcutHandler("plans.index", vi.fn());
    registerShortcutHandler("session.new", vi.fn());
    applyKeybindingOverrides({ "session.new": "Ctrl+Shift+Y" });
    const user = renderPalette();

    const palette = await openPalette(user);

    const actions = group(palette, "Actions");
    expect(optionTexts(actions)).toEqual(["New sessionCtrlShiftY", "Plans indexCtrlShiftL"]);
    expect(within(actions).getByLabelText("Ctrl+Shift+Y")).toBeInTheDocument();
  });

  it("Enter on a session jumps to it: it becomes the active one (its terminal takes the keyboard)", async () => {
    const user = renderPalette();
    await openPalette(user);
    const focusRequest = useSessionsStore.getState().focusRequest;

    await user.keyboard("docs{Enter}");

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(useSessionsStore.getState().activeId).toBe("s-2");
    expect(useSessionsStore.getState().focusRequest).toBeGreaterThan(focusRequest);
    expect(useProjectsStore.getState().activeProjectId).toBe(beta.id);
  });

  it("Enter on an action runs it", async () => {
    const plans = vi.fn();
    registerShortcutHandler("plans.index", plans);
    const user = renderPalette();
    await openPalette(user);

    await user.keyboard("plans index{Enter}");

    expect(plans).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("Enter on a worktree shows it; on a project, its first session takes over", async () => {
    const user = renderPalette();
    await openPalette(user);
    await user.keyboard("feat/login{Enter}");
    expect(useWorkContextStore.getState().pinned[alpha.id]?.path).toBe("/work/alpha/.worktrees/feat");

    await openPalette(user);
    await user.click(screen.getByRole("option", { name: /^beta/ }));
    expect(useSessionsStore.getState().activeId).toBe("s-2");
  });

  it("lists the open files, the shown one first, and opens the chosen one", async () => {
    await act(async () => {
      await openFile(alpha.root, "/work/alpha/src/a.ts");
      await openFile(alpha.root, "/work/alpha/src/b.ts");
      await openFile(alpha.root, "/work/alpha/src/a.ts");
    });
    const user = renderPalette();

    const palette = await openPalette(user);
    expect(optionTexts(group(palette, "Recent files"))).toEqual(["a.tsalpha", "b.tsalpha"]);

    await user.click(within(palette).getByRole("option", { name: /^b\.ts/ }));
    expect(optionTexts(group(await openPalette(user), "Recent files"))).toEqual(["b.tsalpha", "a.tsalpha"]);
  });

  it("counts as an open dialog while open (a sidebar menu closing leaves it the keyboard)", async () => {
    const user = renderPalette();
    expect(isDialogOpen()).toBe(false);

    await openPalette(user);
    expect(isDialogOpen()).toBe(true);

    await user.keyboard("{Escape}");
    expect(isDialogOpen()).toBe(false);
  });

  it("Esc closes it and the keyboard goes back to where it was; the shortcut toggles it", async () => {
    const user = renderPalette();
    const before = document.createElement("button");
    document.body.append(before);
    before.focus();

    await openPalette(user);
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(before).toHaveFocus();

    await openPalette(user);
    await user.keyboard("{Control>}{Shift>}K{/Shift}{/Control}");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(before).toHaveFocus();
    before.remove();
  });

  it("the arrows wrap around at the ends", async () => {
    const user = renderPalette();
    const palette = await openPalette(user);
    const options = within(palette).getAllByRole("option");
    expect(options[0]).toHaveAttribute("aria-selected", "true");

    await user.keyboard("{ArrowUp}");

    expect(options.at(-1)).toHaveAttribute("aria-selected", "true");
  });

  it("says when nothing matches, and speaks Spanish", async () => {
    await i18n.changeLanguage("es");
    const user = renderPalette();

    await user.keyboard("{Control>}{Shift>}K{/Shift}{/Control}");
    const palette = screen.getByRole("dialog", { name: "Paleta de comandos" });
    expect(group(palette, "Sesiones")).toHaveTextContent("En espera");
    await user.keyboard("zzzz");

    expect(within(palette).getByText("No hay coincidencias.")).toBeInTheDocument();
  });
});

describe("command palette: skills & commands", () => {
  beforeEach(() => {
    // The active session works in /work/alpha, the fake catalog's root.
    installFakeCatalog(catalogApi, catalogBackend());
  });

  it("lists the skills and commands of the active context, not the overridden ones nor agents", async () => {
    const user = renderPalette();
    const palette = await openPalette(user);

    const skills = await within(palette).findByRole("group", { name: "Skills & commands" });
    expect(optionTexts(skills)).toEqual([
      "/deployDeploy to stagingProject",
      "/reviewMy own review checklistUser",
      "/slack:standupWrite a standup updatePlugin slack",
      "/prompts:draftDraft a replyCodex",
    ]);
    expect(catalogApi.listCatalog).toHaveBeenCalledWith("/work/alpha");
  });

  it("Enter types the command into the active session and its terminal takes the keyboard", async () => {
    const user = renderPalette();
    await openPalette(user);
    await within(screen.getByRole("dialog")).findByRole("group", { name: "Skills & commands" });
    const focusRequest = useSessionsStore.getState().focusRequest;

    await user.keyboard("checklist{Enter}");

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(sessionsApi.typeIntoSession).toHaveBeenCalledWith("s-1", "/review ");
    await vi.waitFor(() => {
      expect(useSessionsStore.getState().focusRequest).toBeGreaterThan(focusRequest);
    });
  });

  it("says why when the active session cannot take it", async () => {
    const user = renderPalette();
    await openPalette(user);
    await within(screen.getByRole("dialog")).findByRole("group", { name: "Skills & commands" });

    await user.keyboard("draft a reply{Enter}");

    expect(sessionsApi.typeIntoSession).not.toHaveBeenCalled();
    expect(useToastsStore.getState().toasts.map((t) => t.message)).toEqual([
      "This is for Codex; the session runs Claude.",
    ]);
  });
});

describe("showing a project (the palette's projects)", () => {
  it("a project's first session is the first one the sidebar lists for it", () => {
    useProjectsStore.setState({ projects: [beta, alpha] });
    useSessionsStore.setState({
      sessions: [
        session("s-3", "api", { tabOrder: 2 }),
        session("s-2", "docs", { tabOrder: 5, projectId: beta.id, cwd: beta.root }),
        session("s-1", "build", { tabOrder: 4 }),
      ],
    });

    expect(firstSessionOf(alpha.id)?.id).toBe("s-3");
    expect(firstSessionOf(beta.id)?.id).toBe("s-2");
    expect(firstSessionOf("p-none")).toBeNull();
  });

  it("its first session takes the keyboard, even when another of its sessions is the active one", () => {
    useSessionsStore.setState({ activeId: "s-3" });
    const focusRequest = useSessionsStore.getState().focusRequest;

    showProject(alpha.id);

    expect(useSessionsStore.getState().activeId).toBe("s-1");
    expect(useSessionsStore.getState().focusRequest).toBeGreaterThan(focusRequest);
    expect(useProjectsStore.getState().activeProjectId).toBe(alpha.id);
  });

  it("a project without sessions just becomes the shown one", () => {
    const gamma: ProjectView = { ...beta, id: "p-gamma", name: "gamma", root: "/work/gamma" };
    useProjectsStore.setState({ projects: [alpha, beta, gamma] });

    showProject(gamma.id);

    expect(useProjectsStore.getState().activeProjectId).toBe(gamma.id);
    expect(useSessionsStore.getState().activeId).toBe("s-1");
  });
});
