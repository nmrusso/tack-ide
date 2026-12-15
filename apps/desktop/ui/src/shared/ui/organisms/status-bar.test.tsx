import { screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { StatusBar } from "./status-bar";

describe("StatusBar", () => {
  it("lays out its start controls, the session, a status and its end controls along the bottom", async () => {
    await renderApp(() => (
      <StatusBar
        label="Bottom bar"
        start={<button type="button">first</button>}
        session={<span>the session</span>}
        status="all good"
        end={<button type="button">last</button>}
      />
    ));

    const bar = screen.getByRole("contentinfo", { name: "Bottom bar" });
    expect(bar).toHaveTextContent(/^firstthe sessionall goodlast$/);
    expect(screen.getByText("all good")).toHaveClass("shrink-0");
  });

  it("leaves no room for a status it does not have", async () => {
    await renderApp(() => <StatusBar label="Bottom bar" session="idle" />);
    expect(screen.getByRole("contentinfo", { name: "Bottom bar" }).children).toHaveLength(1);
  });
});
