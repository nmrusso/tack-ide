import { describe, expect, it } from "vitest";
import { formatBytes, formatDuration } from "./format";

const KiB = 1024;
const MiB = 1024 * KiB;
const GiB = 1024 * MiB;

describe("formatBytes", () => {
  it.each([
    [0, "en", "0 byte"],
    [512, "en", "512 byte"],
    [2 * KiB, "en", "2 kB"],
    [5.25 * MiB, "en", "5.3 MB"],
    [1.8 * GiB, "en", "1.8 GB"],
    [512, "es", "512 B"],
    [5.25 * MiB, "es", "5,3 MB"],
    [1.8 * GiB, "es", "1,8 GB"],
  ])("%d bytes in %s reads %s", (bytes, language, text) => {
    expect(formatBytes(bytes, language)).toBe(text);
  });

  it("starts at a given unit and takes its own decimals", () => {
    expect(formatBytes(200 * KiB, "en", { minUnit: "megabyte" })).toBe("0.2 MB");
    expect(formatBytes(312.4 * MiB, "en", { minUnit: "megabyte", maximumFractionDigits: 0 })).toBe("312 MB");
    expect(formatBytes(312.4 * MiB, "es", { minUnit: "megabyte", maximumFractionDigits: 0 })).toBe("312 MB");
  });

  it("stops at terabytes", () => {
    expect(formatBytes(2048 * 1024 * GiB, "en")).toBe("2,048 TB");
  });
});

describe("formatDuration", () => {
  it.each([
    [45_000, "en", "45s"],
    [185_000, "en", "3m 05s"],
    [3_720_000, "en", "1h 02m"],
    [45_000, "es", "45s"],
    [185_000, "es", "3min 05s"],
    [3_720_000, "es", "1h 02min"],
  ])("%d ms in %s reads %s", (ms, language, text) => {
    expect(formatDuration(ms, language)).toBe(text);
  });

  it("counts a negative duration as zero", () => {
    expect(formatDuration(-5_000, "en")).toBe("0s");
  });
});
