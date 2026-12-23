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

  it("belongs to the project it opened for while that is open; opened from elsewhere, or once it closes, to none", () => {
    open([alpha, beta], alpha.id);
    expect(renderForm().result.current.openedFor).toBeNull();

    open([alpha, beta], alpha.id, "p-gone");
    expect(renderForm().result.current.openedFor).toBeNull();

    open([alpha, beta], alpha.id, beta.id);
    const { result } = renderForm();
    expect(result.current.openedFor).toEqual(beta);
    act(() => {
      useProjectsStore.setState({ projects: [alpha] });
    });
    expect(result.current.openedFor).toBeNull();
    expect(result.current.project).toBe(alpha.id);
  });

  it("creates the session unnamed, in the chosen project (S18)", async () => {
    open();
    const onCreated = vi.fn();
    const { result } = renderForm(onCreated);
    act(() => {
      result.current.setProject(beta.id);
    });
    await act(async () => {
      result.current.submit();
      await Promise.resolve();
    });
    expect(vi.mocked(api.createSession).mock.calls.at(-1)?.[0]).toMatchObject({ projectId: beta.id, name: null });
    await waitFor(() => {
      expect(onCreated).toHaveBeenCalledOnce();
    });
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

  it("names the worktree from the project's template and the default name of the provider and project, until the user types one", async () => {
    vi.mocked(api.suggestSessionName).mockImplementation((projectId, provider) =>
      Promise.resolve(`${provider} in ${projectId}`),
    );
    const gamma = project("gamma", { worktreeMode: "ask", worktreeNameTemplate: "{session}" });
    const delta = project("delta", { worktreeMode: "create", worktreeNameTemplate: "{provider}-{session}" });
    open([gamma, delta], gamma.id);
    const { result } = renderForm();
    expect(result.current.worktreeMode).toBe("ask");
    expect(result.current.withWorktree).toBe(false);
    expect(result.current.worktreeName).toBe("");

    act(() => {
      result.current.changeCreateWorktree(true);
    });
    expect(result.current.withWorktree).toBe(true);
    await waitFor(() => {
      expect(result.current.worktreeName).toBe(`claude-in-${gamma.id}`);
    });

    act(() => {
      result.current.chooseProvider("codex");
      result.current.setProject(delta.id);
    });
    await waitFor(() => {
      expect(result.current.worktreeName).toBe(`codex-codex-in-${delta.id}`);
    });

    act(() => {
      result.current.changeWorktreeName("mine");
    });
    act(() => {
      result.current.chooseProvider("claude");
    });
    expect(result.current.worktreeName).toBe("mine");
  });

  it("leaves the worktree's name empty when the default name cannot be read, and still creates", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.suggestSessionName).mockRejectedValue(new Error("ipc"));
    const gamma = project("gamma", { worktreeMode: "create" });
    open([gamma], gamma.id);
    const { result } = renderForm();
    await waitFor(() => {
      expect(result.current.launch).toEqual(CLAUDE_DEFAULTS);
    });
    expect(result.current.worktreeName).toBe("");
    expect(result.current.canCreate).toBe(true);
  });

  it("has no worktree part for a project whose worktree mode is off", () => {
    open();
    expect(renderForm().result.current.worktreeMode).toBe("off");
    expect(renderForm().result.current.withWorktree).toBe(false);
  });
});
