import { beforeEach, describe, expect, it, vi } from "vitest";
import type { SessionStatusView } from "@/bindings";
import * as api from "@/features/sessions/adapters/sessionsApi";
import { inputBlocker, sendToSession, type InputTarget } from "@/features/sessions";
import { resetSessionsApiFake, session } from "@/features/sessions/testing";
import { useSessionsStore } from "@/features/sessions/ui/stores/sessionsStore";
import { i18n } from "@/shared/i18n";
import { rejectWith } from "@/shared/testing/mockApi";
import { useToastsStore } from "@/shared/state/toasts";

vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) =>
  (await import("@/features/sessions/adapters/sessionsApi.fake")).mockSessionsApi(importOriginal),
);

beforeEach(() => {
  resetSessionsApiFake();
  useSessionsStore.getState().upsert(session("s-1", { status: { state: "idle" }, terminalId: "t-1" }));
  useSessionsStore.getState().upsert(session("s-2", { status: { state: "idle" }, terminalId: "t-2" }));
  useSessionsStore.getState().activate("s-1");
});

describe("sendToSession", () => {
  it("types the text into the session's prompt without submitting it, and its terminal takes the keyboard", async () => {
    await expect(sendToSession("s-2", "/review ")).resolves.toBe(true);

    expect(api.typeIntoSession).toHaveBeenCalledWith("s-2", "/review ");
    expect(useSessionsStore.getState().activeId).toBe("s-2");
    expect(useToastsStore.getState().toasts).toEqual([]);
  });

  it("says why in a toast when the session refuses the text, and leaves the keyboard where it was", async () => {
    vi.mocked(api.typeIntoSession).mockImplementationOnce(() => rejectWith("inputRefused", { message: "awaiting answer" }));

    await expect(sendToSession("s-2", "/review ")).resolves.toBe(false);

    expect(useSessionsStore.getState().activeId).toBe("s-1");
    const [toast] = useToastsStore.getState().toasts;
    expect(toast?.tone).toBe("warning");
    expect(toast?.message).toBe(i18n.t("sessions.errors.inputRefused"));
  });
});

describe("inputBlocker", () => {
  it("tells why a session cannot take text now", () => {
    const target = (status: SessionStatusView, terminalId: string | null = "t-1"): InputTarget => ({
      provider: "claude",
      status,
      terminalId,
    });

    expect(inputBlocker(target({ state: "idle" }))).toBeNull();
    expect(inputBlocker(target({ state: "starting" }))).toBe("starting");
    expect(inputBlocker(target({ state: "waiting", reason: "question" }))).toBe("awaitingAnswer");
    expect(inputBlocker(target({ state: "exited", code: 0 }))).toBe("notRunning");
    expect(inputBlocker(target({ state: "idle" }, null))).toBe("notRunning");
  });
});
