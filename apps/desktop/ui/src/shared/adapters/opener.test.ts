import { openUrl } from "@tauri-apps/plugin-opener";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { isWebUrl, openExternal } from "./opener";

vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn() }));

beforeEach(() => {
  vi.mocked(openUrl).mockReset();
  vi.mocked(openUrl).mockResolvedValue(undefined);
});

describe("openExternal", () => {
  it("opens http and https addresses in the browser", async () => {
    await expect(openExternal("https://tracker.example.com/issue/1")).resolves.toBe(true);
    await expect(openExternal("http://localhost:5173/")).resolves.toBe(true);

    expect(vi.mocked(openUrl).mock.calls).toEqual([["https://tracker.example.com/issue/1"], ["http://localhost:5173/"]]);
  });

  it("refuses every other scheme, and text that is not a URL", async () => {
    for (const url of ["file:///etc/passwd", "javascript:alert(1)", "vscode://open", "mailto:a@b.c", "not a url"]) {
      expect(isWebUrl(url)).toBe(false);
      await expect(openExternal(url)).resolves.toBe(false);
    }
    expect(openUrl).not.toHaveBeenCalled();
  });

  it("survives the plugin failing", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(openUrl).mockRejectedValue(new Error("denied"));

    await expect(openExternal("https://example.com")).resolves.toBe(false);
  });
});
