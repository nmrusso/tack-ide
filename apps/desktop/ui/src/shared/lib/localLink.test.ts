import { expect, it } from "vitest";
import { localLink } from "./localLink";

it("resolves terminal paths and escaped local URLs inside the workspace", () => {
  expect(localLink("/app", "file:///app/a%20b.png#L4")).toBe("/app/a b.png");
  expect(localLink("/app", "./report.csv:10:2")).toBe("/app/report.csv");
  expect(localLink("/app", "~backup/a.txt")).toBe("/app/~backup/a.txt");
  for (const uri of ["file://remote/app/foo", "javascript:foo", "/app-other/foo", "%2e%2e/foo", "file:///tmp/x", "%zz", "~/x.png", "~"]) {
    expect(localLink("/app", uri)).toBeNull();
  }
});

it("leaves out the place in the file a link points at, never a part of its name", () => {
  expect(localLink("/app", "docs/a.md#intro")).toBe("/app/docs/a.md");
  expect(localLink("/app", "docs/a.md?raw=1.2#intro")).toBe("/app/docs/a.md");
  expect(localLink("/app", "README#intro")).toBe("/app/README");
  expect(localLink("/app", "docs/a#b.png:4")).toBe("/app/docs/a#b.png");
  expect(localLink("/app", "docs/#1/a.png")).toBe("/app/docs/#1/a.png");
  expect(localLink("/app", "docs/diseño(1)+b.png")).toBe("/app/docs/diseño(1)+b.png");
});
