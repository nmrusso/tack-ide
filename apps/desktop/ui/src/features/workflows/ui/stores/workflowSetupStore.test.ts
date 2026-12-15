import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/workflows/adapters/workflowsApi";
import {
  detectedSetup,
  installFakeBackend,
  presetProfileOf,
  PROJECT_ID,
  sddBackend,
  type FakeWorkflowsBackend,
} from "@/features/workflows/adapters/workflowsApi.fake";
import { useWorkflowSetupStore } from "./workflowSetupStore";

vi.mock("@/features/workflows/adapters/workflowsApi", async (importOriginal) => {
  const fake = await import("@/features/workflows/adapters/workflowsApi.fake");
  return fake.mockWorkflowsApi(importOriginal);
});

let backend: FakeWorkflowsBackend;
const state = () => useWorkflowSetupStore.getState();

beforeEach(() => {
  backend = sddBackend();
  installFakeBackend(api, backend);
});

describe("workflow setup store", () => {
  it("loads a project's setup", async () => {
    await state().load(PROJECT_ID);

    expect(api.getSetup).toHaveBeenCalledWith(PROJECT_ID);
    expect(state().status).toBe("ready");
    expect(state().setup).toEqual(detectedSetup("sdd"));
  });

  it("keeps why the setup could not be read", async () => {
    vi.mocked(api.getSetup).mockRejectedValueOnce({ kind: "unknownProject", message: "gone" });

    await state().load(PROJECT_ID);

    expect(state().status).toBe("error");
    expect(state().loadError).toEqual({ kind: "unknownProject", message: "gone" });
  });

  it("saves a preset or a profile of the user's own and shows the setup the backend answers", async () => {
    await state().load(PROJECT_ID);

    expect(await state().save({ preset: "kiro" })).toBe(true);
    expect(api.savePreset).toHaveBeenCalledWith(PROJECT_ID, "kiro");
    expect(state().setup).toMatchObject({ source: "app", preset: "kiro" });

    const own = { ...presetProfileOf("sdd"), name: "Mine" };
    expect(await state().save({ profile: own })).toBe(true);
    expect(api.saveCustomProfile).toHaveBeenCalledWith(PROJECT_ID, own);
    expect(state().setup).toMatchObject({ source: "app", preset: null, profile: { name: "Mine" } });
    expect(state().busy).toBeNull();
  });

  it("keeps the backend's reason when it refuses a profile", async () => {
    await state().load(PROJECT_ID);
    vi.mocked(api.saveCustomProfile).mockRejectedValueOnce({ kind: "invalidProfile", message: "bad regex" });

    expect(await state().save({ profile: presetProfileOf("sdd") })).toBe(false);

    expect(state().actionError).toEqual({ kind: "invalidProfile", message: "bad regex" });
    expect(state().setup?.source).toBe("detected");
  });

  it("turns the workflow off and back on (to the detected convention)", async () => {
    await state().load(PROJECT_ID);

    await state().setOff(true);
    expect(api.setOff).toHaveBeenCalledWith(PROJECT_ID, true);
    expect(state().setup?.source).toBe("off");

    await state().setOff(false);
    expect(state().setup?.source).toBe("detected");
  });

  it("exports the profile in effect to the repository", async () => {
    await state().load(PROJECT_ID);

    expect(await state().exportToRepo()).toBe(true);

    expect(api.exportToRepo).toHaveBeenCalledWith(PROJECT_ID);
    expect(state().setup?.source).toBe("repo");
  });

  it("drops answers about a project that is no longer shown", async () => {
    let release: (() => void) | undefined;
    vi.mocked(api.getSetup).mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          release = () => {
            resolve(detectedSetup("kiro"));
          };
        }),
    );
    const loading = state().load(PROJECT_ID);
    state().close();
    release?.();
    await loading;

    expect(state().projectId).toBeNull();
    expect(state().setup).toBeNull();
  });
});
