import { beforeEach, describe, expect, it, vi } from "vitest";
import { commands } from "@/bindings";
import { isWebUrl, openExternal } from "./opener";

vi.mock("@/bindings", () => ({ commands: { openWebPage: vi.fn() } }));

const openWebPage = vi.mocked(commands.openWebPage);

beforeEach(() => {
  openWebPage.mockReset();
  openWebPage.mockResolvedValue(true);
});

describe("openExternal", () => {
  it("opens http and https addresses in the browser", async () => {
    await expect(openExternal("https://tracker.example.com/issue/1")).resolves.toBe(true);
    await expect(openExternal("http://localhost:5173/")).resolves.toBe(true);

    expect(openWebPage.mock.calls).toEqual([["https://tracker.example.com/issue/1"], ["http://localhost:5173/"]]);
  });

  it("refuses every other scheme, and text that is not a URL", async () => {
    for (const url of ["file:///etc/passwd", "javascript:alert(1)", "vscode://open", "mailto:a@b.c", "not a url"]) {
      expect(isWebUrl(url)).toBe(false);
      await expect(openExternal(url)).resolves.toBe(false);
    }
    expect(openWebPage).not.toHaveBeenCalled();
  });

  it("says when the browser could not be asked to", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    openWebPage.mockResolvedValueOnce(false);
    await expect(openExternal("https://example.com")).resolves.toBe(false);

    openWebPage.mockRejectedValue(new Error("denied"));

    await expect(openExternal("https://example.com")).resolves.toBe(false);
  });
});
