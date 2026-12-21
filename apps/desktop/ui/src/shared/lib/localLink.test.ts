import { expect, it } from "vitest";
import { localLink } from "./localLink";

it("resolves terminal paths and escaped local URLs inside the workspace", () => {
  expect(localLink("/app", "file:///app/a%20b.png#L4")).toBe("/app/a b.png");
  expect(localLink("/app", "./report.csv:10:2")).toBe("/app/report.csv");
  for (const uri of ["file://remote/app/foo", "javascript:foo", "/app-other/foo", "%2e%2e/foo", "file:///tmp/x", "%zz"]) {
    expect(localLink("/app", uri)).toBeNull();
  }
});
