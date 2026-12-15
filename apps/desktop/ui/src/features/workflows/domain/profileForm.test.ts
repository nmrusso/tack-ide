import { describe, expect, it } from "vitest";
import { detectedSetup, presetProfileOf } from "@/features/workflows/adapters/workflowsApi.fake";
import { blankRow, formOf, initialChoice, initialProfile, moveRow, toProfile } from "./profileForm";

const sdd = () => presetProfileOf("sdd");

describe("profile form", () => {
  it("round-trips a profile", () => {
    expect(toProfile(formOf(sdd()))).toEqual(sdd());
  });

  it("reads a blank ticket regex as no ticket and a blank folder as no {feature}", () => {
    const form = { ...formOf(sdd()), ticketRegex: "  ", ticketUrl: "https://x/{id}", featureDir: "" };
    expect(toProfile(form)).toMatchObject({ ticket: null, feature: null });
  });

  it("keeps markers only for task lists", () => {
    const row = blankRow();
    const form = { ...formOf(sdd()), rows: [{ ...row, artifact: { ...row.artifact, kind: "tasks" as const } }] };
    expect(toProfile(form).artifacts[0]?.markers).toEqual({
      pending: "[ ]",
      inProgress: "[>]",
      done: "[x]",
      blocked: "[!]",
      section: null,
    });
  });

  it("moves rows within bounds", () => {
    const rows = formOf(sdd()).rows;
    expect(moveRow(rows, 1, -1).map((r) => r.artifact.id)).toEqual(["feature", "plan", "tests", "other"]);
    expect(moveRow(rows, 0, -1).map((r) => r.artifact.id)).toEqual(["plan", "feature", "tests", "other"]);
    expect(moveRow(rows, 3, 1).map((r) => r.artifact.id)).toEqual(["plan", "feature", "tests", "other"]);
  });

  it("starts on the preset in effect, Custom for an own profile, else the detected one or SDD", () => {
    expect(initialChoice(detectedSetup("kiro"))).toBe("kiro");
    expect(initialChoice({ ...detectedSetup("sdd"), source: "app", preset: null })).toBe("custom");
    expect(initialChoice({ ...detectedSetup("specKit"), source: "off", preset: null, profile: null })).toBe("specKit");
    expect(initialChoice(detectedSetup(null))).toBe("sdd");
    expect(initialProfile(detectedSetup(null), "custom")).toEqual(sdd());
  });
});
