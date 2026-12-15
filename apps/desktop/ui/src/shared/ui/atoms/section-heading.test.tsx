import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { SectionHeading } from "./section-heading";

describe("SectionHeading", () => {
  it("is a heading tinted by its kind, with an optional count", () => {
    render(
      <>
        <SectionHeading tone="amber" count={3}>
          Uncommitted
        </SectionHeading>
        <SectionHeading tone="blue">On the branch</SectionHeading>
      </>,
    );
    const uncommitted = screen.getByRole("heading", { name: /Uncommitted/ });
    expect(uncommitted).toHaveAttribute("data-section-tone", "amber");
    expect(uncommitted).toHaveTextContent("Uncommitted3");
    expect(uncommitted.className).toMatch(/bg-section-amber/);
    expect(screen.getByRole("heading", { name: "On the branch" })).toHaveAttribute("data-section-tone", "blue");
  });
});
