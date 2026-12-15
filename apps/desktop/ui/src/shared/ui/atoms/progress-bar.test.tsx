import { screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { ProgressBar } from "./progress-bar";

function fill(bar: HTMLElement): HTMLElement {
  return bar.firstElementChild as HTMLElement;
}

describe("ProgressBar", () => {
  it("is a named progressbar with its value, max and text, filled to its share", async () => {
    await renderApp(() => <ProgressBar label="Task progress" value={3} max={8} valueText="3 of 8" />);
    const bar = screen.getByRole("progressbar", { name: "Task progress" });
    expect(bar).toHaveAttribute("aria-valuemin", "0");
    expect(bar).toHaveAttribute("aria-valuemax", "8");
    expect(bar).toHaveAttribute("aria-valuenow", "3");
    expect(bar).toHaveAttribute("aria-valuetext", "3 of 8");
    expect(fill(bar).style.width).toBe("38%");
  });

  it("stays between empty and full (an empty max is empty)", async () => {
    await renderApp(() => (
      <>
        <ProgressBar label="none" value={0} max={0} />
        <ProgressBar label="over" value={150} />
      </>
    ));
    expect(fill(screen.getByRole("progressbar", { name: "none" })).style.width).toBe("0%");
    expect(fill(screen.getByRole("progressbar", { name: "over" })).style.width).toBe("100%");
    expect(screen.getByRole("progressbar", { name: "over" })).toHaveAttribute("aria-valuemax", "100");
  });

  it("pulses without a value while the total is unknown", async () => {
    await renderApp(() => <ProgressBar label="Downloading" value={null} />);
    const bar = screen.getByRole("progressbar", { name: "Downloading" });
    expect(bar).not.toHaveAttribute("aria-valuenow");
    expect(fill(bar).className).toMatch(/\banimate-pulse\b/);
    expect(fill(bar).style.width).toBe("");
  });
});
