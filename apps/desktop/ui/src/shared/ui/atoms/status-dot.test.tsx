import { screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { StatusDot } from "./status-dot";

describe("StatusDot", () => {
  it("is decorative without a label, named with one", async () => {
    const { view } = await renderApp(() => (
      <>
        <StatusDot tone="success" data-testid="plain" />
        <StatusDot tone="foreground" label="Unsaved" />
      </>
    ));
    expect(screen.getByTestId("plain")).toHaveAttribute("aria-hidden", "true");
    const named = screen.getByRole("img", { name: "Unsaved" });
    expect(named).toHaveAttribute("title", "Unsaved");
    expect(view.container.querySelectorAll("[role=img]")).toHaveLength(1);
  });

  it("renders its tones, sizes, pulse and halo", async () => {
    await renderApp(() => (
      <>
        <StatusDot tone="success" data-testid="success" />
        <StatusDot tone="warning" size="md" halo data-testid="warning" />
        <StatusDot tone="info" pulse data-testid="info" />
        <StatusDot tone="outline" data-testid="outline" />
        <StatusDot tone="info-outline" data-testid="info-outline" />
        <StatusDot className="bg-git-added" data-testid="custom" />
      </>
    ));
    const cls = (id: string) => screen.getByTestId(id).className;
    expect(cls("success")).toMatch(/\bsize-1\.5\b/);
    expect(cls("success")).toMatch(/\brounded-full\b/);
    expect(cls("success")).toMatch(/\bbg-success\b/);
    expect(cls("warning")).toMatch(/\bsize-2\b/);
    expect(cls("warning")).toMatch(/\bring-2\b/);
    expect(cls("warning")).toMatch(/\bring-warning\/30\b/);
    expect(cls("info")).toMatch(/\banimate-pulse\b/);
    expect(cls("success")).not.toMatch(/animate-pulse|ring-2/);
    expect(cls("outline")).toMatch(/\bborder-muted-foreground\/60\b/);
    expect(cls("info-outline")).toMatch(/\bborder-sky-500\b/);
    expect(cls("info-outline")).toMatch(/\bbg-transparent\b/);
    expect(cls("custom")).toMatch(/\bbg-git-added\b/);
  });
});
