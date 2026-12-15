import { afterEach, describe, expect, it } from "vitest";
import { loadDismissedCliNotices, saveDismissedCliNotices } from "./cliNoticeStorage";

const KEY = "tack-ide.dismissedCliNotices";

afterEach(() => {
  localStorage.clear();
});

describe("cliNoticeStorage", () => {
  it("reads back the dismissed keys it saved", () => {
    saveDismissedCliNotices(["claude 9.9.9"]);
    expect(loadDismissedCliNotices()).toEqual(["claude 9.9.9"]);
  });

  it("keeps the keys an older entry saved, without the non-strings", () => {
    localStorage.setItem(KEY, JSON.stringify({ version: 1, dismissed: ["codex 1.0.0", 7] }));
    expect(loadDismissedCliNotices()).toEqual(["codex 1.0.0"]);
  });

  it("reads none from another version or broken JSON", () => {
    localStorage.setItem(KEY, JSON.stringify({ version: 2, value: ["codex 1.0.0"] }));
    expect(loadDismissedCliNotices()).toEqual([]);
    localStorage.setItem(KEY, "{not json");
    expect(loadDismissedCliNotices()).toEqual([]);
  });
});
