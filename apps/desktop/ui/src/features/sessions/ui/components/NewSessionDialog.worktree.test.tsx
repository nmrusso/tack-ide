import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ProjectView } from "@/bindings";
import { useProjects } from "@/features/projects";
import { alpha, resetProjectsApiFake, resetWorktreesApiFake, seedOpenProjects } from "@/features/projects/testing";
import { resetProvidersApiFake } from "@/features/providers/testing";
import { i18n } from "@/shared/i18n";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { settle } from "@/shared/testing/settle";
import { CLAUDE, resetSessionsApiFake, seedOpenSessions, session as aSession } from "../../testing";
import type { SessionView } from "../../domain/types";
import { useSessions } from "../hooks/useSessions";
import { openNewSessionDialog } from "../actions/sessionActions";
import { NewSessionDialog } from "./NewSessionDialog";

/**
 * The New session dialog's worktree option (TECHNICAL.md §3.5 Project): offered by the project's
 * worktree mode, named from its template, sent with the new session. The backend is faked at the
 * adapters; the dialog is mounted with the root hooks that load projects, sessions and providers.
 */

vi.mock("@/bindings", async () =>
  (await import("@/shared/testing/quietBackend")).quietBindings((await import("@/features/settings/testing")).appSettings()),
);
vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
vi.mock("@/features/projects/adapters/worktreesApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/worktreesApi.fake")).mockWorktreesApi(importOriginal),
);
vi.mock("@/features/providers/adapters/providersApi", async (importOriginal) =>
  (await import("@/features/providers/adapters/providersApi.fake")).mockProvidersApi(importOriginal),
);
vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) =>
  (await import("@/features/sessions/adapters/sessionsApi.fake")).mockSessionsApi(importOriginal),
);

const providersApi = await vi.importMock<typeof import("@/features/providers/adapters/providersApi")>("@/features/providers/adapters/providersApi");
const sessionsApi = await vi.importMock<typeof import("@/features/sessions/adapters/sessionsApi")>("@/features/sessions/adapters/sessionsApi");

/** A session as the backend reports it, "api" unless `overrides` names it. */
function session(id: string, overrides: Partial<SessionView> = {}): SessionView {
  return aSession(id, { name: "api", ...overrides });
}

function DialogHarness() {
  useProjects();
  useSessions();
  return <NewSessionDialog />;
}

/** `projects` open (alpha by default) with "api", the dialog mounted (StrictMode, as `main.tsx`). */
async function renderDialogs(open: { projects?: ProjectView[] } = {}) {
  seedOpenProjects(open.projects ?? [alpha]);
  seedOpenSessions([session("s-a")]);
  const user = userEvent.setup();
  render(
    <StrictMode>
      <DialogHarness />
    </StrictMode>,
  );
  await settle();
  return user;
}

async function openDialog() {
  act(() => {
    openNewSessionDialog();
  });
  await settle();
  return within(screen.getByRole("dialog", { name: "New session" }));
}

beforeEach(() => {
  installFakeResizeObserver();
  for (const reset of [resetProjectsApiFake, resetWorktreesApiFake, resetProvidersApiFake, resetSessionsApiFake]) {
    reset();
  }
  vi.mocked(providersApi.listProviders).mockResolvedValue([CLAUDE]);
  vi.mocked(sessionsApi.createSession).mockImplementation((request) =>
    Promise.resolve(session("s-new", { name: request.name ?? "Claude 2", tabOrder: 5 })),
  );
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("New session dialog: worktree option", () => {
  it("in Ask mode, offers to create one, named from the template, and creates the session in it", async () => {
    const user = await renderDialogs({ projects: [{ ...alpha, worktreeMode: "ask", worktreeNameTemplate: "{provider}-{session}" }] });
    const dialog = await openDialog();

    const create = dialog.getByRole("checkbox", { name: "Create a worktree" });
    expect(create).not.toBeChecked();
    expect(dialog.queryByRole("textbox", { name: "Worktree name" })).not.toBeInTheDocument();

    await user.keyboard("Fix login");
    await user.click(create);
    expect(dialog.getByRole("textbox", { name: "Worktree name" })).toHaveValue("claude-fix-login");
    await user.click(dialog.getByRole("button", { name: "Create" }));
    await settle();

    expect(vi.mocked(sessionsApi.createSession).mock.calls.at(-1)?.[0]).toMatchObject({
      name: "Fix login",
      worktree: { create: true, name: "claude-fix-login" },
    });
  });

  it("shows the worktree an untouched name gives, and leaves both names to the backend (a taken one is numbered)", async () => {
    const user = await renderDialogs({ projects: [{ ...alpha, worktreeMode: "create" }] });
    const dialog = await openDialog();

    expect(dialog.getByRole("textbox", { name: "Name" })).toHaveValue("Claude 1");
    expect(dialog.getByRole("textbox", { name: "Worktree name" })).toHaveValue("claude-1");
    await user.click(dialog.getByRole("button", { name: "Create" }));
    await settle();

    expect(vi.mocked(sessionsApi.createSession).mock.calls.at(-1)?.[0]).toMatchObject({
      name: null,
      worktree: { create: true, name: null },
    });
  });

  it("keeps a worktree name the user typed, and says when the name is taken", async () => {
    vi.mocked(sessionsApi.createSession).mockRejectedValue({ kind: "worktreeNameTaken", message: "taken" });
    const user = await renderDialogs({ projects: [{ ...alpha, worktreeMode: "ask" }] });
    const dialog = await openDialog();

    await user.click(dialog.getByRole("checkbox", { name: "Create a worktree" }));
    const name = dialog.getByRole("textbox", { name: "Worktree name" });
    await user.clear(name);
    await user.type(name, "mine");
    await user.type(dialog.getByRole("textbox", { name: "Name" }), "other");
    expect(name).toHaveValue("mine");
    await user.click(dialog.getByRole("button", { name: "Create" }));
    await settle();

    expect(dialog.getByRole("alert")).toHaveTextContent("A worktree or branch with that name exists already.");
    expect(name).toHaveAttribute("aria-invalid", "true");
  });

  it.each([
    ["en", "worktreesFolderLinked", "/work/alpha/.claude is a link, so the worktree would be created somewhere else. Replace it with a real folder, or delete the link, and try again."],
    ["es", "worktreesFolderLinked", "/work/alpha/.claude es un enlace, así que el worktree se crearía en otro lugar. Reemplázalo por una carpeta real, o elimina el enlace, e inténtalo de nuevo."],
    ["en", "worktreeOutsideProject", "The worktree ended up outside the project, in /work/alpha/.claude. No session was started"],
    ["es", "worktreeOutsideProject", "El worktree quedó fuera del proyecto, en /work/alpha/.claude. No se inició ninguna sesión"],
  ])("says which folder is the problem (%s, %s), without blaming the worktree name", async (language, kind, text) => {
    vi.mocked(sessionsApi.createSession).mockRejectedValue({ kind, message: "/work/alpha/.claude" });
    const user = await renderDialogs({ projects: [{ ...alpha, worktreeMode: "create" }] });
    const dialog = await openDialog();
    await act(() => i18n.changeLanguage(language));

    await user.click(dialog.getByRole("button", { name: i18n.t("sessions.dialog.create") }));
    await settle();

    expect(dialog.getByRole("alert")).toHaveTextContent(text);
    expect(dialog.getByRole("textbox", { name: i18n.t("projects.worktrees.dialog.name") })).not.toHaveAttribute("aria-invalid", "true");
  });

  it("Enter on the worktree checkbox neither creates the session nor toggles it", async () => {
    const user = await renderDialogs({ projects: [{ ...alpha, worktreeMode: "ask" }] });
    const dialog = await openDialog();
    const create = dialog.getByRole("checkbox", { name: "Create a worktree" });

    create.focus();
    await user.keyboard("{Enter}");
    await settle();

    expect(sessionsApi.createSession).not.toHaveBeenCalled();
    expect(create).not.toBeChecked();
    expect(screen.getByRole("dialog", { name: "New session" })).toBeInTheDocument();
  });

  it("in Off mode offers nothing and sends no worktree choice", async () => {
    const user = await renderDialogs();
    const dialog = await openDialog();

    expect(dialog.queryByRole("checkbox", { name: "Create a worktree" })).not.toBeInTheDocument();
    await user.click(dialog.getByRole("button", { name: "Create" }));
    await settle();

    expect(vi.mocked(sessionsApi.createSession).mock.calls.at(-1)?.[0]).not.toHaveProperty("worktree");
  });
});
