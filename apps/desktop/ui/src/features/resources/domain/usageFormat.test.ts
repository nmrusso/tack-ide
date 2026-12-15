import { describe, expect, it } from "vitest";
import { coresUsed, cpuLevel, formatMemory, formatCpu, memoryLevel, totalMemoryLevel } from "./usageFormat";

const MiB = 1024 * 1024;
const GiB = 1024 * MiB;

describe("usage format", () => {
  it("formats memory in MB under a gigabyte, GB with one decimal above", () => {
    expect(formatMemory(0, "en")).toBe("0 MB");
    expect(formatMemory(312 * MiB, "en")).toBe("312 MB");
    expect(formatMemory(1.84 * GiB, "en")).toBe("1.8 GB");
    expect(formatMemory(12 * GiB, "en")).toBe("12 GB");
    expect(formatMemory(1.84 * GiB, "es")).toBe("1,8 GB");
  });

  it("formats CPU as a percent of the whole machine, one decimal under 10%, a dash before it is known", () => {
    expect(formatCpu(null, "en")).toBe("—");
    expect(formatCpu(0, "en")).toBe("0%");
    expect(formatCpu(0.44, "en")).toBe("0.4%");
    expect(formatCpu(8.06, "es")).toBe("8,1%");
    expect(formatCpu(12.6, "en")).toBe("13%");
    expect(formatCpu(100, "en")).toBe("100%");
  });

  it("says how many cores a share of the machine is, with one decimal", () => {
    expect(coresUsed(8.125, 16, "en")).toBe("1.3");
    expect(coresUsed(50, 4, "en")).toBe("2");
    expect(coresUsed(8.125, 16, "es")).toBe("1,3");
    expect(coresUsed(0, 8, "en")).toBe("0");
  });

  it("flags CPU by its share of the machine: a quarter is high, half critical", () => {
    expect(cpuLevel(null)).toBe("normal");
    expect(cpuLevel(24.9)).toBe("normal");
    expect(cpuLevel(25)).toBe("high");
    expect(cpuLevel(49.9)).toBe("high");
    expect(cpuLevel(50)).toBe("critical");
  });

  it("flags a row or the total past a lot of memory", () => {
    expect(memoryLevel(1.4 * GiB)).toBe("normal");
    expect(memoryLevel(1.5 * GiB)).toBe("high");
    expect(memoryLevel(4 * GiB)).toBe("critical");
    expect(totalMemoryLevel(3 * GiB)).toBe("normal");
    expect(totalMemoryLevel(4 * GiB)).toBe("high");
    expect(totalMemoryLevel(8 * GiB)).toBe("critical");
  });
});
