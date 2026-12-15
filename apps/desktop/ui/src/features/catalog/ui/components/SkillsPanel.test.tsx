import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode, useMemo } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/catalog/adapters/catalogApi";
import {
  catalogBackend,
  installFakeCatalog,
  item,
  PROJECT_REVIEW,
  ROOT,
  USER_REVIEW,
  type FakeCatalogBackend,
} from "@/features/catalog/adapters/catalogApi.fake";
import type { CatalogItem } from "@/features/catalog/domain/types";
import { openFile } from "@/features/files";
import { useProjectsStore } from "@/features/projects";
import { workContext } from "@/features/projects/testing";
import { sessionLocationOf, useSessionsStore, type SessionView } from "@/features/sessions";
import { i18n } from "@/shared/i18n";
import { useToastsStore } from "@/shared/state/toasts";
import { SkillsPanel } from "./SkillsPanel";

vi.mock("@/features/catalog/adapters/catalogApi", async (importOriginal) =>
  (await import("@/features/catalog/adapters/catalogApi.fake")).mockCatalogApi(importOriginal),
);
vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) => {
  const actual = await importOriginal<typeof sessionsApi>();
  return { ...actual, typeIntoSession: vi.fn(() => Promise.resolve()) };
});
vi.mock("@/features/files", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/features/files")>();
  return { ...actual, openFile: vi.fn(() => Promise.resolve()) };
});

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const sessionsApi = await vi.importMock<typeof import("@/features/sessions/adapters/sessionsApi")>("@/features/sessions/adapters/sessionsApi");

let backend: FakeCatalogBackend;

function session(overrides: Partial<SessionView> = {}): SessionView {
  return {
    id: "s-1",
    projectId: "p-alpha",
    provider: "claude",
    name: "build",
    cwd: ROOT,
    providerSessionId: null,
    status: { state: "idle" },
    tabOrder: 0,
    terminalId: "t-1",
    launchOptions: { provider: "claude", permissionMode: "default", extraArgs: [] },
    dangerous: false,
    ...overrides,
  };
}

function withSession(overrides: Partial<SessionView> = {}) {
  useSessionsStore.setState({ sessions: [session(overrides)], activeId: "s-1" });
}

/** The panel as the workbench passes it the work context: where the active session works. */
function Harness() {
  const active = useSessionsStore((s) => s.sessions.find((x) => x.id === s.activeId));
  const context = useMemo(
    () =>
      active
        ? workContext({ projectId: active.projectId, cwd: sessionLocationOf(active, undefined), sessionId: active.id })
        : null,
    [active],
  );
  return <SkillsPanel context={context} />;
}

async function renderPanel() {
  const view = render(
    <StrictMode>
      <Harness />
    </StrictMode>,
  );
  await screen.findByRole("region", { name: "Project" });
  return view;
}

const group = (name: string) => screen.getByRole("region", { name });
const rowOf = (groupName: string, name: string) => {
  const row = within(group(groupName))
    .getAllByRole("listitem")
    .find((li) => within(li).queryByText(name, { selector: "span" }) !== null);
  if (!row) throw new Error(`no ${name} in ${groupName}`);
  return row;
};

beforeEach(() => {
  backend = catalogBackend();
  installFakeCatalog(api, backend);
  useProjectsStore.setState({
    loaded: true,
    projects: [{ id: "p-alpha", name: "alpha", root: ROOT, worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true }],
    activeProjectId: "p-alpha",
  });
  withSession();
});

describe("Skills tab: the list", () => {
  it("lists the context's skills, commands and agents grouped by source, with kind and description", async () => {
    await renderPanel();

    expect(screen.getAllByRole("heading", { level: 3 }).map((h) => h.textContent)).toEqual([
      "Project",
      "User",
      "Plugin slack",
      "Codex",
    ]);
    const deploy = rowOf("Project", "deploy");
    expect(within(deploy).getByRole("img", { name: "Command" })).toBeInTheDocument();
    expect(within(deploy).getByText("Deploy to staging")).toBeInTheDocument();
    expect(within(rowOf("Project", "code-reviewer")).getByRole("img", { name: "Agent" })).toBeInTheDocument();
    expect(within(rowOf("Plugin slack", "slack:standup")).getByRole("img", { name: "Skill" })).toBeInTheDocument();
    expect(within(rowOf("Codex", "prompts:draft")).getByRole("img", { name: "Prompt" })).toBeInTheDocument();
    expect(api.listCatalog).toHaveBeenCalledWith(ROOT);
  });

  it("tints each source's heading apart and stripes its rows", async () => {
    await renderPanel();

    const tones = screen.getAllByRole("heading", { level: 3 }).map((h) => h.getAttribute("data-section-tone"));
    expect(tones).toEqual(["blue", "green", "violet", "teal"]);
    expect(within(group("Project")).getByRole("list")).toHaveAttribute("data-zebra");
  });
  it("marks which definition wins when a name is defined twice", async () => {
    await renderPanel();

    expect(within(rowOf("Project", "review")).getByText("Overridden by user skill")).toBeInTheDocument();
    expect(within(rowOf("User", "code-reviewer")).getByText("Overridden by project agent")).toBeInTheDocument();
    expect(within(rowOf("User", "review")).queryByText(/Overridden/)).not.toBeInTheDocument();
  });

  it("filters by name or description", async () => {
    await renderPanel();
    const search = screen.getByRole("searchbox", { name: "Search skills, commands and agents" });

    await userEvent.type(search, "checklist");
    expect(screen.getAllByRole("heading", { level: 3 }).map((h) => h.textContent)).toEqual(["User"]);
    expect(within(group("User")).getAllByRole("listitem")).toHaveLength(1);

    await userEvent.clear(search);
    await userEvent.type(search, "STANDUP");
    expect(within(group("Plugin slack")).getByText("slack:standup")).toBeInTheDocument();

    await userEvent.type(search, "zzz");
    expect(screen.getByText("Nothing matches “STANDUPzzz”.")).toBeInTheDocument();
  });

  it("follows the folders while shown and updates live when a skill is added", async () => {
    const { unmount } = await renderPanel();
    expect(backend.watched).toEqual([ROOT]);

    backend.catalogs[ROOT] = [
      ...(backend.catalogs[ROOT] as CatalogItem[]),
      item({ name: "fresh", path: `${ROOT}/.claude/skills/fresh/SKILL.md`, description: "Just added" }),
    ];
    act(() => {
      backend.emitChanged({ root: ROOT });
    });
    expect(await screen.findByText("Just added")).toBeInTheDocument();

    unmount();
    await waitFor(() => {
      expect(backend.watched).toEqual([]);
    });
    expect(backend.listeners).toBe(0);
  });

  it("lists where the context works: a session's worktree has its own copies", async () => {
    const worktree = `${ROOT}/.claude/worktrees/feature`;
    backend.catalogs[worktree] = [item({ name: "wt-only", path: `${worktree}/.claude/skills/wt-only/SKILL.md` })];
    withSession({ activeWorktree: worktree });
    await renderPanel();

    expect(within(group("Project")).getByText("wt-only")).toBeInTheDocument();
    expect(api.listCatalog).toHaveBeenCalledWith(worktree);
  });

  it("shows a listing error with a retry", async () => {
    backend.catalogs[ROOT] = { kind: "unknownRoot", message: "x" };
    render(
      <StrictMode>
        <Harness />
      </StrictMode>,
    );
    expect(await screen.findByRole("alert")).toHaveTextContent("This folder is not open in the app anymore.");

    backend.catalogs[ROOT] = [item({ name: "back", path: `${ROOT}/.claude/skills/back/SKILL.md` })];
    await userEvent.click(screen.getByRole("button", { name: "Try again" }));
    expect(await screen.findByText("back")).toBeInTheDocument();
  });
});

describe("Skills tab: an item", () => {
  it("renders the file as Markdown with its frontmatter as a table, read-only outside the project", async () => {
    await renderPanel();
    await userEvent.click(within(rowOf("User", "review")).getByText("review"));

    const detail = await screen.findByRole("article", { name: "review" });
    expect(await within(detail).findByText("every")).toBeInTheDocument();
    expect(within(detail).getByRole("heading", { name: "Review" })).toBeInTheDocument();
    const table = within(detail).getByRole("table", { name: "Frontmatter" });
    expect(within(table).getByRole("rowheader", { name: "allowed-tools" })).toBeInTheDocument();
    expect(within(table).getByRole("cell", { name: "Read, Grep" })).toBeInTheDocument();
    expect(within(detail).getByText("Skill · User")).toBeInTheDocument();
    expect(within(detail).queryByRole("button", { name: "Open in editor" })).not.toBeInTheDocument();
    expect(within(detail).getByText("Read-only: this file is outside the project.")).toBeInTheDocument();

    await userEvent.click(within(detail).getByRole("button", { name: "Back to the list" }));
    expect(screen.getByRole("searchbox")).toBeInTheDocument();
  });

  it("opens a project item in the editor, and jumps to the definition that wins", async () => {
    await renderPanel();
    await userEvent.click(within(rowOf("Project", "review")).getByText("review"));
    const detail = await screen.findByRole("article", { name: "review" });

    await userEvent.click(within(detail).getByRole("button", { name: "Open in editor" }));
    expect(openFile).toHaveBeenCalledWith(ROOT, PROJECT_REVIEW, { focus: true });

    await userEvent.click(within(detail).getByRole("button", { name: "Show the one in use" }));
    expect(await screen.findByText("Skill · User")).toBeInTheDocument();
    expect(api.readCatalogItem).toHaveBeenLastCalledWith(USER_REVIEW);
  });

  it("types a skill into the session without submitting, and the terminal takes the keyboard", async () => {
    await renderPanel();
    const focusBefore = useSessionsStore.getState().focusRequest;
    await userEvent.click(within(rowOf("User", "review")).getByText("review"));
    await userEvent.click(await screen.findByRole("button", { name: "Use in session" }));

    expect(sessionsApi.typeIntoSession).toHaveBeenCalledWith("s-1", "/review ");
    await waitFor(() => {
      expect(useSessionsStore.getState().focusRequest).toBeGreaterThan(focusBefore);
    });
  });

  it("types a prompt template for an agent, from the row's button too", async () => {
    await renderPanel();
    await userEvent.click(within(rowOf("Project", "code-reviewer")).getByRole("button", { name: "Use in session" }));
    expect(sessionsApi.typeIntoSession).toHaveBeenCalledWith("s-1", "Use the code-reviewer agent to ");

    await act(() => i18n.changeLanguage("es"));
    await userEvent.click(within(rowOf("Proyecto", "code-reviewer")).getByRole("button", { name: "Usar en la sesión" }));
    expect(sessionsApi.typeIntoSession).toHaveBeenLastCalledWith("s-1", "Usa el agente code-reviewer para ");
  });

  it("disables Use with the reason while the session cannot take text", async () => {
    withSession({ status: { state: "waiting", reason: "permission" } });
    await renderPanel();
    const rowButton = within(rowOf("Project", "deploy")).getByRole("button", {
      name: "Use in session: The session is waiting for your answer first.",
    });
    expect(rowButton).toBeDisabled();

    await userEvent.click(within(rowOf("Project", "deploy")).getByText("deploy"));
    expect(await screen.findByRole("button", { name: "Use in session" })).toBeDisabled();
    expect(screen.getByText("The session is waiting for your answer first.")).toBeInTheDocument();

    act(() => {
      useSessionsStore.getState().setStatus("s-1", { state: "idle" });
    });
    expect(screen.getByRole("button", { name: "Use in session" })).toBeEnabled();
  });

  it("does not offer Use for what cannot be typed, and says when the CLI differs", async () => {
    await renderPanel();
    expect(within(rowOf("User", "house-style")).queryByRole("button", { name: /Use in session/ })).not.toBeInTheDocument();
    expect(
      within(rowOf("Codex", "prompts:draft")).getByRole("button", {
        name: "Use in session: This is for Codex; the session runs Claude.",
      }),
    ).toBeDisabled();
  });

  it("says why when the backend refuses the text", async () => {
    vi.mocked(sessionsApi.typeIntoSession).mockRejectedValueOnce({ kind: "inputRefused", message: "awaiting answer" });
    await renderPanel();
    await userEvent.click(within(rowOf("Project", "deploy")).getByRole("button", { name: "Use in session" }));

    await waitFor(() => {
      expect(useToastsStore.getState().toasts.map((t) => t.message)).toEqual([
        "The session can't take text right now: it is starting, waiting for your answer, or its agent is not running.",
      ]);
    });
  });

  it("closes the open item when the context moves", async () => {
    await renderPanel();
    await userEvent.click(within(rowOf("User", "review")).getByText("review"));
    await screen.findByRole("article", { name: "review" });

    act(() => {
      useSessionsStore.setState({ sessions: [session({ activeWorktree: `${ROOT}/elsewhere` })] });
    });
    await waitFor(() => {
      expect(screen.queryByRole("article")).not.toBeInTheDocument();
    });
  });
});
