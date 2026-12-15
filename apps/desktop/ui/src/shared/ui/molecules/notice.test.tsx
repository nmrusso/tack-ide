import { screen } from "@testing-library/react";
import { TriangleAlert } from "lucide-react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { Notice } from "./notice";

describe("Notice", () => {
  it("is a status named by its title", async () => {
    await renderApp(() => (
      <Notice role="status" layout="banner" tone="warning" icon={TriangleAlert} title="Saving is off">
        The database was written by a newer version.
      </Notice>
    ));
    const notice = screen.getByRole("status", { name: "Saving is off" });
    expect(notice).toHaveTextContent("The database was written by a newer version.");
    expect(notice.className).toMatch(/\bborder-b\b/);
    expect(notice.className).toMatch(/\bbg-warning\/15\b/);
  });

  it("keeps the accessible name it is given over its title", async () => {
    await renderApp(() => (
      <Notice role="status" aria-label="Missing language server" title="rust-analyzer is not installed">
        Install it to get completions.
      </Notice>
    ));
    expect(screen.getByRole("status", { name: "Missing language server" })).toHaveTextContent(
      "rust-analyzer is not installed",
    );
  });

  it("offers a dismiss button with its label", async () => {
    const onDismiss = vi.fn();
    const { user } = await renderApp(() => (
      <Notice role="status" title="Note" dismissLabel="Dismiss" onDismiss={onDismiss}>
        Body
      </Notice>
    ));
    await user.click(screen.getByRole("button", { name: "Dismiss" }));
    expect(onDismiss).toHaveBeenCalledOnce();
  });

  it("renders inline, in its tone, as a span (it can sit inside a label)", async () => {
    await renderApp(() => (
      <label>
        Claude Code
        <Notice layout="inline" tone="warning" icon={TriangleAlert} id="note">
          Not tested with 3.0
        </Notice>
      </label>
    ));
    const note = document.getElementById("note");
    expect(note?.tagName).toBe("SPAN");
    expect(note).toHaveTextContent("Not tested with 3.0");
    expect(note?.className).toMatch(/\btext-warning\b/);
    expect(note?.querySelector("svg")).toHaveAttribute("aria-hidden");
  });
});
