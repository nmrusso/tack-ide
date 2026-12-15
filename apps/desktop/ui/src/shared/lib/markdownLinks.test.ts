import { describe, expect, it } from "vitest";
import { resolveLink } from "./markdownLinks";

describe("resolveLink", () => {
  it("resolves a Markdown link against the document's folder", () => {
    const doc = "/r/docs/guide.md";
    expect(resolveLink(doc, "other.md")).toEqual({ kind: "file", path: "/r/docs/other.md" });
    expect(resolveLink(doc, "../README.md#install")).toEqual({ kind: "file", path: "/r/README.md" });
    expect(resolveLink(doc, "sub%20dir/a.md")).toEqual({ kind: "file", path: "/r/docs/sub dir/a.md" });
    expect(resolveLink(doc, "https://example.com/x")).toEqual({ kind: "external", href: "https://example.com/x" });
    expect(resolveLink(doc, "mailto:someone@example.com")).toEqual({
      kind: "external",
      href: "mailto:someone@example.com",
    });
    expect(resolveLink(doc, "#section")).toEqual({ kind: "anchor", id: "section" });
  });
});
