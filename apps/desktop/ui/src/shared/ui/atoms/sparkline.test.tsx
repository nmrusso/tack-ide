import { screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { Sparkline } from "./sparkline";

function line(container: HTMLElement): string | null {
  return container.querySelector("polyline")?.getAttribute("points") ?? null;
}

describe("Sparkline", () => {
  it("is decorative and draws nothing with fewer than two points", async () => {
    const { view } = await renderApp(() => <Sparkline points={[5]} scale={25} />);
    const svg = view.container.querySelector("svg");
    expect(svg).toHaveAttribute("aria-hidden", "true");
    expect(svg).toHaveAttribute("width", "64");
    expect(line(view.container)).toBeNull();
  });

  it("reaches the top at its scale, or at its own peak above it", async () => {
    await renderApp(() => (
      <>
        <div data-testid="scaled">
          <Sparkline points={[0, 25]} scale={25} />
        </div>
        <div data-testid="peak">
          <Sparkline points={[0, 50]} scale={25} />
        </div>
        <div data-testid="half">
          <Sparkline points={[0, 25]} scale={50} />
        </div>
      </>
    ));
    const of = (id: string) => line(screen.getByTestId(id));
    expect(of("scaled")).toBe("0.0,15.0 64.0,1.0");
    expect(of("peak")).toBe("0.0,15.0 64.0,1.0");
    expect(of("half")).toBe("0.0,15.0 64.0,8.0");
  });
});
