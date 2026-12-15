import { screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { Kbd, KbdGroup } from "./kbd";

describe("Kbd", () => {
  it("renders one key as a muted chip, or in the surrounding color", async () => {
    await renderApp(() => (
      <>
        <Kbd>Ctrl</Kbd>
        <Kbd tone="inherit">Shift</Kbd>
      </>
    ));
    const ctrl = screen.getByText("Ctrl");
    expect(ctrl.tagName).toBe("KBD");
    expect(ctrl.className).toMatch(/text-muted-foreground/);
    expect(screen.getByText("Shift").className).not.toMatch(/text-muted-foreground/);
  });
});

describe("KbdGroup", () => {
  it("names the combination for screen readers and hides the chips", async () => {
    await renderApp(() => <KbdGroup keys={["Ctrl", "Shift", "K"]} label="Ctrl+Shift+K" />);
    const group = screen.getByLabelText("Ctrl+Shift+K");
    expect(group.querySelectorAll("kbd")).toHaveLength(3);
    for (const chip of group.querySelectorAll("kbd")) expect(chip).toHaveAttribute("aria-hidden", "true");
  });

  it("is only seen, not read, without a label", async () => {
    const { view } = await renderApp(() => <KbdGroup keys={["F1"]} />);
    const group = view.container.querySelector("span");
    expect(group).toHaveAttribute("aria-hidden", "true");
    expect(group).not.toHaveAttribute("aria-label");
  });

  it("renders nothing for no keys", async () => {
    const { view } = await renderApp(() => <KbdGroup keys={[]} label="unbound" />);
    expect(view.container).toBeEmptyDOMElement();
  });
});
