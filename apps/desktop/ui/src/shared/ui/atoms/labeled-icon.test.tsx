import { screen } from "@testing-library/react";
import { Sparkles } from "lucide-react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { LabeledIcon } from "./labeled-icon";

describe("LabeledIcon", () => {
  it("is an image named by its label, the label as tooltip unless another is given", async () => {
    await renderApp(() => (
      <>
        <LabeledIcon label="Skill" tone="muted">
          <Sparkles aria-hidden className="size-3.5" />
        </LabeledIcon>
        <LabeledIcon label="Dangerous mode" title="Runs without approvals" tone="danger">
          <Sparkles aria-hidden className="size-3.5" />
        </LabeledIcon>
        <LabeledIcon label="Running" data-running-indicator="">
          <span aria-hidden />
        </LabeledIcon>
      </>
    ));
    const skill = screen.getByRole("img", { name: "Skill" });
    expect(skill).toHaveAttribute("title", "Skill");
    expect(skill.className).toMatch(/\btext-muted-foreground\b/);
    const danger = screen.getByRole("img", { name: "Dangerous mode" });
    expect(danger).toHaveAttribute("title", "Runs without approvals");
    expect(danger.className).toMatch(/\btext-destructive\b/);
    const running = screen.getByRole("img", { name: "Running" });
    expect(running).toHaveAttribute("data-running-indicator", "");
    expect(running.className).not.toMatch(/text-/);
  });
});
