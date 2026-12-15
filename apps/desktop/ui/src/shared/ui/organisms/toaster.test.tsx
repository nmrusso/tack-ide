import { screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { Toaster, type ToasterItem } from "./toaster";

const TOASTS: readonly ToasterItem[] = [
  { id: 1, tone: "info", message: "Saved" },
  { id: 2, tone: "warning", message: "Disk almost full" },
];

describe("Toaster", () => {
  it("stacks the toasts it is given under its name, warnings marked, each with a dismiss button", async () => {
    const onDismiss = vi.fn();
    const { user } = await renderApp(() => (
      <Toaster label="Messages" dismissLabel="Close" toasts={TOASTS} onDismiss={onDismiss} />
    ));

    const region = screen.getByRole("region", { name: "Messages" });
    const shown = screen.getAllByRole("status");
    expect(shown.map((toast) => toast.textContent)).toEqual(["Saved", "Disk almost full"]);
    expect(shown.map((toast) => toast.dataset.tone)).toEqual(["info", "warning"]);
    expect(region).toContainElement(shown[0] ?? null);

    const [, second] = screen.getAllByRole("button", { name: "Close" });
    if (!second) throw new Error("no second dismiss button");
    expect(second).toHaveAttribute("title", "Close");
    await user.click(second);
    expect(onDismiss).toHaveBeenCalledWith(2);
  });

  it("offers a toast's action, which takes the toast away", async () => {
    const onDismiss = vi.fn();
    const run = vi.fn();
    const { user } = await renderApp(() => (
      <Toaster
        label="Messages"
        dismissLabel="Close"
        toasts={[{ id: 7, tone: "info", message: "Gone", action: { label: "Undo", run } }]}
        onDismiss={onDismiss}
      />
    ));

    await user.click(screen.getByRole("button", { name: "Undo" }));

    expect(run).toHaveBeenCalledOnce();
    expect(onDismiss).toHaveBeenCalledWith(7);
  });

  it("hands its element to the owner", async () => {
    const elements: (HTMLElement | null)[] = [];
    await renderApp(() => (
      <Toaster
        ref={(element) => {
          elements.push(element);
        }}
        label="Messages"
        dismissLabel="Close"
        toasts={[]}
        onDismiss={() => undefined}
      />
    ));
    expect(elements.at(-1)).toBe(screen.getByRole("region", { name: "Messages" }));
  });
});
