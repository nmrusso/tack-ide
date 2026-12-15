import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ProviderView } from "@/bindings";
import * as providersApi from "@/features/providers/adapters/providersApi";
import { loadProviders, useProvidersStore } from "./providersStore";

vi.mock("@/features/providers/adapters/providersApi");

const CLAUDE: ProviderView = {
  kind: "claude",
  status: { state: "available", binaryPath: "/usr/bin/claude", version: "2.1.346 (Claude Code)" },
  cliCompatibility: { state: "tested", testedRange: "2.1.x" },
};

const providers = () => useProvidersStore.getState().providers;

beforeEach(() => {
  vi.spyOn(console, "warn").mockImplementation(() => undefined);
});

describe("providers store", () => {
  it("knows no providers until the first detection answers", async () => {
    expect(providers()).toBeNull();

    vi.mocked(providersApi.listProviders).mockResolvedValue([CLAUDE]);
    await loadProviders();

    expect(providers()).toEqual([CLAUDE]);
  });

  it("keeps the last detection when a new one fails", async () => {
    vi.mocked(providersApi.listProviders).mockResolvedValueOnce([CLAUDE]).mockRejectedValueOnce(new Error("ipc"));

    await loadProviders();
    await loadProviders();

    expect(providers()).toEqual([CLAUDE]);
  });

  it("knows there are none when the first detection fails", async () => {
    vi.mocked(providersApi.listProviders).mockRejectedValue(new Error("ipc"));

    await loadProviders();

    expect(providers()).toEqual([]);
  });
});
