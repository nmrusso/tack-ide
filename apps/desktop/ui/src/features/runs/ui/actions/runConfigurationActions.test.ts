import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/runs/adapters/runsApi";
import { runConfiguration } from "../../domain/runs.fixtures";
import { emptyRunForm } from "../../domain/runConfigurationForm";
import { configurationsKey } from "../../domain/runs";
import { useRunsStore } from "../stores/runsStore";
import { deleteRunConfiguration, saveRunConfiguration } from "./runConfigurationActions";

vi.mock("@/features/runs/adapters/runsApi", async (importOriginal) =>
  (await import("@/features/runs/adapters/runsApi.fake")).mockRunsApi(importOriginal),
);

const mine = runConfiguration({ key: "user:1", name: "api", command: "cargo run", origin: "userDefined", saved: true });

/** The project's lists the app already read: its root, one of its worktrees, and another project's. */
async function listed(): Promise<void> {
  vi.mocked(api.listRunConfigurations).mockResolvedValue([mine]);
  const store = useRunsStore.getState();
  await store.loadConfigurations("p-alpha", "/work/alpha");
  await store.loadConfigurations("p-alpha", "/work/alpha/.claude/worktrees/feature");
  await store.loadConfigurations("p-beta", "/work/beta");
  vi.mocked(api.listRunConfigurations).mockClear();
}

beforeEach(() => {
  useRunsStore.setState({ configurations: {} });
});

describe("run configuration use cases (Project settings → Run)", () => {
  it("saves the form's configuration and reads every list of that project again", async () => {
    await listed();
    vi.mocked(api.saveRunConfiguration).mockResolvedValue(mine);
    const form = { ...emptyRunForm(), name: "web", command: "pnpm dev" };

    await saveRunConfiguration("p-alpha", form);

    expect(api.saveRunConfiguration).toHaveBeenCalledWith(expect.objectContaining({ projectId: "p-alpha", name: "web", command: "pnpm dev" }));
    expect(vi.mocked(api.listRunConfigurations).mock.calls.sort()).toEqual([
      ["p-alpha", "/work/alpha"],
      ["p-alpha", "/work/alpha/.claude/worktrees/feature"],
    ]);
  });

  it("deletes a configuration and reads its project's lists again", async () => {
    await listed();
    vi.mocked(api.deleteRunConfiguration).mockResolvedValue();

    await deleteRunConfiguration(mine);

    expect(api.deleteRunConfiguration).toHaveBeenCalledWith(mine.projectId, "user:1");
    expect(api.listRunConfigurations).toHaveBeenCalledWith(mine.projectId, expect.anything());
    expect(useRunsStore.getState().configurations[configurationsKey("p-beta", "/work/beta")]?.state).toBe("loaded");
  });

  it("rejects with the backend's failure and reads nothing again", async () => {
    await listed();
    const failure = { kind: "configurationNotFound", message: "" };
    vi.mocked(api.deleteRunConfiguration).mockRejectedValue(failure);

    await expect(deleteRunConfiguration(mine)).rejects.toBe(failure);

    expect(api.listRunConfigurations).not.toHaveBeenCalled();
  });
});
