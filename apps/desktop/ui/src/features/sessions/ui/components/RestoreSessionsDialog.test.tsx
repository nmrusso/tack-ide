import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/sessions/adapters/restoreApi";
import type { RestorableSession, RestoredSession } from "@/features/sessions/domain/types";
import { useSessionsStore } from "@/features/sessions/ui/stores/sessionsStore";
import { resetTerminalPool } from "@/features/terminals/testing";
import { useRestoreStore, type RestoreFn } from "@/features/sessions/ui/stores/restoreStore";
import { i18n } from "@/shared/i18n";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { RestoreSessionsDialog } from "./RestoreSessionsDialog";
import { flushPromises } from "@/shared/testing/settle";

vi.mock("@/features/sessions/adapters/restoreApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    isSessionCommandError: actual.isSessionCommandError,
    listRestorableSessions: vi.fn(),
    restoreSession: vi.fn(),
    discardRestorableSessions: vi.fn(),
  };
});

const MINUTE = 60_000;

function restorable(id: string, overrides: Partial<RestorableSession> = {}): RestorableSession {
  return {
    id,
    name: null,
    provider: "claude",
    projectId: "p-alpha",
    projectName: "alpha",
    projectRoot: "/work/alpha",
    projectOpen: true,
    cwd: "/work/alpha",
    status: { state: "interrupted" },
    lastActiveAt: Date.now() - 5 * MINUTE,
    restorable: true,
    notRestorableReason: null,
    ...overrides,
  };
}

function restored(id: string): RestoredSession {
  return {
    id,
    projectId: "p-alpha",
    provider: "claude",
    name: null,
    cwd: "/work/alpha",
    providerSessionId: "uuid",
    status: { state: "running" },
    tabOrder: 0,
    launchOptions: { provider: "claude", permissionMode: "default", extraArgs: [] },
    dangerous: false,
  };
}

const fixLogin = restorable("s1", { name: "fix login" });
const unnamedCodex = restorable("s2", { provider: "codex", lastActiveAt: Date.now() - 3 * 60 * MINUTE });
const lostCodex = restorable("s3", {
  name: "old codex",
  provider: "codex",
  projectId: "p-beta",
  projectName: "beta",
  projectRoot: "/work/beta",
  projectOpen: false,
  cwd: "/work/beta",
  restorable: false,
  notRestorableReason: "providerSessionUnknown",
});
const goneFolder = restorable("s4", {
  name: "docs",
  projectId: "p-beta",
  projectName: "beta",
  projectRoot: "/work/beta",
  projectOpen: false,
  cwd: "/work/beta",
  restorable: false,
  notRestorableReason: "projectRootMissing",
});

/** A backend `SessionCommandError`, as an `Error` carrying its `kind`. */
function commandError(kind: string): Error {
  return Object.assign(new Error(kind), { kind });
}

const succeed = vi.fn<RestoreFn>((id) => Promise.resolve(restored(id)));

async function showDialog(
  sessions: RestorableSession[],
  props: Partial<Parameters<typeof RestoreSessionsDialog>[0]> = {},
) {
  vi.mocked(api.listRestorableSessions).mockResolvedValueOnce(sessions);
  const view = render(<RestoreSessionsDialog restore={succeed} {...props} />);
  await act(async () => {
    await flushPromises();
  });
  return view;
}

const dialog = () => screen.getByRole("dialog", { name: "Restore your sessions" });
const restoreButton = () => within(dialog()).getByRole("button", { name: "Restore selected" });

beforeEach(() => {
  installFakeResizeObserver();
  succeed.mockClear();
  vi.mocked(api.discardRestorableSessions).mockResolvedValue(undefined);
});

afterEach(() => {
  vi.unstubAllGlobals();
  resetTerminalPool();
});

describe("restore dialog: what it lists", () => {
  it("does not show when the previous run left no session open", async () => {
    await showDialog([]);

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("groups the sessions by project, in the order they come", async () => {
    await showDialog([fixLogin, lostCodex, unnamedCodex, goneFolder]);

    const legends = Array.from(dialog().querySelectorAll("fieldset > legend")).map((l) => l.textContent);
    expect(legends).toEqual(["alpha", "beta"]);
    const alpha = within(within(dialog()).getByRole("group", { name: "alpha" }));
    expect(alpha.getAllByRole("checkbox")).toHaveLength(2);
    expect(alpha.getByRole("checkbox", { name: "fix login" })).toBeInTheDocument();
    expect(alpha.getByRole("checkbox", { name: "Codex session" })).toBeInTheDocument();
    const beta = within(within(dialog()).getByRole("group", { name: "beta" }));
    expect(beta.getAllByRole("checkbox")).toHaveLength(2);
    expect(beta.getByRole("checkbox", { name: "old codex" })).toBeInTheDocument();
    expect(beta.getByRole("checkbox", { name: "docs" })).toBeInTheDocument();
  });

  it("names each session, or its provider when it has no name, with the provider icon", async () => {
    await showDialog([fixLogin, unnamedCodex]);

    expect(within(dialog()).getByRole("checkbox", { name: "fix login" })).toBeInTheDocument();
    const codex = within(dialog()).getByRole("checkbox", { name: "Codex session" });
    expect(codex).toBeInTheDocument();
    expect(dialog().querySelector('[data-provider="codex"]')).not.toBeNull();
    expect(dialog().querySelector('[data-provider="claude"]')).not.toBeNull();
  });

  it("shows each session's last activity as a relative time", async () => {
    await showDialog([fixLogin, unnamedCodex]);

    expect(within(dialog()).getByRole("checkbox", { name: "fix login" })).toHaveAccessibleDescription(
      /Last active 5 minutes ago/,
    );
    expect(within(dialog()).getByRole("checkbox", { name: "Codex session" })).toHaveAccessibleDescription(
      /Last active 3 hours ago/,
    );
  });

  it("preselects the restorable sessions; the others are disabled and say why", async () => {
    await showDialog([fixLogin, lostCodex, goneFolder]);

    expect(within(dialog()).getByRole("checkbox", { name: "fix login" })).toBeChecked();
    const lost = within(dialog()).getByRole("checkbox", { name: "old codex" });
    expect(lost).not.toBeChecked();
    expect(lost).toBeDisabled();
    expect(lost).toHaveAccessibleDescription(/Codex conversation was never found/);
    expect(within(dialog()).getByRole("checkbox", { name: "docs" })).toHaveAccessibleDescription(
      /project folder no longer exists/,
    );
  });

  it("says when restoring reopens a closed project", async () => {
    await showDialog([fixLogin, goneFolder]);

    expect(within(within(dialog()).getByRole("group", { name: "beta" })).getByText("Restoring reopens this project.")).toBeInTheDocument();
    expect(within(within(dialog()).getByRole("group", { name: "alpha" })).queryByText("Restoring reopens this project.")).not.toBeInTheDocument();
  });

  it("speaks Spanish", async () => {
    await act(() => i18n.changeLanguage("es"));
    await showDialog([unnamedCodex]);

    const es = screen.getByRole("dialog", { name: "Restaura tus sesiones" });
    expect(within(es).getByRole("checkbox", { name: "Sesión de Codex" })).toHaveAccessibleDescription(
      /hace 3 horas/,
    );
    expect(within(es).getByRole("button", { name: "Restaurar seleccionadas" })).toBeInTheDocument();
    expect(within(es).getByRole("button", { name: "Ahora no" })).toBeInTheDocument();
    expect(within(es).getByRole("button", { name: "Descartar todas" })).toBeInTheDocument();
  });
});

describe("restore dialog: actions", () => {
  it("has the keyboard on Restore selected; Enter restores the selection", async () => {
    const onFinished = vi.fn();
    await showDialog([fixLogin, unnamedCodex], { onFinished });

    expect(restoreButton()).toHaveFocus();
    await userEvent.keyboard("{Enter}");

    expect(succeed.mock.calls.map(([id]) => id)).toEqual(["s1", "s2"]);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(onFinished).toHaveBeenCalledWith([restored("s1"), restored("s2")]);
  });

  it("Enter on a checkbox restores too (it does not toggle it)", async () => {
    await showDialog([fixLogin, unnamedCodex]);

    within(dialog()).getByRole("checkbox", { name: "fix login" }).focus();
    await userEvent.keyboard("{Enter}");

    expect(succeed.mock.calls.map(([id]) => id)).toEqual(["s1", "s2"]);
  });

  it("restores only the checked sessions and discards the others", async () => {
    await showDialog([fixLogin, unnamedCodex, lostCodex]);

    await userEvent.click(within(dialog()).getByRole("checkbox", { name: "Codex session" }));
    await userEvent.click(restoreButton());

    expect(succeed.mock.calls.map(([id]) => id)).toEqual(["s1"]);
    expect(api.discardRestorableSessions).toHaveBeenCalledWith(["s2", "s3"]);
  });

  it("cannot restore when nothing is checked", async () => {
    await showDialog([fixLogin]);

    await userEvent.click(within(dialog()).getByRole("checkbox", { name: "fix login" }));

    expect(restoreButton()).toBeDisabled();
  });

  it("keeps the sessions that failed on screen, with the reason", async () => {
    const onFinished = vi.fn();
    const restore = vi.fn<RestoreFn>((id) =>
      id === "s2" ? Promise.reject(commandError("terminal")) : Promise.resolve(restored(id)),
    );
    await showDialog([fixLogin, unnamedCodex], { restore, onFinished });

    await userEvent.click(restoreButton());

    expect(within(dialog()).queryByRole("checkbox", { name: "fix login" })).not.toBeInTheDocument();
    expect(within(dialog()).getByRole("checkbox", { name: "Codex session" })).toHaveAccessibleDescription(
      /Its CLI could not be started/,
    );
    expect(onFinished).not.toHaveBeenCalled();

    await userEvent.click(within(dialog()).getByRole("button", { name: "Not now" }));
    expect(onFinished).toHaveBeenCalledWith([restored("s1")]);
  });

  it("Not now closes it and changes nothing", async () => {
    const onFinished = vi.fn();
    await showDialog([fixLogin], { onFinished });

    await userEvent.click(within(dialog()).getByRole("button", { name: "Not now" }));

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(succeed).not.toHaveBeenCalled();
    expect(api.discardRestorableSessions).not.toHaveBeenCalled();
    expect(onFinished).toHaveBeenCalledWith([]);
  });

  it("Escape is Not now", async () => {
    await showDialog([fixLogin]);

    await userEvent.keyboard("{Escape}");

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(api.discardRestorableSessions).not.toHaveBeenCalled();
    expect(useRestoreStore.getState().phase).toBe("closed");
  });

  it("Discard all closes every listed session", async () => {
    await showDialog([fixLogin, lostCodex]);

    await userEvent.click(within(dialog()).getByRole("button", { name: "Discard all" }));

    expect(api.discardRestorableSessions).toHaveBeenCalledWith(["s1", "s3"]);
    expect(succeed).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("says why discarding failed", async () => {
    vi.mocked(api.discardRestorableSessions).mockRejectedValueOnce({ kind: "storageReadOnly", message: "x" });
    await showDialog([fixLogin]);

    await userEvent.click(within(dialog()).getByRole("button", { name: "Discard all" }));

    expect(within(dialog()).getByRole("alert")).toHaveTextContent("Changes cannot be saved on this run.");
  });
});

describe("restore dialog: default restore", () => {
  it("resumes through the backend into the session's own terminal of the pool", async () => {
    vi.mocked(api.restoreSession).mockImplementation((request, onOutput) => {
      onOutput(Uint8Array.from([104, 105]), () => undefined);
      return Promise.resolve({ ...restored(request.sessionId), terminalId: "t-1" });
    });
    vi.mocked(api.listRestorableSessions).mockResolvedValueOnce([fixLogin]);
    render(<RestoreSessionsDialog />);
    await act(async () => {
      await flushPromises();
    });

    await userEvent.click(restoreButton());

    expect(api.restoreSession).toHaveBeenCalledWith(
      { sessionId: "s1", cols: 80, rows: 24 },
      expect.any(Function),
    );
    expect(useSessionsStore.getState().sessions.map((s) => s.id)).toEqual(["s1"]);
  });
});
