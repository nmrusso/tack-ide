import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/session-status/adapters/sessionStatusApi";
import { activeSessionPort, useSessionsStore, type SessionView } from "@/features/sessions";
import { i18n } from "@/shared/i18n";
import { attachShortcutDispatcher, resetShortcutHandlers } from "@/shared/shortcuts";
import { useSessionActivity } from "./useSessionActivity";
import { settle } from "@/shared/testing/settle";

vi.mock("@/features/session-status/adapters/sessionStatusApi");

let focusSession: ((sessionId: string) => void) | undefined;
const unlistenFocus = vi.fn();
let detachDispatcher: () => void = () => undefined;

const ctrlShiftJ = () =>
  new KeyboardEvent("keydown", { key: "J", ctrlKey: true, shiftKey: true, bubbles: true, cancelable: true });

function session(id: string): SessionView {
  return {
    id,
    projectId: "p-1",
    provider: "claude",
    name: "Claude 1",
    cwd: "/work",
    status: { state: "idle" },
    tabOrder: 0,
    launchOptions: { provider: "claude", permissionMode: "default", extraArgs: [] },
    dangerous: false,
  };
}

async function mount() {
  const view = renderHook(() => {
    useSessionActivity(activeSessionPort);
  });
  await settle();
  return view;
}

beforeEach(() => {
  resetShortcutHandlers();
  detachDispatcher = attachShortcutDispatcher();
  focusSession = undefined;
  vi.mocked(api.onFocusSession).mockImplementation((listener) => {
    focusSession = listener;
    return Promise.resolve(unlistenFocus);
  });
  vi.mocked(api.setNotificationTexts).mockResolvedValue(undefined);
  vi.mocked(api.setActiveSession).mockResolvedValue(undefined);
  for (const id of ["s-1", "s-2", "s-7"]) useSessionsStore.getState().upsert(session(id));
});

afterEach(() => {
  detachDispatcher();
});

describe("useSessionActivity", () => {
  it("reports the focused pane's session to the backend, and every change of it", async () => {
    await mount();
    expect(api.setActiveSession).toHaveBeenLastCalledWith("s-1");

    act(() => {
      useSessionsStore.getState().activate("s-2");
    });
    act(() => {
      useSessionsStore.getState().activate("s-2");
    });
    act(() => {
      useSessionsStore.getState().clearActive();
    });

    expect(vi.mocked(api.setActiveSession).mock.calls).toEqual([["s-1"], ["s-2"], [null]]);
  });

  it("activates the session whose OS notification was clicked", async () => {
    await mount();

    act(() => {
      focusSession?.("s-7");
    });

    expect(useSessionsStore.getState().activeId).toBe("s-7");
  });

  it("Ctrl+Shift+J activates the next waiting session after the active one", async () => {
    vi.mocked(api.nextWaitingSession).mockResolvedValue("s-2");
    await mount();

    const event = ctrlShiftJ();
    document.body.dispatchEvent(event);
    await settle();

    expect(event.defaultPrevented).toBe(true);
    expect(api.nextWaitingSession).toHaveBeenCalledWith("s-1");
    expect(useSessionsStore.getState().activeId).toBe("s-2");
  });

  it("Ctrl+Shift+J stays put when no other session waits, or the backend fails", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.nextWaitingSession).mockResolvedValueOnce(null).mockRejectedValueOnce(new Error("ipc down"));
    await mount();

    document.body.dispatchEvent(ctrlShiftJ());
    await settle();
    document.body.dispatchEvent(ctrlShiftJ());
    await settle();

    expect(useSessionsStore.getState().activeId).toBe("s-1");
  });

  it("sends the notification texts at startup and again when the language changes", async () => {
    await mount();

    expect(api.setNotificationTexts).toHaveBeenLastCalledWith({
      permission: "Needs your permission to use a tool",
      question: "Has a question for you",
      planApproval: "Wants you to approve its plan",
      waiting: "Is waiting for you",
      finished: "Finished its turn",
      silentAgent: "No activity for {minutes} min",
    });

    await act(() => i18n.changeLanguage("es"));

    expect(api.setNotificationTexts).toHaveBeenLastCalledWith({
      permission: "Necesita tu permiso para usar una herramienta",
      question: "Tiene una pregunta para ti",
      planApproval: "Quiere que apruebes su plan",
      waiting: "Te está esperando",
      finished: "Terminó su turno",
      silentAgent: "Sin actividad hace {minutes} min",
    });
    await act(() => i18n.changeLanguage("en"));
  });

  it("stops listening when unmounted", async () => {
    const view = await mount();

    view.unmount();
    act(() => {
      useSessionsStore.getState().activate("s-2");
    });

    expect(unlistenFocus).toHaveBeenCalled();
    expect(api.setActiveSession).not.toHaveBeenCalledWith("s-2");
    document.body.dispatchEvent(ctrlShiftJ());
    await settle();
    expect(api.nextWaitingSession).not.toHaveBeenCalled();
  });
});
