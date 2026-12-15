import { describe, expect, it } from "vitest";
import { formatDateTime, formatRelativeTime } from "./relativeTime";

const NOW = Date.UTC(2026, 11, 13, 12, 0, 0);
const SECOND = 1000;
const MINUTE = 60 * SECOND;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

describe("formatRelativeTime", () => {
  it.each([
    [10 * SECOND, "now"],
    [5 * MINUTE, "5 minutes ago"],
    [3 * HOUR, "3 hours ago"],
    [DAY, "yesterday"],
    [3 * DAY, "3 days ago"],
    [14 * DAY, "2 weeks ago"],
    [60 * DAY, "2 months ago"],
    [800 * DAY, "2 years ago"],
  ])("%d ms ago reads %s in English", (ago, text) => {
    expect(formatRelativeTime(NOW - ago, NOW, "en")).toBe(text);
  });

  it("speaks the UI language", () => {
    expect(formatRelativeTime(NOW - 5 * MINUTE, NOW, "es")).toBe("hace 5 minutos");
    expect(formatRelativeTime(NOW - DAY, NOW, "es")).toBe("ayer");
  });

  it("narrow takes little room", () => {
    expect(formatRelativeTime(NOW - 3 * HOUR, NOW, "en", "narrow")).toBe("3h ago");
    expect(formatRelativeTime(NOW - 3 * HOUR, NOW, "es", "narrow")).toBe("hace 3 h");
  });

  it("treats a timestamp slightly in the future (clock skew) as now", () => {
    expect(formatRelativeTime(NOW + 30 * SECOND, NOW, "en")).toBe("now");
  });
});

describe("formatDateTime", () => {
  it("formats an absolute date and time in the UI language", () => {
    expect(formatDateTime(NOW, "en")).toMatch(/2026/);
    expect(formatDateTime(NOW, "es")).toMatch(/dic/);
  });
});
