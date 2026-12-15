import { screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { Badge } from "./badge";

describe("Badge", () => {
  it("takes its accessible name through props", async () => {
    await renderApp(() => (
      <Badge role="status" aria-label="2 subagents running">
        2
      </Badge>
    ));
    expect(screen.getByRole("status", { name: "2 subagents running" })).toHaveTextContent("2");
  });

  it("renders its variants and tones", async () => {
    await renderApp(() => (
      <>
        <Badge variant="outline" size="xs" data-testid="outline">
          3/8
        </Badge>
        <Badge variant="outline" size="xs" tone="success" data-testid="outline-success">
          8/8
        </Badge>
        <Badge variant="outline" size="xs" tone="danger" data-testid="outline-danger">
          1/8
        </Badge>
        <Badge data-testid="soft">2</Badge>
        <Badge tone="danger" data-testid="soft-danger">
          2
        </Badge>
        <Badge tone="warning" data-testid="soft-warning">
          1
        </Badge>
      </>
    ));
    const cls = (id: string) => screen.getByTestId(id).className;
    expect(cls("outline")).toMatch(/\bborder\b.*\bborder-border\b/);
    expect(cls("outline")).toMatch(/\btext-\[10px\]/);
    expect(cls("outline")).toMatch(/\bleading-4\b/);
    expect(cls("outline-success")).toMatch(/\btext-success\b/);
    expect(cls("outline-danger")).toMatch(/\bborder-destructive\/50\b/);
    expect(cls("soft")).toMatch(/\btext-xs\b/);
    expect(cls("soft")).toMatch(/\btext-muted-foreground\b/);
    expect(cls("soft-danger")).toMatch(/\bbg-destructive\/15\b/);
    expect(cls("soft-danger")).toMatch(/\bfont-semibold\b/);
    expect(cls("soft-warning")).toMatch(/\bbg-warning\/15\b/);
  });

  it("can be a button, keeping its look", async () => {
    const onClick = vi.fn();
    const { user } = await renderApp(() => (
      <Badge asChild tone="warning">
        <button type="button" aria-label="1 request waiting" onClick={onClick}>
          1
        </button>
      </Badge>
    ));
    const button = screen.getByRole("button", { name: "1 request waiting" });
    expect(button.className).toMatch(/\bbg-warning\/15\b/);
    await user.click(button);
    expect(onClick).toHaveBeenCalledOnce();
  });
});
