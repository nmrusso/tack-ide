import { act, cleanup, render, screen, within } from "@testing-library/react";
import type userEvent from "@testing-library/user-event";
import { Command } from "cmdk";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Toaster } from "@/features/layout";
import { arrangeFakePanes, FakePaneGrid, installFakePaneGrid, paneContents } from "@/features/layout/testing";
import { useAgentsStore } from "@/features/agents";
import { agentRun } from "@/features/agents/testing";
import { ProjectList, useProjects, useWorktreesStore } from "@/features/projects";
import { alpha, resetProjectsApiFake, seedOpenProjects } from "@/features/projects/testing";
import { focusAfterMenu, SessionPane, sessionsOfProject, useSessions, useSessionsStore, type SessionView } from "@/features/sessions";
import * as setsApi from "@/features/session-sets/adapters/sessionSetsApi";
import type { SessionSetEntryRestore, SessionSetView } from "@/features/session-sets/domain/types";
import { emitSessionSetsChanged as setsChanged, resetSessionSetsApiFake } from "@/features/session-sets/adapters/sessionSetsApi.fake";
import {
  emitSessionChange as emit,
  resetRestoreApiFake,
  resetSessionsApiFake,
  seedOpenSessions,
  session as aSession,
} from "@/features/sessions/testing";
import { i18n } from "@/shared/i18n";
import { resetShortcutHandlers, resetShortcutOverrides } from "@/shared/shortcuts";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { paste } from "@/shared/testing/paste";
import { renderApp } from "@/shared/testing/renderApp";
import { resetStores } from "@/shared/testing/resetStores";
import { settle } from "@/shared/testing/settle";
import { useReviewsStore } from "@/features/reviews/testing";
import { fakeXterms, resetTerminalPool, resetTerminalsApiFake, type FakeXterm } from "@/features/terminals/testing";
import { RESUME_GRACE_MS } from "../actions/launchEntry";
import { requestSaveForLater } from "../actions/savedSessionActions";
import { useSessionSets } from "../hooks/useSessionSets";
import { SavedForLaterPaletteItems } from "./SavedForLaterPaletteItems";
import { SavedSessions } from "./SavedSessions";
import { SessionSetDialogs } from "./SessionSetDialogs";
import { SessionSetMenuItems } from "./SessionSetMenuItems";
import { SessionSetPaletteItems } from "./SessionSetPaletteItems";

/**
 * Session sets at their own boundary: their wiring (`useSessionSets`), each project's saved sets and
 * menu items (in the projects' list), the set dialogs and the palette's items, over the sessions
 * feature and faked adapters. The pane grid is the layout's fake (`installFakePaneGrid`): what a set
 * saves and restores is the arrangement the layout's ports carry (`arrangeFakePanes`).
 */

vi.mock("@/bindings", async () =>
  (await import("@/shared/testing/quietBackend")).quietBindings((await import("@/features/settings/testing")).appSettings()),
);
vi.mock("@/features/terminals/adapters/terminalsApi", async (importOriginal) =>
  (await import("@/features/terminals/adapters/terminalsApi.fake")).mockTerminalsApi(importOriginal),
);
vi.mock("@/features/providers/adapters/providersApi", async (importOriginal) => vi.mockObject(await importOriginal()));
vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) =>
  (await import("@/features/sessions/adapters/sessionsApi.fake")).mockSessionsApi(importOriginal),
);
vi.mock("@/features/sessions/adapters/restoreApi", async (importOriginal) =>
  (await import("@/features/sessions/adapters/restoreApi.fake")).mockRestoreApi(importOriginal),
);
vi.mock("@/features/session-sets/adapters/sessionSetsApi", async () =>
  (await import("@/features/session-sets/adapters/sessionSetsApi.fake")).mockSessionSetsApi(),
);
vi.mock("@/features/terminals/adapters/xtermFactory", async () => (await import("@/features/terminals/adapters/xtermFactory.fake")).mockXtermFactory());

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const providersApi = await vi.importMock<typeof import("@/features/providers/adapters/providersApi")>("@/features/providers/adapters/providersApi");
const restoreApi = await vi.importMock<typeof import("@/features/sessions/adapters/restoreApi")>("@/features/sessions/adapters/restoreApi");
const api = await vi.importMock<typeof import("@/features/sessions/adapters/sessionsApi")>("@/features/sessions/adapters/sessionsApi");

const HOUR = 3_600_000;

/** A session with its CLI conversation (`conv-<id>`), as a set saves it. */
function session(id: string, overrides: Partial<SessionView> = {}): SessionView {
  return aSession(id, { name: "Claude 1", providerSessionId: `conv-${id}`, ...overrides });
}

/** api (s-a), tests (s-b), both in alpha. */
const two = () => [session("s-a", { name: "api" }), session("s-b", { name: "tests", tabOrder: 1 })];

type SetView = SessionSetView;
type SetEntry = SetView["entries"][number];

function entry(slot: string, name: string, overrides: Partial<SetEntry> = {}): SetEntry {
  return {
    layoutSlot: slot,
    name,
    provider: "claude",
    launchOptions: { provider: "claude", permissionMode: "default", extraArgs: [] },
    dangerous: false,
    cwd: alpha.root,
    worktree: null,
    conversationId: `conv-${slot}`,
    sessionId: null,
    ...overrides,
  };
}

function setView(overrides: Partial<SetView> = {}): SetView {
  const entries = overrides.entries ?? [entry("s-a", "api"), entry("s-b", "tests")];
  return {
    id: "set-1",
    projectId: alpha.id,
    kind: "group",
    name: "auth refactor",
    createdAt: Date.now() - 2 * HOUR,
    updatedAt: Date.now() - 2 * HOUR,
    sessionCount: entries.length,
    entries,
    layoutJson: "null",
    ...overrides,
  };
}

/** A layout as the grid saves it: the sessions' panes side by side, the last one focused. */
function sideBySide(...sessionIds: string[]): string {
  const leaves = sessionIds.map((id, index) => ({
    type: "leaf",
    data: { views: [id], activeView: id, id: `saved-pane-${index}` },
    size: 400,
  }));
  const panels = Object.fromEntries(sessionIds.map((id) => [id, { id, contentComponent: "session", title: id }]));
  return JSON.stringify({
    grid: { root: { type: "branch", data: leaves, size: 600 }, width: 400 * sessionIds.length, height: 600, orientation: "HORIZONTAL" },
    panels,
    activeGroup: `saved-pane-${sessionIds.length - 1}`,
  });
}

/** What `listSessionSets` answers now. */
let savedSets: SetView[] = [];
/** The set the backend saved last. */
function firstSaved(): SetView {
  const [first] = savedSets;
  if (!first) throw new Error("no set saved");
  return first;
}
/** The names the backend gives the sessions a restore creates. */
const restoredNames = new Map<string, string>();

/** Every open session in its pane (their terminals mounted); the arrangement is `arrangeFakePanes`'. */
function SessionPanes() {
  const sessions = useSessionsStore((s) => s.sessions);
  return <FakePaneGrid projectId={alpha.id} sessions={sessions.map((open) => open.id)} SessionPane={SessionPane} />;
}

/** Session sets as the composition root and the workbench mount them, over the sessions feature. */
function SessionSets() {
  useProjects();
  useSessions();
  useSessionSets();
  return (
    <>
      <ProjectList
        renderContent={(project) => <SavedSessions project={project} />}
        renderMenuItems={(project) => <SessionSetMenuItems project={project} />}
        onMenuClosed={focusAfterMenu}
      />
      <SessionPanes />
      <SessionSetDialogs />
      <Toaster />
    </>
  );
}

async function openApp(open: { sessions?: SessionView[]; sets?: SetView[] } = {}) {
  seedOpenProjects([alpha]);
  const sessions = open.sessions ?? two();
  seedOpenSessions(sessions);
  savedSets = open.sets ?? [];
  // As the workbench starts: one pane, showing the project's first session.
  if (sessions[0]) arrangeFakePanes(alpha.id, JSON.parse(sideBySide(sessions[0].id)));
  return (await renderApp(SessionSets)).user;
}

/** The open projects, each with its saved sets (and its right-click menu). */
const sidebar = () => screen.getByRole("list", { name: "Open projects" });
/** The names of alpha's open sessions, as the sidebar orders them. */
const sessionItems = () => sessionsOfProject(alpha.id).map((open) => open.name);
const setsList = () => within(sidebar()).getByRole("list", { name: "Saved sets of alpha" });
const setRow = (name: string) => within(setsList()).getByRole("listitem", { name });
const toasts = () => screen.queryAllByRole("status").map((toast) => toast.textContent);
const contents = () => paneContents(alpha.id).map((pane) => pane.sessionId);

function xtermOf(sessionId: string): FakeXterm {
  const found = fakeXterms.find((x) => x.parent?.dataset.terminalKey === sessionId);
  if (!found) throw new Error(`no xterm shown for ${sessionId}`);
  return found;
}

async function projectMenu(user: ReturnType<typeof userEvent.setup>, item: string | RegExp) {
  await user.pointer({ keys: "[MouseRight]", target: within(sidebar()).getByRole("button", { name: "alpha" }) });
  await user.click(await screen.findByRole("menuitem", { name: item }));
  await settle();
}

async function expandSets(user: ReturnType<typeof userEvent.setup>) {
  await user.click(within(sidebar()).getByRole("button", { name: "Show the saved sets of alpha" }));
}

/** The backend answers a restore: each listed entry comes back as a new session. */
function restoreAnswers(set: SetView, entries: SessionSetEntryRestore[], forgotten = false) {
  for (const e of entries) {
    if (e.result === "failed") continue;
    restoredNames.set(e.sessionId, set.entries.find((x) => x.layoutSlot === e.layoutSlot)?.name ?? "");
  }
  vi.mocked(setsApi.restoreSessionSet).mockImplementation(() => {
    // As the backend keeps it: forgotten, or its entries held by the new sessions.
    const held = new Map(entries.flatMap((e) => (e.result === "failed" ? [] : [[e.layoutSlot, e.sessionId] as const])));
    savedSets = forgotten
      ? savedSets.filter((s) => s.id !== set.id)
      : savedSets.map((s) =>
          s.id === set.id ? { ...s, entries: s.entries.map((e) => ({ ...e, sessionId: held.get(e.layoutSlot) ?? null })) } : s,
        );
    return Promise.resolve({ setId: set.id, layoutJson: set.layoutJson, forgotten, entries });
  });
}

const resume = (slot: string, sessionId: string, cwdMissing = false): SessionSetEntryRestore => ({
  result: "resume",
  layoutSlot: slot,
  sessionId,
  cwd: alpha.root,
  cwdMissing,
});

beforeEach(() => {
  localStorage.clear();
  resetStores();
  resetTerminalPool();
  resetTerminalsApiFake();
  resetProjectsApiFake();
  resetSessionsApiFake();
  resetRestoreApiFake();
  resetSessionSetsApiFake();
  resetShortcutHandlers();
  restoredNames.clear();
  fakeXterms.length = 0;
  installFakeResizeObserver();
  installFakePaneGrid();

  vi.mocked(providersApi.listProviders).mockResolvedValue([]);
  // As the backend does: one set of kind `single`, under the session's name.
  vi.mocked(setsApi.saveSessionForLater).mockImplementation((sessionId) => {
    const name = useSessionsStore.getState().sessions.find((open) => open.id === sessionId)?.name ?? "";
    savedSets = [later({ id: "later-new", name, entries: [entry(sessionId, name, { sessionId })], updatedAt: Date.now() }), ...savedSets];
    return Promise.resolve(firstSaved());
  });
  vi.mocked(setsApi.deleteSessionSet).mockImplementation((setId) => {
    savedSets = savedSets.filter((set) => set.id !== setId);
    return Promise.resolve();
  });
  vi.mocked(setsApi.listSessionSets).mockImplementation(() => Promise.resolve(savedSets));
  vi.mocked(restoreApi.restoreSession).mockImplementation(({ sessionId }) =>
    Promise.resolve(session(sessionId, { name: restoredNames.get(sessionId) ?? "Claude 1", tabOrder: 5 })),
  );
  vi.mocked(api.restartSession).mockImplementation(({ sessionId }) =>
    Promise.resolve(session(sessionId, { name: restoredNames.get(sessionId) ?? "Claude 1", tabOrder: 5 })),
  );
});

afterEach(() => {
  resetShortcutOverrides();
  vi.restoreAllMocks();
  vi.clearAllMocks();
});

describe("saving a project's sessions as a set", () => {
  it("Save sessions as… (project menu) parks every open session under a name, with the panes as they are", async () => {
    const user = await openApp();
    arrangeFakePanes(alpha.id, JSON.parse(sideBySide("s-a", "s-b")));
    expect(contents()).toEqual(["s-a", "s-b"]);
    vi.mocked(setsApi.saveSessionSet).mockImplementation((request) => {
      savedSets = [setView({ name: request.name, layoutJson: request.layoutJson, updatedAt: Date.now() })];
      return Promise.resolve(firstSaved());
    });

    await projectMenu(user, "Save sessions as…");
    const dialog = screen.getByRole("dialog", { name: "Save sessions as a set" });
    expect(within(dialog).getByRole("textbox", { name: "Name" })).toHaveFocus();
    await paste(user, within(dialog).getByRole("textbox", { name: "Name" }), "  auth refactor ");
    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    await settle();

    const request = vi.mocked(setsApi.saveSessionSet).mock.calls[0]?.[0];
    expect(request).toEqual(expect.objectContaining({ projectId: alpha.id, name: "auth refactor", closeSessions: true }));
    const layout = JSON.parse(request?.layoutJson ?? "") as { panels: Record<string, unknown> };
    expect(Object.keys(layout.panels).sort()).toEqual(["s-a", "s-b"]);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(sessionItems()).toEqual([]);
    expect(toasts()).toContain("Saved “auth refactor” (2 sessions) and closed them.");
    await expandSets(user);
    expect(setRow("auth refactor")).toHaveTextContent("2 sessions");
  });

  it("Enter on Keep them open saves (it does not toggle it)", async () => {
    const user = await openApp();
    vi.mocked(setsApi.saveSessionSet).mockImplementation(() => {
      savedSets = [setView({ entries: [entry("s-a", "api", { sessionId: "s-a" })] })];
      return Promise.resolve(firstSaved());
    });

    await projectMenu(user, "Save sessions as…");
    const dialog = screen.getByRole("dialog", { name: "Save sessions as a set" });
    await user.type(within(dialog).getByRole("textbox", { name: "Name" }), "auth refactor");
    within(dialog).getByRole("checkbox", { name: "Keep them open" }).focus();
    await user.keyboard("{Enter}");
    await settle();

    expect(setsApi.saveSessionSet).toHaveBeenCalledWith(expect.objectContaining({ name: "auth refactor", closeSessions: true }));
  });

  it("Keep them open saves without closing them; the set is then the project's active one", async () => {
    const user = await openApp();
    vi.mocked(setsApi.saveSessionSet).mockImplementation((request) => {
      savedSets = [setView({ name: request.name, entries: [entry("s-a", "api", { sessionId: "s-a" }), entry("s-b", "tests", { sessionId: "s-b" })] })];
      return Promise.resolve(firstSaved());
    });

    await projectMenu(user, "Save sessions as…");
    const dialog = screen.getByRole("dialog", { name: "Save sessions as a set" });
    await user.type(within(dialog).getByRole("textbox", { name: "Name" }), "auth refactor");
    await user.click(within(dialog).getByRole("checkbox", { name: "Keep them open" }));
    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    await settle();

    expect(setsApi.saveSessionSet).toHaveBeenCalledWith(expect.objectContaining({ closeSessions: false }));
    expect(sessionItems()).toEqual(["api", "tests"]);
    expect(toasts()).toContain("Saved “auth refactor” (2 sessions).");
    await expandSets(user);
    expect(within(setRow("auth refactor")).getByText("Open")).toBeInTheDocument();
  });

  it("refuses an empty or too long name in the dialog without asking the backend", async () => {
    const user = await openApp();
    await projectMenu(user, "Save sessions as…");
    const dialog = screen.getByRole("dialog", { name: "Save sessions as a set" });

    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    expect(within(dialog).getByRole("alert")).toHaveTextContent("The name cannot be empty.");
    await paste(user, within(dialog).getByRole("textbox", { name: "Name" }), "x".repeat(61));
    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    expect(within(dialog).getByRole("alert")).toHaveTextContent("The name can have at most 60 characters.");
    expect(setsApi.saveSessionSet).not.toHaveBeenCalled();
  });

  it("Save current set, while a restored set is open, offers to update it or save a new one", async () => {
    const active = setView({ entries: [entry("old-a", "api", { sessionId: "s-a" }), entry("old-b", "tests", { sessionId: "s-b" })] });
    const user = await openApp({ sets: [active] });
    vi.mocked(setsApi.updateSessionSet).mockResolvedValue({ ...active, updatedAt: Date.now() });

    await projectMenu(user, "Save current set “auth refactor”…");
    const dialog = screen.getByRole("dialog", { name: "Save sessions as a set" });
    expect(within(dialog).getByRole("radio", { name: "Update “auth refactor”" })).toBeChecked();
    expect(within(dialog).queryByRole("textbox", { name: "Name" })).not.toBeInTheDocument();
    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    await settle();

    expect(setsApi.updateSessionSet).toHaveBeenCalledWith(expect.objectContaining({ setId: "set-1", closeSessions: true }));
    expect(setsApi.saveSessionSet).not.toHaveBeenCalled();
  });

  it("Enter on a choice saves: busy while it runs, a refusal keeps the dialog with why, then it closes", async () => {
    const active = setView({ entries: [entry("old-a", "api", { sessionId: "s-a" }), entry("old-b", "tests", { sessionId: "s-b" })] });
    const user = await openApp({ sets: [active] });
    let answer: (refused: boolean) => void = () => undefined;
    vi.mocked(setsApi.updateSessionSet).mockImplementation(
      () =>
        new Promise((resolve, reject) => {
          answer = (refused) => {
            if (refused) reject(new Error("disk full"));
            else resolve({ ...active, updatedAt: Date.now() });
          };
        }),
    );
    vi.spyOn(console, "warn").mockImplementation(() => undefined);

    await projectMenu(user, "Save current set “auth refactor”…");
    const dialog = screen.getByRole("dialog", { name: "Save sessions as a set" });
    within(dialog).getByRole("radio", { name: "Update “auth refactor”" }).focus();
    await user.keyboard("{Enter}");
    expect(within(dialog).getByRole("button", { name: "Saving…" })).toBeDisabled();

    answer(true);
    await settle();
    expect(within(dialog).getByRole("alert")).toHaveTextContent("Something went wrong. Try again.");
    expect(within(dialog).getByRole("button", { name: "Save" })).toBeEnabled();

    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    expect(within(dialog).queryByRole("alert")).not.toBeInTheDocument();
    answer(false);
    await settle();
    expect(setsApi.updateSessionSet).toHaveBeenCalledTimes(2);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("Save as new, while a set is open, names a new set", async () => {
    const active = setView({ entries: [entry("old-a", "api", { sessionId: "s-a" })] });
    const user = await openApp({ sets: [active] });
    vi.mocked(setsApi.saveSessionSet).mockResolvedValue(setView({ id: "set-2", name: "spike" }));

    await projectMenu(user, "Save current set “auth refactor”…");
    const dialog = screen.getByRole("dialog", { name: "Save sessions as a set" });
    await user.click(within(dialog).getByRole("radio", { name: "A new set" }));
    await user.type(within(dialog).getByRole("textbox", { name: "Name" }), "spike");
    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    await settle();

    expect(setsApi.saveSessionSet).toHaveBeenCalledWith(expect.objectContaining({ name: "spike" }));
    expect(setsApi.updateSessionSet).not.toHaveBeenCalled();
  });
});

describe("the sidebar's Saved sets", () => {
  it("is a folded group under the project: name, session count and saved date when unfolded", async () => {
    const user = await openApp({ sets: [setView(), setView({ id: "set-2", name: "spike", entries: [entry("x", "x")] })] });

    const toggle = within(sidebar()).getByRole("button", { name: "Show the saved sets of alpha" });
    expect(toggle).toHaveAttribute("aria-expanded", "false");
    expect(toggle).toHaveTextContent("Saved sets2");
    await expandSets(user);

    expect(within(setsList()).getAllByRole("listitem").map((row) => row.getAttribute("aria-label"))).toEqual(["auth refactor", "spike"]);
    const row = setRow("auth refactor");
    expect(row).toHaveTextContent("2 sessions");
    expect(row).toHaveTextContent("Saved 2 hours ago");
    expect(within(setRow("spike")).getByText("1 session")).toBeInTheDocument();
  });

  it("renames a set", async () => {
    const user = await openApp({ sets: [setView()] });
    vi.mocked(setsApi.renameSessionSet).mockResolvedValue(setView({ name: "auth v2" }));
    await expandSets(user);

    await user.click(within(setRow("auth refactor")).getByRole("button", { name: "Rename auth refactor" }));
    const dialog = screen.getByRole("dialog", { name: "Rename the set" });
    const field = within(dialog).getByRole("textbox", { name: "Name" });
    expect(field).toHaveValue("auth refactor");
    await user.clear(field);
    await user.type(field, "auth v2{Enter}");
    await settle();

    expect(setsApi.renameSessionSet).toHaveBeenCalledWith("set-1", "auth v2");
    expect(setRow("auth v2")).toBeInTheDocument();
  });

  it("deletes a set only once confirmed", async () => {
    const user = await openApp({ sets: [setView()] });
    vi.mocked(setsApi.deleteSessionSet).mockResolvedValue(undefined);
    await expandSets(user);

    await user.click(within(setRow("auth refactor")).getByRole("button", { name: "Delete auth refactor" }));
    let dialog = screen.getByRole("dialog", { name: "Delete “auth refactor”?" });
    expect(dialog).toHaveTextContent("The set and its 2 saved sessions go. Open sessions are not touched.");
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(setsApi.deleteSessionSet).not.toHaveBeenCalled();

    await user.click(within(setRow("auth refactor")).getByRole("button", { name: "Delete auth refactor" }));
    dialog = screen.getByRole("dialog", { name: "Delete “auth refactor”?" });
    await user.click(within(dialog).getByRole("button", { name: "Delete" }));
    await settle();

    expect(setsApi.deleteSessionSet).toHaveBeenCalledWith("set-1");
    expect(within(sidebar()).queryByRole("button", { name: "Show the saved sets of alpha" })).not.toBeInTheDocument();
  });

  it("follows session-sets-changed: the project's sets are listed again", async () => {
    await openApp();
    expect(within(sidebar()).queryByRole("button", { name: /saved sets/ })).not.toBeInTheDocument();

    savedSets = [setView()];
    setsChanged(alpha.id);
    await settle();

    expect(within(sidebar()).getByRole("button", { name: "Show the saved sets of alpha" })).toBeInTheDocument();
  });

  it("speaks Spanish", async () => {
    await i18n.changeLanguage("es");
    const user = await openApp({ sets: [setView()] });

    await user.click(within(screen.getByRole("list", { name: "Proyectos abiertos" })).getByRole("button", { name: "Mostrar los sets guardados de alpha" }));
    const row = within(screen.getByRole("list", { name: "Sets guardados de alpha" })).getByRole("listitem", { name: "auth refactor" });
    expect(row).toHaveTextContent("2 sesiones");
    expect(within(row).getByRole("button", { name: "Restaurar auth refactor" })).toBeInTheDocument();
  });
});

describe("restoring a set", () => {
  it("round trip: parked sessions come back resumed, in new sessions, panes as saved, the saved focus typing", async () => {
    const user = await openApp();
    arrangeFakePanes(alpha.id, JSON.parse(sideBySide("s-a", "s-b")));
    vi.mocked(setsApi.saveSessionSet).mockImplementation((request) => {
      savedSets = [setView({ name: request.name, layoutJson: request.layoutJson })];
      return Promise.resolve(firstSaved());
    });
    await projectMenu(user, "Save sessions as…");
    await user.type(screen.getByRole("textbox", { name: "Name" }), "auth refactor{Enter}");
    await settle();
    const saved = firstSaved();
    restoreAnswers(saved, [resume("s-a", "n-a"), resume("s-b", "n-b")]);
    fakeXterms.length = 0;

    await expandSets(user);
    await user.click(within(setRow("auth refactor")).getByRole("button", { name: "Restore auth refactor" }));
    await settle();

    expect(setsApi.restoreSessionSet).toHaveBeenCalledWith("set-1", false);
    expect(vi.mocked(restoreApi.restoreSession).mock.calls.map(([request]) => request.sessionId)).toEqual(["n-a", "n-b"]);
    expect(api.restartSession).not.toHaveBeenCalled();
    expect(sessionItems()).toEqual(["api", "tests"]);
    expect(contents()).toEqual(["n-a", "n-b"]);
    // The split left the focus in the second pane: it is the one typing again.
    expect(useSessionsStore.getState().activeId).toBe("n-b");
    expect(xtermOf("n-b").focus).toHaveBeenCalled();
    expect(toasts()).toContain("Restored “auth refactor”: 2 sessions.");
    // Not forgotten: still listed, and now the active set.
    expect(within(setRow("auth refactor")).getByText("Open")).toBeInTheDocument();
  });

  it("starts fresh what cannot resume, says where a folder is gone, and sums it up in one toast", async () => {
    const set = setView({
      entries: [entry("o-1", "api"), entry("o-2", "lint", { provider: "codex", conversationId: null }), entry("o-3", "docs"), entry("o-4", "ui")],
    });
    const user = await openApp({ sessions: [], sets: [set] });
    restoreAnswers(set, [
      resume("o-1", "n-1", true),
      { result: "fresh", layoutSlot: "o-2", sessionId: "n-2", cwd: alpha.root, cwdMissing: false },
      { result: "failed", layoutSlot: "o-3", error: "storage", message: "disk full" },
      resume("o-4", "n-4"),
    ]);
    vi.mocked(restoreApi.restoreSession).mockImplementation(({ sessionId }) =>
      sessionId === "n-4"
        ? Promise.reject(Object.assign(new Error("spawn failed"), { kind: "terminal" }))
        : Promise.resolve(session(sessionId, { name: restoredNames.get(sessionId) ?? "" })),
    );
    await expandSets(user);

    await user.click(within(setRow("auth refactor")).getByRole("button", { name: "Restore auth refactor" }));
    await settle();

    expect(vi.mocked(api.restartSession).mock.calls.map(([request]) => request.sessionId)).toEqual(["n-2", "n-4"]);
    expect(sessionItems()).toEqual(["api", "lint", "ui"]);
    const summary = screen.getAllByRole("status").find((toast) => toast.textContent.startsWith("Restored"));
    expect(summary).toHaveAttribute("data-tone", "warning");
    expect(summary?.textContent).toBe(
      [
        "Restored “auth refactor”: 3 sessions.",
        "api: its folder is gone, opened at the project root.",
        "lint: no conversation to resume, started a new one.",
        "docs: not restored. The change could not be saved. Try again.",
        "ui: its conversation could not be resumed, started a new one.",
      ].join("\n"),
    );
    expect(xtermOf("n-1").written()).toContain("Its folder is gone: opened at the project root (/work/alpha).");
  });

  it("a resumed CLI that ends with an error right away starts fresh, with a notice", async () => {
    const set = setView();
    const user = await openApp({ sessions: [], sets: [set] });
    restoreAnswers(set, [resume("s-a", "n-a"), resume("s-b", "n-b")]);
    await expandSets(user);
    await user.click(within(setRow("auth refactor")).getByRole("button", { name: "Restore auth refactor" }));
    await settle();
    expect(api.restartSession).not.toHaveBeenCalled();

    emit({ change: "statusChanged", sessionId: "n-a", status: { state: "exited", code: 1 } });
    await settle();

    expect(vi.mocked(api.restartSession).mock.calls.map(([request]) => request.sessionId)).toEqual(["n-a"]);
    expect(toasts()).toContain("api: its conversation could not be resumed, started a new one.");
    expect(xtermOf("n-a").written()).toContain("The conversation could not be resumed: started a new one.");
  });

  it("a CLI that ends later than the grace period is left alone", async () => {
    const set = setView();
    const user = await openApp({ sessions: [], sets: [set] });
    restoreAnswers(set, [resume("s-a", "n-a")]);
    await expandSets(user);
    await user.click(within(setRow("auth refactor")).getByRole("button", { name: "Restore auth refactor" }));
    await settle();
    const later = Date.now() + RESUME_GRACE_MS + 1;
    vi.spyOn(Date, "now").mockReturnValue(later);

    emit({ change: "statusChanged", sessionId: "n-a", status: { state: "exited", code: 1 } });

    expect(api.restartSession).not.toHaveBeenCalled();
  });

  it("with sessions open, asks first; Close them closes them before restoring", async () => {
    const set = setView({ entries: [entry("o-1", "spike")] });
    const user = await openApp({ sets: [set] });
    restoreAnswers(set, [resume("o-1", "n-1")]);
    await expandSets(user);

    await user.click(within(setRow("auth refactor")).getByRole("button", { name: "Restore auth refactor" }));
    const dialog = screen.getByRole("dialog", { name: "Restore “auth refactor”" });
    expect(dialog).toHaveTextContent("alpha has 2 open sessions. What happens to them first?");
    expect(setsApi.restoreSessionSet).not.toHaveBeenCalled();
    await user.click(within(dialog).getByRole("radio", { name: "Close them" }));
    await user.click(within(dialog).getByRole("button", { name: "Restore" }));
    await settle();

    expect(vi.mocked(api.closeSession).mock.calls.map(([id]) => id)).toEqual(["s-a", "s-b"]);
    expect(setsApi.restoreSessionSet).toHaveBeenCalledWith("set-1", false);
    expect(sessionItems()).toEqual(["spike"]);
    // Saved without an arrangement: the grid keeps its own and shows the restored session, focused.
    expect(useSessionsStore.getState().activeId).toBe("n-1");
    expect(xtermOf("n-1").focus).toHaveBeenCalled();
  });

  it("Keep them open alongside restores next to the open sessions", async () => {
    const set = setView({ entries: [entry("o-1", "spike")] });
    const user = await openApp({ sets: [set] });
    restoreAnswers(set, [resume("o-1", "n-1")]);
    await expandSets(user);

    await user.click(within(setRow("auth refactor")).getByRole("button", { name: "Restore auth refactor" }));
    const dialog = screen.getByRole("dialog", { name: "Restore “auth refactor”" });
    await user.click(within(dialog).getByRole("radio", { name: "Keep them open alongside" }));
    await user.click(within(dialog).getByRole("button", { name: "Restore" }));
    await settle();

    expect(api.closeSession).not.toHaveBeenCalled();
    expect(sessionItems()).toEqual(["api", "tests", "spike"]);
    // The open session keeps its pane; the restored one gets its own beside it.
    expect(contents()).toEqual(["s-a", "n-1"]);
    expect(useSessionsStore.getState().activeId).toBe("n-1");
    expect(xtermOf("n-1").focus).toHaveBeenCalled();
  });

  it("Keep them open alongside adds the set's saved arrangement beside the current panes", async () => {
    const set = setView({ entries: [entry("o-1", "spike"), entry("o-2", "docs")], layoutJson: sideBySide("o-1", "o-2") });
    const user = await openApp({ sets: [set] });
    arrangeFakePanes(alpha.id, JSON.parse(sideBySide("s-a", "s-b")));
    expect(contents()).toEqual(["s-a", "s-b"]);
    restoreAnswers(set, [resume("o-1", "n-1"), resume("o-2", "n-2")]);
    await expandSets(user);

    await user.click(within(setRow("auth refactor")).getByRole("button", { name: "Restore auth refactor" }));
    const dialog = screen.getByRole("dialog", { name: "Restore “auth refactor”" });
    await user.click(within(dialog).getByRole("radio", { name: "Keep them open alongside" }));
    await user.click(within(dialog).getByRole("button", { name: "Restore" }));
    await settle();

    expect(contents()).toEqual(["s-a", "s-b", "n-1", "n-2"]);
    // The set's focused pane takes the keyboard.
    expect(useSessionsStore.getState().activeId).toBe("n-2");
    expect(xtermOf("n-2").focus).toHaveBeenCalled();
  });

  it("Close them replaces the arrangement with the set's", async () => {
    const set = setView({ entries: [entry("o-1", "spike"), entry("o-2", "docs")], layoutJson: sideBySide("o-1", "o-2") });
    const user = await openApp({ sets: [set] });
    arrangeFakePanes(alpha.id, JSON.parse(sideBySide("s-a", "s-b")));
    restoreAnswers(set, [resume("o-1", "n-1"), resume("o-2", "n-2")]);
    await expandSets(user);

    await user.click(within(setRow("auth refactor")).getByRole("button", { name: "Restore auth refactor" }));
    const dialog = screen.getByRole("dialog", { name: "Restore “auth refactor”" });
    await user.click(within(dialog).getByRole("radio", { name: "Close them" }));
    await user.click(within(dialog).getByRole("button", { name: "Restore" }));
    await settle();

    expect(contents()).toEqual(["n-1", "n-2"]);
  });

  it("Save them as a new set first parks them under a name, then restores", async () => {
    const set = setView({ entries: [entry("o-1", "spike")] });
    const user = await openApp({ sets: [set] });
    restoreAnswers(set, [resume("o-1", "n-1")]);
    vi.mocked(setsApi.saveSessionSet).mockResolvedValue(setView({ id: "set-2", name: "before" }));
    await expandSets(user);

    await user.click(within(setRow("auth refactor")).getByRole("button", { name: "Restore auth refactor" }));
    const dialog = screen.getByRole("dialog", { name: "Restore “auth refactor”" });
    expect(within(dialog).getByRole("radio", { name: "Save them as a new set first" })).toBeChecked();
    await user.type(within(dialog).getByRole("textbox", { name: "Name of the new set" }), "before");
    await user.click(within(dialog).getByRole("button", { name: "Restore" }));
    await settle();

    expect(setsApi.saveSessionSet).toHaveBeenCalledWith(expect.objectContaining({ name: "before", closeSessions: true }));
    expect(vi.mocked(setsApi.saveSessionSet).mock.invocationCallOrder[0]).toBeLessThan(
      vi.mocked(setsApi.restoreSessionSet).mock.invocationCallOrder[0] ?? 0,
    );
    expect(sessionItems()).toEqual(["spike"]);
  });

  it("Restore and forget (the set's menu) deletes the set once restored", async () => {
    const set = setView({ entries: [entry("o-1", "spike")] });
    const user = await openApp({ sessions: [], sets: [set] });
    restoreAnswers(set, [resume("o-1", "n-1")], true);
    await expandSets(user);

    await user.pointer({ keys: "[MouseRight]", target: within(setRow("auth refactor")).getByText("auth refactor") });
    await user.click(await screen.findByRole("menuitem", { name: "Restore and forget" }));
    await settle();

    expect(setsApi.restoreSessionSet).toHaveBeenCalledWith("set-1", true);
    expect(within(sidebar()).queryByRole("button", { name: "Show the saved sets of alpha" })).not.toBeInTheDocument();
    expect(toasts()).toContain("Restored “auth refactor” (1 session) and forgot the set.");
  });
});

/** The palette with the items of session sets and of sessions saved for later. */
async function openPalette() {
  const choose = (run: () => void) => {
    run();
  };
  render(
    <StrictMode>
      <Command label="Command palette">
        <Command.List>
          <SavedForLaterPaletteItems choose={choose} />
          <SessionSetPaletteItems choose={choose} />
        </Command.List>
      </Command>
    </StrictMode>,
  );
  await settle();
}

describe("the palette", () => {
  it("lists Save sessions as… and Restore for each saved set", async () => {
    const set = setView({ entries: [entry("o-1", "spike")] });
    const user = await openApp({ sets: [set] });
    restoreAnswers(set, [resume("o-1", "n-1")]);
    await openPalette();

    const group = screen.getByRole("group", { name: "Session sets" });
    expect(within(group).getAllByRole("option").map((o) => o.textContent)).toEqual([
      "Save the sessions of alpha as…",
      "Restore “auth refactor”alpha",
    ]);

    await user.click(within(group).getByRole("option", { name: /Restore “auth refactor”/ }));
    await settle();
    expect(screen.getByRole("dialog", { name: "Restore “auth refactor”" })).toBeInTheDocument();
  });

  it("saves the active session for later, and opens a saved one whatever set shares its name", async () => {
    const user = await openApp({ sets: [later({ name: "auth refactor" }), setView()] });
    restoreAnswers(later(), [resume("o-1", "n-1")]);
    useSessionsStore.getState().activate("s-a");
    await openPalette();

    const group = screen.getByRole("group", { name: "Saved for later" });
    expect(within(group).getAllByRole("option").map((o) => o.textContent)).toEqual([
      "Save “api” for later",
      "Open “auth refactor”, saved for lateralpha",
    ]);
    expect(within(screen.getByRole("group", { name: "Session sets" })).getAllByRole("option", { name: /auth refactor/ })).toHaveLength(1);

    await user.click(within(group).getByRole("option", { name: "Save “api” for later" }));
    await settle();
    expect(setsApi.saveSessionForLater).toHaveBeenCalledWith("s-a");

    await user.click(within(group).getByRole("option", { name: /Open “auth refactor”/ }));
    await settle();
    expect(setsApi.restoreSessionSet).toHaveBeenCalledWith("later-1", false);
  });
});

/** One session saved for later (`spike`, conversation `conv-o-1`). */
function later(overrides: Partial<SetView> = {}): SetView {
  return setView({ id: "later-1", kind: "single", name: "spike", entries: [entry("o-1", "spike")], ...overrides });
}

const worktree = (path: string, branch: string, isMain = false) => ({
  path,
  branch,
  head: null,
  isMain,
  locked: false,
  prunable: false,
});

const laterList = () => within(sidebar()).getByRole("list", { name: "Sessions of alpha saved for later" });
const savedNames = () =>
  within(sidebar())
    .queryAllByRole("list", { name: "Sessions of alpha saved for later" })
    .flatMap((list) => within(list).getAllByRole("button").map((row) => row.getAttribute("aria-label")));
const toastSaying = (text: string) => {
  const toast = screen.getAllByRole("status").find((shown) => shown.textContent.includes(text));
  if (!toast) throw new Error(`no toast says ${text}`);
  return toast;
};

/** The session of `later()` as its restore brings it back: running, its conversation bound. */
const backAs = (id: string, overrides: Partial<SessionView> = {}) =>
  session(id, { name: "spike", tabOrder: 5, providerSessionId: "conv-o-1", ...overrides });

async function saveLater(sessionId: string) {
  act(() => {
    requestSaveForLater(sessionId);
  });
  await settle();
}

describe("saving one session for later", () => {
  it("saves and closes that session only, without asking, and lists it under its project (S17)", async () => {
    await openApp();

    await saveLater("s-b");

    expect(setsApi.saveSessionForLater).toHaveBeenCalledWith("s-b");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(sessionItems()).toEqual(["api"]);
    expect(savedNames()).toEqual(["Open tests"]);
    expect(within(sidebar()).getByRole("button", { name: "Hide the sessions of alpha saved for later" })).toHaveTextContent(
      "Saved for later1",
    );
    expect(within(sidebar()).queryByRole("button", { name: /saved sets/ })).not.toBeInTheDocument();
    expect(toasts()).toContain("Saved “tests” for later and closed it.Undo");
  });

  it("Undo opens it again and takes it off the list", async () => {
    const user = await openApp();
    await saveLater("s-b");
    const saved = firstSaved();
    restoreAnswers(saved, [resume("s-b", "s-b")]);
    vi.mocked(restoreApi.restoreSession).mockResolvedValue(
      session("s-b", { name: "tests", tabOrder: 5, status: { state: "idle" } }),
    );

    await user.click(within(toastSaying("Saved “tests”")).getByRole("button", { name: "Undo" }));
    await settle();

    expect(sessionItems()).toEqual(["api", "tests"]);
    expect(useSessionsStore.getState().activeId).toBe("s-b");
    expect(savedNames()).toEqual([]);
    expect(toasts()).toEqual([]);
  });

  it.each([
    [{ state: "working" }, /It is working: saving stops it/],
    [{ state: "waiting", reason: "permission" }, /It waits for you: saving stops it/],
  ] as const)("asks first when it is %o", async (status, warning) => {
    const user = await openApp({ sessions: [session("s-a", { name: "api", status })] });

    await saveLater("s-a");
    const dialog = screen.getByRole("dialog", { name: "Save “api” for later?" });
    expect(dialog).toHaveTextContent(warning);
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(setsApi.saveSessionForLater).not.toHaveBeenCalled();
    expect(sessionItems()).toEqual(["api"]);

    await saveLater("s-a");
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Save for later" }));
    await settle();
    expect(setsApi.saveSessionForLater).toHaveBeenCalledWith("s-a");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(sessionItems()).toEqual([]);
  });

  it("asks first while a subagent of it works, though the session itself is idle", async () => {
    await openApp({ sessions: [session("s-a", { name: "api", status: { state: "idle" } })] });
    useAgentsStore.setState({ runs: { "s-a": [agentRun({ id: "run-1", sessionId: "s-a" })] } });

    await saveLater("s-a");

    expect(screen.getByRole("dialog", { name: "Save “api” for later?" })).toHaveTextContent(/It is working/);
  });

  it("says a Codex session has no conversation to resume yet, before closing it", async () => {
    await openApp({ sessions: [session("s-a", { name: "api", provider: "codex", providerSessionId: null })] });

    await saveLater("s-a");

    expect(screen.getByRole("dialog", { name: "Save “api” for later?" })).toHaveTextContent(
      "It has no conversation to resume yet: opened again, it starts a new one.",
    );
    expect(setsApi.saveSessionForLater).not.toHaveBeenCalled();
  });

  it("asks first when a review comment on its work is being written", async () => {
    await openApp();
    useReviewsStore.getState().openComposer(
      { sessionId: "s-a", worktreePath: alpha.root },
      { file: "a.ts", side: "new", startLine: 1, endLine: 1, snippet: "a" },
    );

    await saveLater("s-a");

    expect(screen.getByRole("dialog", { name: "Save “api” for later?" })).toHaveTextContent(/a review comment on its work/);
  });

  it("when it cannot be saved, says why and leaves the session open", async () => {
    await openApp();
    vi.mocked(setsApi.saveSessionForLater).mockRejectedValue(Object.assign(new Error("read only"), { kind: "storageReadOnly" }));

    await saveLater("s-b");

    expect(sessionItems()).toEqual(["api", "tests"]);
    expect(savedNames()).toEqual([]);
    expect(toastSaying("Could not save “tests” for later: it stays open.")).toHaveAttribute("data-tone", "warning");
  });
});

describe("the sidebar's Saved for later", () => {
  it("lists each one, most recent first, with when it was saved and its worktree, apart from a set of the same name", async () => {
    const user = await openApp({
      sets: [
        later({ updatedAt: Date.now() - HOUR }),
        setView({ name: "spike" }),
        later({ id: "later-2", name: "docs", entries: [entry("o-2", "docs", { provider: "codex", cwd: "/work/alpha-wt" })] }),
      ],
    });

    act(() => {
      useWorktreesStore.setState({
        byProject: {
          [alpha.id]: [worktree(alpha.root, "main", true), worktree("/work/alpha-wt", "try-it")],
        },
      });
    });

    expect(savedNames()).toEqual(["Open spike", "Open docs"]);
    const docs = within(laterList()).getByRole("button", { name: "Open docs" });
    expect(docs).toHaveTextContent(/docs.*try-it.*2h ago/);
    expect(within(laterList()).getByRole("button", { name: "Open spike" })).toHaveTextContent(/spike.*1h ago/);
    await expandSets(user);
    expect(within(setsList()).getAllByRole("listitem")).toHaveLength(1);
  });

  it("remembers that it was folded", async () => {
    const user = await openApp({ sets: [later()] });
    await user.click(within(sidebar()).getByRole("button", { name: "Hide the sessions of alpha saved for later" }));
    expect(savedNames()).toEqual([]);

    cleanup();
    await openApp({ sets: [later()] });

    expect(within(sidebar()).getByRole("button", { name: "Show the sessions of alpha saved for later" })).toHaveAttribute(
      "aria-expanded",
      "false",
    );
  });

  it("renames one, and deletes it only once confirmed, from its menu", async () => {
    const user = await openApp({ sets: [later()] });
    vi.mocked(setsApi.renameSessionSet).mockResolvedValue(later({ name: "probe" }));
    vi.mocked(setsApi.deleteSessionSet).mockResolvedValue(undefined);
    const menu = async (item: string) => {
      await user.pointer({ keys: "[MouseRight]", target: within(laterList()).getByRole("button") });
      await user.click(await screen.findByRole("menuitem", { name: item }));
      await settle();
    };

    await menu("Rename…");
    const field = within(screen.getByRole("dialog", { name: "Rename the saved session" })).getByRole("textbox", { name: "Name" });
    await user.clear(field);
    await user.type(field, "probe{Enter}");
    await settle();
    expect(setsApi.renameSessionSet).toHaveBeenCalledWith("later-1", "probe");
    expect(savedNames()).toEqual(["Open probe"]);

    await menu("Delete…");
    const dialog = screen.getByRole("dialog", { name: "Delete “probe”?" });
    expect(dialog).toHaveTextContent("Its conversation stays in the CLI's own history.");
    expect(setsApi.deleteSessionSet).not.toHaveBeenCalled();
    await user.click(within(dialog).getByRole("button", { name: "Delete" }));
    await settle();
    expect(setsApi.deleteSessionSet).toHaveBeenCalledWith("later-1");
    expect(savedNames()).toEqual([]);
  });

  it("is in no set's way: Save current set is not offered for it", async () => {
    const user = await openApp({ sets: [later({ entries: [entry("o-1", "spike", { sessionId: "s-a" })] })] });

    await user.pointer({ keys: "[MouseRight]", target: within(sidebar()).getByRole("button", { name: "alpha" }) });

    expect(await screen.findByRole("menuitem", { name: "Save sessions as…" })).toBeInTheDocument();
    expect(screen.queryByRole("menuitem", { name: /Save current set/ })).not.toBeInTheDocument();
  });

  it("speaks Spanish", async () => {
    await i18n.changeLanguage("es");
    await openApp({ sets: [later()] });

    const list = within(screen.getByRole("list", { name: "Proyectos abiertos" }));
    expect(list.getByRole("button", { name: "Ocultar las sesiones de alpha guardadas para después" })).toHaveTextContent(
      "Guardadas para después1",
    );
    expect(list.getByRole("button", { name: "Abrir spike" })).toBeInTheDocument();
  });
});

describe("opening a session saved for later", () => {
  const openIt = async (user: ReturnType<typeof userEvent.setup>) => {
    await user.click(within(laterList()).getByRole("button", { name: "Open spike" }));
    await settle();
  };

  it("Enter brings it back alone, resumed and selected, and it leaves the list once it is there (S18)", async () => {
    const user = await openApp({ sets: [later()] });
    restoreAnswers(later(), [resume("o-1", "n-1")]);
    vi.mocked(restoreApi.restoreSession).mockResolvedValue(backAs("n-1", { status: { state: "running" } }));

    within(laterList()).getByRole("button", { name: "Open spike" }).focus();
    await user.keyboard("{Enter}");
    await settle();

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(setsApi.restoreSessionSet).toHaveBeenCalledWith("later-1", false);
    expect(sessionItems()).toEqual(["api", "tests", "spike"]);
    expect(api.closeSession).not.toHaveBeenCalled();
    expect(useSessionsStore.getState().activeId).toBe("n-1");
    // Not back for sure yet: still saved, and a second click does nothing.
    expect(within(laterList()).getByRole("button", { name: "Open spike" })).toHaveTextContent("Opening…");
    await openIt(user);
    expect(setsApi.restoreSessionSet).toHaveBeenCalledTimes(1);
    expect(setsApi.deleteSessionSet).not.toHaveBeenCalled();

    emit({ change: "statusChanged", sessionId: "n-1", status: { state: "idle" } });
    await settle();

    expect(setsApi.deleteSessionSet).toHaveBeenCalledWith("later-1");
    expect(savedNames()).toEqual([]);
    expect(api.restartSession).not.toHaveBeenCalled();
    expect(toasts()).toEqual([]);
  });

  it("one whose conversation cannot be resumed starts a new one, says so, and stays saved", async () => {
    const user = await openApp({ sets: [later()] });
    restoreAnswers(later(), [resume("o-1", "n-1", true)]);
    vi.mocked(restoreApi.restoreSession).mockResolvedValue(backAs("n-1", { status: { state: "running" } }));
    vi.mocked(api.restartSession).mockResolvedValue(backAs("n-1", { providerSessionId: "conv-new" }));
    await openIt(user);
    expect(toasts()).toContain("spike: its folder is gone, opened at the project root.");

    emit({ change: "statusChanged", sessionId: "n-1", status: { state: "exited", code: 1 } });
    await settle();

    expect(api.restartSession).toHaveBeenCalledWith(expect.objectContaining({ sessionId: "n-1" }), expect.anything());
    expect(toasts()).toContain(
      "spike: its conversation could not be resumed, started a new one.\nIt is still saved for later.",
    );
    expect(setsApi.deleteSessionSet).not.toHaveBeenCalled();
    expect(savedNames()).toEqual(["Open spike"]);
  });

  it("when its CLI cannot start at all, closes what it opened, says why and stays saved", async () => {
    const user = await openApp({ sets: [later()] });
    restoreAnswers(later(), [resume("o-1", "n-1")]);
    const failed = backAs("n-1", { status: { state: "failed", failure: { kind: "spawnFailed", reason: "no" } } });
    vi.mocked(restoreApi.restoreSession).mockResolvedValue(failed);
    vi.mocked(api.restartSession).mockResolvedValue(failed);

    await openIt(user);

    expect(api.closeSession).toHaveBeenCalledWith("n-1");
    expect(sessionItems()).toEqual(["api", "tests"]);
    expect(savedNames()).toEqual(["Open spike"]);
    expect(toastSaying("Could not open “spike”. It could not start: its CLI could not be started.")).toHaveTextContent(
      "It is still saved for later.",
    );
  });

  it("when the backend refuses, says why and stays saved", async () => {
    const user = await openApp({ sets: [later()] });
    vi.mocked(setsApi.restoreSessionSet).mockRejectedValue(Object.assign(new Error("read only"), { kind: "storageReadOnly" }));

    await openIt(user);

    expect(toastSaying("Could not open “spike”.")).toHaveTextContent("It is still saved for later.");
    expect(savedNames()).toEqual(["Open spike"]);
    expect(sessionItems()).toEqual(["api", "tests"]);
  });

  it("one whose conversation is open already is shown, not opened twice", async () => {
    const user = await openApp({ sets: [later({ entries: [entry("s-b", "tests")], name: "spike" })] });

    await openIt(user);

    expect(setsApi.restoreSessionSet).not.toHaveBeenCalled();
    expect(useSessionsStore.getState().activeId).toBe("s-b");
    expect(setsApi.deleteSessionSet).toHaveBeenCalledWith("later-1");
    expect(savedNames()).toEqual([]);
  });

  it("one saved without a conversation starts a new one, says so and leaves the list", async () => {
    const codex = later({ entries: [entry("o-1", "spike", { provider: "codex", conversationId: null })] });
    const user = await openApp({ sets: [codex] });
    restoreAnswers(codex, [{ result: "fresh", layoutSlot: "o-1", sessionId: "n-1", cwd: alpha.root, cwdMissing: false }]);

    await openIt(user);

    expect(toasts()).toContain("spike: no conversation to resume, started a new one.");
    expect(savedNames()).toEqual([]);
  });
});
