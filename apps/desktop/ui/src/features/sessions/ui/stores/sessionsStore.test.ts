import { act, renderHook } from "@testing-library/react";
import { createElement, type ReactNode, StrictMode } from "react";
import { describe, expect, it } from "vitest";
import { useProjectsStore, useWorkContextStore } from "@/features/projects";
import { alpha, beta } from "@/features/projects/testing";
import { sidebarOrder } from "@/features/sessions/domain/sidebarOrder";
import type { SessionView } from "@/features/sessions/domain/types";
import { useSidebarOrder } from "@/features/sessions/ui/hooks/useSidebarOrder";
import {
  activateNextSession,
  activateSession,
  activateSessionAt,
  focusActiveSession,
} from "@/features/sessions/ui/actions/workContextActions";
import { session as fixture } from "@/features/sessions/domain/sessions.fixtures";
import { useSessionsStore } from "./sessionsStore";

function session(id: string, overrides: Partial<SessionView> = {}): SessionView {
  return fixture(id, { name: null, cwd: "/work/alpha", ...overrides });
}

const store = () => useSessionsStore.getState();
const ids = () => store().sessions.map((s) => s.id);
const activeProject = () => useProjectsStore.getState().activeProjectId;
const WORKTREE = "/work/alpha/.worktrees/x";
/** Picks WORKTREE to look at in alpha, under the active session (as the palette's worktrees do). */
const pickWorktree = () => {
  useWorkContextStore.getState().pin(alpha.id, { path: WORKTREE, sessionId: store().activeId, agentId: null });
};
const picked = () => useWorkContextStore.getState().pinned[alpha.id];

describe("sessions store", () => {
  it("keeps sessions in tab order, whatever order they arrive in", () => {
    store().upsert(session("b", { tabOrder: 2 }));
    store().upsert(session("a", { tabOrder: 1 }));
    store().upsert(session("c", { tabOrder: 3 }));

    expect(ids()).toEqual(["a", "b", "c"]);
  });

  it("updates a known session in place", () => {
    store().upsert(session("a", { tabOrder: 1 }));
    store().upsert(session("b", { tabOrder: 2 }));

    store().upsert(session("a", { tabOrder: 1, name: "fix login" }));

    expect(ids()).toEqual(["a", "b"]);
    expect(store().sessions[0]?.name).toBe("fix login");
  });

  it("makes the first session active", () => {
    store().upsert(session("a", { tabOrder: 1 }));
    store().upsert(session("b", { tabOrder: 2 }));

    expect(store().activeId).toBe("a");
  });

  it("asks for focus on every activation, even of the active session", () => {
    store().upsert(session("a"));
    const before = store().focusRequest;

    store().activate("a");
    store().activate("a");

    expect(store().focusRequest).toBe(before + 2);
  });

  it("activates as a plain setter: the project and a picked worktree stay (the use case moves them)", () => {
    useProjectsStore.setState({ projects: [alpha, beta], activeProjectId: alpha.id });
    store().upsert(session("a"));
    store().upsert(session("b", { projectId: beta.id, tabOrder: 1 }));
    pickWorktree();
    const projects = useProjectsStore.getState();

    store().activate("b");
    expect(store().activeId).toBe("b");
    expect(useProjectsStore.getState()).toBe(projects);

    store().activate("a");
    expect(picked()).toEqual({ path: WORKTREE, sessionId: "a", agentId: null });
  });

  it("ignores the activation of a session it does not know", () => {
    store().upsert(session("a"));
    const before = store().focusRequest;

    store().activate("gone");

    expect(store().activeId).toBe("a");
    expect(store().focusRequest).toBe(before);
  });

  it("closing the active tab activates the next one (or the previous one if it was last)", () => {
    for (const [i, id] of ["a", "b", "c"].entries()) store().upsert(session(id, { tabOrder: i }));
    store().activate("b");
    const before = store().focusRequest;

    store().remove("b", [alpha]);
    expect(store().activeId).toBe("c");
    expect(store().focusRequest).toBe(before + 1);

    store().remove("c", [alpha]);
    expect(store().activeId).toBe("a");

    store().remove("a", [alpha]);
    expect(store().activeId).toBeNull();
  });

  it("closing another tab keeps the active one", () => {
    store().upsert(session("a", { tabOrder: 0 }));
    store().upsert(session("b", { tabOrder: 1 }));

    store().remove("b", [alpha]);

    expect(store().activeId).toBe("a");
  });

  it("puts the tabs in the order the backend returns", () => {
    for (const [i, id] of ["a", "b", "c"].entries()) store().upsert(session(id, { tabOrder: i }));

    store().setOrder([
      session("c", { tabOrder: 0 }),
      session("a", { tabOrder: 1 }),
      session("b", { tabOrder: 2 }),
    ]);

    expect(ids()).toEqual(["c", "a", "b"]);
  });

  it("changes a session's status and name", () => {
    store().upsert(session("a"));

    store().setStatus("a", { state: "exited", code: 2 });
    store().setName("a", "review");

    expect(store().sessions[0]).toMatchObject({ status: { state: "exited", code: 2 }, name: "review" });
  });

  it("orders sessions as the sidebar does: by the project order it is given, then tab order", () => {
    store().upsert(session("b1", { tabOrder: 0, projectId: beta.id }));
    store().upsert(session("a1", { tabOrder: 1 }));
    store().upsert(session("b2", { tabOrder: 2, projectId: beta.id }));
    store().upsert(session("a2", { tabOrder: 3 }));
    store().upsert(session("x1", { tabOrder: 4, projectId: "p-unknown" }));

    expect(sidebarOrder(store().sessions, [alpha, beta]).map((s) => s.id)).toEqual(["a1", "a2", "b1", "b2", "x1"]);
    expect(sidebarOrder(store().sessions, [beta, alpha]).map((s) => s.id)).toEqual(["b1", "b2", "a1", "a2", "x1"]);
  });

  it("closing the active session hands over to another one of its project first, in the order it is given", () => {
    store().upsert(session("a1", { tabOrder: 0 }));
    store().upsert(session("a2", { tabOrder: 1 }));
    store().upsert(session("b1", { tabOrder: 2, projectId: beta.id }));
    store().activate("a2");

    store().remove("a2", [alpha, beta]);
    expect(store().activeId).toBe("a1");
    store().remove("a1", [beta, alpha]);
    expect(store().activeId).toBe("b1");
  });

  it("can have no active session (an empty pane has the focus)", () => {
    store().upsert(session("a"));

    store().clearActive();

    expect(store().activeId).toBeNull();
  });
});

/** a1, a2 in alpha; b1, b2 in beta (tab orders interleaved); projects opened alpha first; a1 active. */
function seed(): void {
  useProjectsStore.setState({ projects: [alpha, beta], activeProjectId: alpha.id });
  store().upsert(session("b1", { tabOrder: 0, projectId: beta.id }));
  store().upsert(session("a1", { tabOrder: 1 }));
  store().upsert(session("b2", { tabOrder: 2, projectId: beta.id }));
  store().upsert(session("a2", { tabOrder: 3 }));
  store().activate("a1");
}

describe("activating a session (the use cases around the store's setter)", () => {
  it("makes its project the active one and its terminal take the focus", () => {
    seed();
    const before = store().focusRequest;

    activateSession("b2");

    expect(store().activeId).toBe("b2");
    expect(store().focusRequest).toBe(before + 1);
    expect(activeProject()).toBe(beta.id);
  });

  it("drops a worktree picked to look at when another session is selected, not on the same one", () => {
    seed();
    pickWorktree();

    activateSession("a1");
    expect(picked()).toMatchObject({ path: WORKTREE });

    activateSession("a2");
    activateSession("a1");
    expect(picked()).toBeUndefined();
  });

  it("does nothing for a session it does not know", () => {
    seed();
    pickWorktree();

    activateSession("gone");

    expect(store().activeId).toBe("a1");
    expect(activeProject()).toBe(alpha.id);
    expect(picked()).toMatchObject({ path: WORKTREE });
  });

  it("goes to the n-th session in sidebar order, and ignores slots with none", () => {
    seed();

    activateSessionAt(2);
    expect(store().activeId).toBe("b1");
    expect(activeProject()).toBe(beta.id);

    activateSessionAt(7);
    expect(store().activeId).toBe("b1");
  });

  it("cycles through the sessions in sidebar order, wrapping around", () => {
    seed();

    activateNextSession(1);
    expect(store().activeId).toBe("a2");
    activateNextSession(1);
    expect(store().activeId).toBe("b1");
    activateNextSession(-1);
    activateNextSession(-1);
    activateNextSession(-1);
    expect(store().activeId).toBe("b2");
  });

  it("goes by the current project order", () => {
    seed();
    useProjectsStore.setState({ projects: [beta, alpha] });

    activateSessionAt(0);

    expect(store().activeId).toBe("b1");
  });

  it("starts from the first session when none is active", () => {
    seed();
    store().clearActive();

    activateNextSession(-1);

    expect(store().activeId).toBe("a1");
  });

  it("hands the keyboard back to the active session's terminal (Esc from the files panel)", () => {
    seed();
    const before = store().focusRequest;

    focusActiveSession();

    expect(store().activeId).toBe("a1");
    expect(store().focusRequest).toBe(before + 1);
  });

  it("asks for no focus without an active session", () => {
    focusActiveSession();

    expect(store().focusRequest).toBe(0);
  });
});

const strict = ({ children }: { children: ReactNode }) => createElement(StrictMode, null, children);

describe("useSidebarOrder", () => {
  it("follows a project reorder, not only a session change", () => {
    useProjectsStore.setState({ projects: [alpha, beta] });
    store().upsert(session("b1", { tabOrder: 0, projectId: beta.id }));
    store().upsert(session("a1", { tabOrder: 1 }));
    const { result } = renderHook(() => useSidebarOrder(), { wrapper: strict });
    expect(result.current.map((s) => s.id)).toEqual(["a1", "b1"]);

    act(() => {
      useProjectsStore.setState({ projects: [beta, alpha] });
    });

    expect(result.current.map((s) => s.id)).toEqual(["b1", "a1"]);
  });

  it("keeps the same list while nothing it shows changes", () => {
    useProjectsStore.setState({ projects: [alpha] });
    store().upsert(session("a1"));
    const { result } = renderHook(() => useSidebarOrder(), { wrapper: strict });
    const first = result.current;

    act(() => {
      store().clearActive();
    });

    expect(result.current).toBe(first);
  });
});
