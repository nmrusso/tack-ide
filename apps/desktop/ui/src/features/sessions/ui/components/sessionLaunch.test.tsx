import { act, screen, within } from "@testing-library/react";
import type userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ProjectView } from "@/bindings";
import { installFakePaneGrid, FakePaneGrid } from "@/features/layout/testing";
import { ProjectList, useProjects, useProjectsStore } from "@/features/projects";
import { alpha, beta, resetProjectsApiFake, seedOpenProjects } from "@/features/projects/testing";
import * as api from "@/features/sessions/adapters/sessionsApi";
import type { SessionView } from "@/features/sessions/domain/types";
import {
  emitSessionChange as emit,
  resetSessionsApiFake,
  seedOpenSessions,
} from "@/features/sessions/adapters/sessionsApi.fake";
import { CLAUDE, CLAUDE_DEFAULTS, CODEX, CODEX_DEFAULTS, session } from "@/features/sessions/domain/sessions.fixtures";
import { sidebarOrder } from "@/features/sessions/domain/sidebarOrder";
import { useSessionLocationStore } from "@/features/sessions/ui/stores/sessionLocationStore";
import { i18n } from "@/shared/i18n";
import { resetShortcutHandlers, useShortcutDispatcher } from "@/shared/shortcuts";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { paste } from "@/shared/testing/paste";
import { renderApp } from "@/shared/testing/renderApp";
import { resetStores } from "@/shared/testing/resetStores";
import { press, settle } from "@/shared/testing/settle";
import { fakeXterms, resetTerminalPool, resetTerminalsApiFake } from "@/features/terminals/testing";
import { focusAfterMenu } from "../actions/sessionActions";
import { useSessions } from "../hooks/useSessions";
import { useSessionsStore } from "../stores/sessionsStore";
import { NewSessionDialog } from "./NewSessionDialog";
import { ProjectSessionMenuItems } from "./ProjectSessionActions";
import { SessionPane } from "./SessionPane";

/**
 * Launching sessions at the sessions feature's boundary: its wiring (`useSessions`), the new-session
 * dialog, the projects' session menu and a pane per open session (in the layout's fake grid), over
 * faked adapters. How the
 * sidebar and the status bar show them is the workbench's (`workbench/ui/components/workspace.test.tsx`).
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
vi.mock("@/features/terminals/adapters/xtermFactory", async () => (await import("@/features/terminals/adapters/xtermFactory.fake")).mockXtermFactory());

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const providersApi = await vi.importMock<typeof import("@/features/providers/adapters/providersApi")>("@/features/providers/adapters/providersApi");

/** Each open project's grid (faked), showing every open session of it in its pane. */
function Panes() {
  const projects = useProjectsStore((s) => s.projects);
  const sessions = useSessionsStore((s) => s.sessions);
  return projects.map((project) => (
    <FakePaneGrid
      key={project.id}
      projectId={project.id}
      sessions={sessions.filter((open) => open.projectId === project.id).map((open) => open.id)}
      SessionPane={SessionPane}
    />
  ));
}

/** What a session's pane is named (the pane sets its title; the grid names the pane after it). */
const titleOf = (sessionId: string) =>
  document.querySelector(`[data-panel-id="${sessionId}"]`)?.getAttribute("aria-label") ?? undefined;

/** The sessions feature as the composition root and the workbench mount it (the grid faked). */
function Sessions() {
  useShortcutDispatcher();
  useProjects();
  useSessions();
  return (
    <>
      <ProjectList renderMenuItems={(project) => <ProjectSessionMenuItems project={project} />} onMenuClosed={focusAfterMenu} />
      <Panes />
      <NewSessionDialog />
    </>
  );
}

async function openApp(open: { projects?: ProjectView[]; sessions?: SessionView[] } = {}) {
  seedOpenProjects(open.projects ?? [alpha]);
  seedOpenSessions(open.sessions ?? []);
  return (await renderApp(Sessions)).user;
}

async function openDialog() {
  await press("T", { ctrlKey: true, shiftKey: true });
  return screen.getByRole("dialog", { name: "New session" });
}

/** The open projects (each project's right-click menu has its session actions). */
const projects = () => screen.getByRole("list", { name: "Open projects" });
/** The open sessions by the names their panes show, in sidebar order (by project, then tab order). */
const names = () =>
  sidebarOrder(useSessionsStore.getState().sessions, useProjectsStore.getState().projects).map((s) => titleOf(s.id));
const createdWith = () => vi.mocked(api.createSession).mock.calls.at(-1)?.[0];

async function choose(user: ReturnType<typeof userEvent.setup>, combobox: string, option: string) {
  await user.click(screen.getByRole("combobox", { name: combobox }));
  await user.click(await screen.findByRole("option", { name: option }));
}

beforeEach(() => {
  localStorage.clear();
  resetStores();
  resetTerminalPool();
  resetTerminalsApiFake();
  resetProjectsApiFake();
  resetSessionsApiFake();
  resetShortcutHandlers();
  fakeXterms.length = 0;
  installFakePaneGrid();
  installFakeResizeObserver();

  vi.mocked(providersApi.listProviders).mockResolvedValue([CLAUDE, CODEX]);
  vi.mocked(api.sessionLocation).mockImplementation((sessionId) =>
    Promise.resolve({ cwd: sessionId === "s-a" ? alpha.root : beta.root, branch: "main", source: { kind: "launched" }, since: null }),
  );
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("new-session dialog: launch options", () => {
  it("prefills Claude's options with the last ones used in the project, and launches with them", async () => {
    vi.mocked(api.defaultLaunchOptions).mockResolvedValue({
      provider: "claude",
      permissionMode: "acceptEdits",
      model: "opus",
      effort: "high",
      extraArgs: ["--verbose"],
    });
    const user = await openApp();
    const dialog = await openDialog();

    expect(api.defaultLaunchOptions).toHaveBeenCalledWith(alpha.id, "claude");
    expect(within(dialog).getByRole("combobox", { name: "Permission mode" })).toHaveTextContent("Accept edits");
    expect(within(dialog).getByRole("combobox", { name: "Effort" })).toHaveTextContent("High");
    expect(within(dialog).getByRole("combobox", { name: "Model" })).toHaveTextContent("opus");
    expect(within(dialog).getByRole("textbox", { name: "Extra arguments" })).toHaveValue("--verbose");

    await user.click(within(dialog).getByRole("button", { name: "Create" }));
    await settle();

    expect(createdWith()).toEqual(
      expect.objectContaining({
        projectId: alpha.id,
        provider: "claude",
        launchOptions: { provider: "claude", permissionMode: "acceptEdits", model: "opus", effort: "high", extraArgs: ["--verbose"] },
      }),
    );
  });

  it("sends the chosen options: model trimmed, extra arguments one per line", async () => {
    const user = await openApp();
    const dialog = await openDialog();

    await choose(user, "Permission mode", "Plan");
    await choose(user, "Effort", "Max");
    await choose(user, "Model", "Other…");
    await paste(user, within(dialog).getByRole("textbox", { name: "Other Claude Code model" }), " my-model ");
    await user.click(within(dialog).getByText("Advanced"));
    await paste(user, within(dialog).getByRole("textbox", { name: "Extra arguments" }), "--add-dir\n/work/shared folder\n\n");
    await user.click(within(dialog).getByRole("button", { name: "Create" }));
    await settle();

    expect(createdWith()?.launchOptions).toEqual({
      provider: "claude",
      permissionMode: "plan",
      model: "my-model",
      effort: "max",
      extraArgs: ["--add-dir", "/work/shared folder"],
    });
  });

  it("offers each provider's own models and launches with the one chosen; Default passes none", async () => {
    vi.mocked(providersApi.listProviderModels).mockImplementation((provider) =>
      Promise.resolve(provider === "claude" ? [{ id: "opus", name: "opus" }] : [{ id: "model-a", name: "Model A" }]),
    );
    const user = await openApp();
    const dialog = await openDialog();
    expect(within(dialog).getByRole("combobox", { name: "Model" })).toHaveTextContent("Default");
    await user.click(within(dialog).getByRole("combobox", { name: "Model" }));
    expect(screen.getAllByRole("option").map((option) => option.textContent)).toEqual(["Default", "opus", "Other…"]);
    await user.keyboard("{Escape}");

    await user.click(within(dialog).getByRole("radio", { name: "Codex" }));
    await settle();
    await choose(user, "Model", "Model A");
    await user.click(within(dialog).getByRole("button", { name: "Create" }));
    await settle();

    expect(createdWith()?.launchOptions).toEqual({ ...CODEX_DEFAULTS, model: "model-a" });
  });

  it("bypass permissions shows in red with a warning", async () => {
    const user = await openApp();
    const dialog = await openDialog();
    expect(within(dialog).queryByText("The agent will use every tool without asking you.")).not.toBeInTheDocument();

    await choose(user, "Permission mode", "Bypass permissions");

    const mode = within(dialog).getByRole("combobox", { name: "Permission mode" });
    expect(mode).toHaveAttribute("data-dangerous", "true");
    expect(mode).toHaveAccessibleDescription("The agent will use every tool without asking you.");
    expect(mode).toHaveClass("text-destructive");
  });

  it("Codex: sandbox, approval, model and bypass, prefilled from its own last options", async () => {
    vi.mocked(api.defaultLaunchOptions).mockImplementation((_projectId, provider) =>
      Promise.resolve(
        provider === "claude"
          ? CLAUDE_DEFAULTS
          : { ...CODEX_DEFAULTS, sandbox: "workspace-write", approval: "on-request", model: "gpt-5" },
      ),
    );
    const user = await openApp();
    const dialog = await openDialog();

    await user.click(within(dialog).getByRole("radio", { name: "Codex" }));
    await settle();

    expect(api.defaultLaunchOptions).toHaveBeenCalledWith(alpha.id, "codex");
    expect(within(dialog).queryByRole("combobox", { name: "Permission mode" })).not.toBeInTheDocument();
    expect(within(dialog).getByRole("combobox", { name: "Sandbox" })).toHaveTextContent("Workspace write");
    expect(within(dialog).getByRole("combobox", { name: "Approval" })).toHaveTextContent("On request");
    expect(within(dialog).getByRole("combobox", { name: "Model" })).toHaveTextContent("gpt-5");

    await choose(user, "Approval", "Never");
    await user.click(within(dialog).getByRole("button", { name: "Create" }));
    await settle();

    expect(createdWith()).toEqual(
      expect.objectContaining({
        provider: "codex",
        launchOptions: {
          provider: "codex",
          sandbox: "workspace-write",
          approval: "never",
          model: "gpt-5",
          bypassApprovalsAndSandbox: false,
          extraArgs: [],
        },
      }),
    );
  });

  it("Codex full access and the bypass are dangerous: red, with a warning; the bypass disables sandbox and approval", async () => {
    const user = await openApp();
    const dialog = await openDialog();
    await user.click(within(dialog).getByRole("radio", { name: "Codex" }));
    await settle();

    await choose(user, "Sandbox", "Full access (no sandbox)");
    const sandbox = within(dialog).getByRole("combobox", { name: "Sandbox" });
    expect(sandbox).toHaveAttribute("data-dangerous", "true");
    expect(sandbox).toHaveAccessibleDescription("No sandbox: the agent can change anything on this computer.");

    await user.click(within(dialog).getByRole("checkbox", { name: "Bypass approvals and sandbox" }));

    expect(within(dialog).getByRole("checkbox", { name: "Bypass approvals and sandbox" })).toHaveAccessibleDescription(
      "No sandbox and no approvals: the agent runs every command without asking you.",
    );
    expect(sandbox).toBeDisabled();
    expect(within(dialog).getByRole("combobox", { name: "Approval" })).toBeDisabled();
    await user.click(within(dialog).getByRole("button", { name: "Create" }));
    await settle();
    expect(createdWith()?.launchOptions).toEqual(expect.objectContaining({ bypassApprovalsAndSandbox: true }));
  });

  it("the checked Codex bypass is red in light and dark themes", async () => {
    const user = await openApp();
    const dialog = await openDialog();
    await user.click(within(dialog).getByRole("radio", { name: "Codex" }));
    await settle();

    const bypass = within(dialog).getByRole("checkbox", { name: "Bypass approvals and sandbox" });
    await user.click(bypass);

    expect(bypass).toHaveClass("data-[state=checked]:bg-destructive", "dark:data-[state=checked]:bg-destructive");
    expect(bypass).not.toHaveClass("data-[state=checked]:bg-primary", "dark:data-[state=checked]:bg-primary");
  });

  it("Claude: a dangerous extra argument shows the warning and turns the arguments red, as it is typed", async () => {
    const user = await openApp();
    const dialog = await openDialog();
    await user.click(within(dialog).getByText("Advanced"));
    const extras = within(dialog).getByRole("textbox", { name: "Extra arguments" });

    await paste(user, extras, "--permission-mode\nbypassPermissions");

    expect(extras).toHaveAttribute("data-dangerous", "true");
    expect(extras).toHaveClass("text-destructive");
    expect(extras).toHaveAccessibleDescription(/The agent will use every tool without asking you\./);
    expect(within(dialog).getByRole("combobox", { name: "Permission mode" })).not.toHaveAttribute("data-dangerous");

    await user.clear(extras);
    await paste(user, extras, "--verbose");
    expect(extras).not.toHaveAttribute("data-dangerous");
    expect(within(dialog).queryByText("The agent will use every tool without asking you.")).not.toBeInTheDocument();
  });

  it("Codex: a config override to full access among the extras shows the sandbox warning", async () => {
    const user = await openApp();
    const dialog = await openDialog();
    await user.click(within(dialog).getByRole("radio", { name: "Codex" }));
    await settle();
    await user.click(within(dialog).getByText("Advanced"));
    const extras = within(dialog).getByRole("textbox", { name: "Extra arguments" });

    await paste(user, extras, '-c\nsandbox_mode="danger-full-access"');

    expect(extras).toHaveAttribute("data-dangerous", "true");
    expect(extras).toHaveAccessibleDescription(
      /No sandbox: the agent can change anything on this computer\./,
    );

    await user.clear(extras);
    await paste(user, extras, "--dangerously-bypass-approvals-and-sandbox");
    expect(extras).toHaveAccessibleDescription(
      /No sandbox and no approvals: the agent runs every command without asking you\./,
    );
  });

  it("refuses an extra argument the app passes itself, naming it inline, with Create disabled until it goes", async () => {
    const user = await openApp();
    const dialog = await openDialog();
    await user.click(within(dialog).getByText("Advanced"));
    const extras = within(dialog).getByRole("textbox", { name: "Extra arguments" });
    const create = within(dialog).getByRole("button", { name: "Create" });

    await paste(user, extras, "--verbose\n-rabc");

    expect(extras).toHaveAttribute("aria-invalid", "true");
    expect(within(dialog).getByRole("alert")).toHaveTextContent(
      "-r is passed by the app itself; remove it from the extra arguments.",
    );
    expect(extras).toHaveAccessibleDescription(/-r is passed by the app itself/);
    expect(create).toBeDisabled();
    await user.type(within(dialog).getByRole("textbox", { name: "Name" }), "{Enter}");
    expect(api.createSession).not.toHaveBeenCalled();

    await user.clear(extras);
    await paste(user, extras, "--verbose");
    expect(within(dialog).queryByRole("alert")).not.toBeInTheDocument();
    expect(extras).not.toHaveAttribute("aria-invalid");
    expect(create).toBeEnabled();
  });

  it("Codex: refuses a notify override and resume", async () => {
    const user = await openApp();
    const dialog = await openDialog();
    await user.click(within(dialog).getByRole("radio", { name: "Codex" }));
    await settle();
    await user.click(within(dialog).getByText("Advanced"));
    const extras = within(dialog).getByRole("textbox", { name: "Extra arguments" });

    await paste(user, extras, "--config\n notify.cmd = 1");
    expect(within(dialog).getByRole("alert")).toHaveTextContent("-c notify is passed by the app itself");
    expect(within(dialog).getByRole("button", { name: "Create" })).toBeDisabled();

    await user.clear(extras);
    await paste(user, extras, "resume");
    expect(within(dialog).getByRole("alert")).toHaveTextContent("resume is passed by the app itself");
  });

  it("keeps the edits of each provider while switching between them", async () => {
    const user = await openApp();
    const dialog = await openDialog();
    await choose(user, "Permission mode", "Plan");

    await user.click(within(dialog).getByRole("radio", { name: "Codex" }));
    await settle();
    await user.click(within(dialog).getByRole("radio", { name: "Claude" }));
    await settle();

    expect(within(dialog).getByRole("combobox", { name: "Permission mode" })).toHaveTextContent("Plan");
  });

  it("prefills the options of the project it opens for (the project's menu: New session…)", async () => {
    vi.mocked(api.defaultLaunchOptions).mockImplementation((projectId, provider) =>
      Promise.resolve(
        provider === "claude" && projectId === beta.id ? { ...CLAUDE_DEFAULTS, permissionMode: "dontAsk" } : CLAUDE_DEFAULTS,
      ),
    );
    const user = await openApp({ projects: [alpha, beta] });

    await user.pointer({ keys: "[MouseRight]", target: within(projects()).getByText("beta") });
    await user.click(await screen.findByRole("menuitem", { name: "New session…" }));
    await settle();

    const dialog = screen.getByRole("dialog", { name: "New session" });
    expect(within(dialog).getByRole("combobox", { name: "Project" })).toHaveTextContent("beta");
    expect(within(dialog).getByRole("combobox", { name: "Permission mode" })).toHaveTextContent("Don't ask");
  });

  it("falls back to the provider's defaults when the last options cannot be read", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.defaultLaunchOptions).mockRejectedValue({ kind: "internal", message: "raw" });
    await openApp();
    const dialog = await openDialog();

    expect(within(dialog).getByRole("combobox", { name: "Permission mode" })).toHaveTextContent("Default (asks first)");
    expect(within(dialog).getByRole("combobox", { name: "Effort" })).toHaveTextContent("Default");
  });

  it("the project menu's New Claude session starts right away with the remembered options", async () => {
    const user = await openApp({ projects: [alpha, beta] });

    await user.pointer({ keys: "[MouseRight]", target: within(projects()).getByText("beta") });
    await user.click(await screen.findByRole("menuitem", { name: "New Claude session" }));
    await settle();

    // No options sent: the backend launches with the project's last ones for that provider.
    expect(createdWith()).toEqual(expect.objectContaining({ projectId: beta.id, provider: "claude", launchOptions: null }));
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("the project menu's New Claude session opens the dialog with the reason when it is refused, once", async () => {
    vi.mocked(api.createSession).mockRejectedValue({ kind: "worktreesFolderLinked", message: "/work/beta/.claude" });
    const user = await openApp({ projects: [alpha, beta] });

    await user.pointer({ keys: "[MouseRight]", target: within(projects()).getByText("beta") });
    await user.click(await screen.findByRole("menuitem", { name: "New Claude session" }));
    await settle();

    const dialog = screen.getByRole("dialog", { name: "New session" });
    expect(within(dialog).getByRole("alert")).toHaveTextContent("/work/beta/.claude is a link");

    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(within(await openDialog()).queryByRole("alert")).not.toBeInTheDocument();
  });

  it("speaks Spanish", async () => {
    await i18n.changeLanguage("es");
    const user = await openApp();
    await act(async () => {
      document.body.dispatchEvent(
        new KeyboardEvent("keydown", { key: "T", ctrlKey: true, shiftKey: true, bubbles: true, cancelable: true }),
      );
      await Promise.resolve();
    });
    await settle();

    const dialog = screen.getByRole("dialog", { name: "Nueva sesión" });
    expect(within(dialog).getByRole("combobox", { name: "Modo de permisos" })).toHaveTextContent(
      "Predeterminado (pregunta antes)",
    );
    expect(within(dialog).getByText("Avanzado")).toBeInTheDocument();

    await user.click(within(dialog).getByText("Avanzado"));
    await paste(user, within(dialog).getByRole("textbox", { name: "Argumentos extra" }), "--resume");
    expect(within(dialog).getByRole("alert")).toHaveTextContent(
      "La app ya pasa --resume; quítalo de los argumentos extra.",
    );
  });
});

describe("names", () => {
  it("shows the backend's names; a session saved without one shows its provider, never a made-up number", async () => {
    await openApp({
      sessions: [session("s-a", { name: "Claude 3" }), session("s-b", { name: null, provider: "codex", tabOrder: 1 })],
    });

    expect(names()).toEqual(["Claude 3", "Codex"]);
  });
});

describe("session changes from the backend", () => {
  it("suspended: the session, its pane and its terminal go", async () => {
    await openApp({ sessions: [session("s-a"), session("s-b", { name: "review", tabOrder: 1 })] });
    const xterm = fakeXterms.find((x) => x.parent?.dataset.terminalKey === "s-a");
    expect(document.querySelector('[data-panel-id="s-a"]')).not.toBeNull();

    emit({ change: "suspended", sessionId: "s-a", projectId: alpha.id });
    await settle();

    expect(names()).toEqual(["review"]);
    expect(document.querySelector('[data-panel-id="s-a"]')).toBeNull();
    expect(xterm?.dispose).toHaveBeenCalled();
  });

  it("locationChanged: where the session works follows it into its worktree", async () => {
    await openApp({ sessions: [session("s-a")] });
    expect(useSessionLocationStore.getState().locations["s-a"]?.branch).toBe("main");

    emit({ change: "locationChanged", sessionId: "s-a", cwd: "/work/alpha/.worktrees/feat", branch: "feat", source: { kind: "agent", tool: "EnterWorktree" }, since: null });
    await settle();

    expect(useSessionLocationStore.getState().locations["s-a"]).toEqual({
      cwd: "/work/alpha/.worktrees/feat",
      branch: "feat",
      source: { kind: "agent", tool: "EnterWorktree" },
      since: null,
    });
  });

  it("resync: lists the open sessions again, taking their statuses and dropping the ones gone", async () => {
    await openApp({ sessions: [session("s-a"), session("s-b", { name: "review", tabOrder: 1 })] });
    vi.mocked(api.listOpenSessions).mockResolvedValue([
      session("s-a", { status: { state: "waiting", reason: "permission" } }),
      session("s-c", { name: "new one", tabOrder: 2 }),
    ]);

    emit({ change: "resync" });
    await settle();

    expect(names()).toEqual(["Claude 1", "new one"]);
    expect(useSessionsStore.getState().sessions.find((s) => s.id === "s-a")?.status).toEqual({
      state: "waiting",
      reason: "permission",
    });
  });
});
