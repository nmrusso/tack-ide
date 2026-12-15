import { act, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { useProjectsStore } from "@/features/projects";
import { alpha, beta, project } from "@/features/projects/testing";
import { useProvidersStore } from "@/features/providers";
import { CLAUDE, CLAUDE_DEFAULTS, CODEX, CODEX_DEFAULTS, CODEX_MISSING, resetSessionsApiFake } from "@/features/sessions/testing";
import * as api from "../../adapters/sessionsApi";
import { useSessionsUiStore } from "../stores/sessionsUiStore";
import { useNewSessionForm } from "./useNewSessionForm";

vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) =>
  (await import("@/features/sessions/adapters/sessionsApi.fake")).mockSessionsApi(importOriginal),
);

function open(projects = [alpha, beta], active: string | null = alpha.id, forProject: string | null = null) {
  useProjectsStore.setState({ projects, activeProjectId: active });
  useSessionsUiStore.getState().setDialogOpen(true, forProject);
}

function renderForm(onCreated = vi.fn()) {
  return renderHook(() => useNewSessionForm(onCreated));
}

beforeEach(() => {
  resetSessionsApiFake();
  useProvidersStore.getState().setProviders([CLAUDE, CODEX]);
});

describe("useNewSessionForm", () => {
  it("starts on the project it opened for, else the active one, else the first", () => {
    open([alpha, beta], alpha.id, beta.id);
    expect(renderForm().result.current.project).toBe(beta.id);

    open([alpha, beta], beta.id);
    expect(renderForm().result.current.project).toBe(beta.id);

    open([alpha, beta], "p-gone", "p-gone");
    expect(renderForm().result.current.project).toBe(alpha.id);
  });

  it("offers the first available provider and keeps the choice only while it stays available", () => {
    open();
    const { result, rerender } = renderForm();
    expect(result.current.provider).toBe("claude");

    act(() => {
      result.current.chooseProvider("codex");
    });
    expect(result.current.provider).toBe("codex");

    act(() => {
      result.current.chooseProvider("not-a-provider");
    });
    expect(result.current.provider).toBe("codex");

    act(() => {
      useProvidersStore.getState().setProviders([CLAUDE, CODEX_MISSING]);
    });
    rerender();
    expect(result.current.provider).toBe("claude");
    expect(result.current.available.map((p) => p.kind)).toEqual(["claude"]);
  });

  it("shows the default name of the provider and project until the user types one, and sends none meanwhile", async () => {
    vi.mocked(api.suggestSessionName).mockImplementation((projectId, provider) =>
      Promise.resolve(`${provider} in ${projectId}`),
    );
    open();
    const { result } = renderForm();
    expect(result.current.name).toBe("");
    await waitFor(() => {
      expect(result.current.name).toBe(`claude in ${alpha.id}`);
    });

    act(() => {
      result.current.chooseProvider("codex");
    });
    await waitFor(() => {
      expect(result.current.name).toBe(`codex in ${alpha.id}`);
    });
    act(() => {
      result.current.setProject(beta.id);
    });
    await waitFor(() => {
      expect(result.current.suggestedName).toBe(`codex in ${beta.id}`);
    });

    await act(async () => {
      result.current.submit();
      await Promise.resolve();
    });
    expect(vi.mocked(api.createSession).mock.calls.at(-1)?.[0]).toMatchObject({ projectId: beta.id, name: null });
  });

  it("never replaces what the user typed, nor fills a field the user emptied", async () => {
    open();
    const { result } = renderForm();
    act(() => {
      result.current.changeName("mine");
    });
    act(() => {
      result.current.chooseProvider("codex");
    });
    await waitFor(() => {
      expect(result.current.launch).toEqual(CODEX_DEFAULTS);
    });
    expect(result.current.name).toBe("mine");
    expect(result.current.suggestedName).toBeNull();

    act(() => {
      result.current.changeName("");
    });
    act(() => {
      result.current.chooseProvider("claude");
    });
    await waitFor(() => {
      expect(result.current.launch).toEqual(CLAUDE_DEFAULTS);
    });
    expect(result.current.name).toBe("");
    await act(async () => {
      result.current.submit();
      await Promise.resolve();
    });
    expect(vi.mocked(api.createSession).mock.calls.at(-1)?.[0]).toMatchObject({ name: null });
  });

  it("opens with an empty name when the default one cannot be read", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.suggestSessionName).mockRejectedValue(new Error("ipc"));
    open();
    const { result } = renderForm();
    await waitFor(() => {
      expect(result.current.launch).toEqual(CLAUDE_DEFAULTS);
    });
    expect(result.current.name).toBe("");
    expect(result.current.canCreate).toBe(true);
  });

  it("prefills the launch options per project and provider, and keeps edits to them", async () => {
    open();
    const { result } = renderForm();
    expect(result.current.launch).toBeUndefined();
    await waitFor(() => {
      expect(result.current.launch).toEqual(CLAUDE_DEFAULTS);
    });

    act(() => {
      result.current.changeLaunch({ ...CLAUDE_DEFAULTS, model: "opus" });
    });
    act(() => {
      result.current.chooseProvider("codex");
    });
    await waitFor(() => {
      expect(result.current.launch).toEqual(CODEX_DEFAULTS);
    });
    act(() => {
      result.current.chooseProvider("claude");
    });
    expect(result.current.launch).toEqual({ ...CLAUDE_DEFAULTS, model: "opus" });
  });

  it("cannot create while an extra argument repeats one the app passes itself", async () => {
    open();
    const { result } = renderForm();
    await waitFor(() => {
      expect(result.current.canCreate).toBe(true);
    });
    act(() => {
      result.current.changeLaunch({ ...CLAUDE_DEFAULTS, extraArgs: ["--resume"] });
    });
    expect(result.current.canCreate).toBe(false);
  });

  it("refuses a name that is too long without asking the backend, and clears it on edit", async () => {
    open();
    const onCreated = vi.fn();
    const { result } = renderForm(onCreated);
    await waitFor(() => {
      expect(result.current.canCreate).toBe(true);
    });

    act(() => {
      result.current.changeName("x".repeat(61));
    });
    act(() => {
      result.current.submit();
    });
    expect(result.current.error).toBe("nameTooLong");
    expect(result.current.nameRefused).toBe(true);
    expect(api.createSession).not.toHaveBeenCalled();
    expect(onCreated).not.toHaveBeenCalled();

    act(() => {
      result.current.changeName("short");
    });
    expect(result.current.error).toBeNull();
  });

  it("names the worktree from the project's template until the user types one", () => {
    const withWorktrees = project("gamma", { worktreeMode: "ask", worktreeNameTemplate: "{provider}-{session}" });
    open([withWorktrees], withWorktrees.id);
    const { result } = renderForm();
    expect(result.current.worktreeMode).toBe("ask");
    expect(result.current.withWorktree).toBe(false);

    act(() => {
      result.current.changeCreateWorktree(true);
      result.current.changeName("Fix Login");
    });
    expect(result.current.withWorktree).toBe(true);
    expect(result.current.worktreeName).toBe("claude-fix-login");

    act(() => {
      result.current.changeWorktreeName("mine");
      result.current.changeName("Other");
    });
    expect(result.current.worktreeName).toBe("mine");
  });

  it("has no worktree part for a project whose worktree mode is off", () => {
    open();
    expect(renderForm().result.current.worktreeMode).toBe("off");
    expect(renderForm().result.current.withWorktree).toBe(false);
  });
});
